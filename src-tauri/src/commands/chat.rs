use crate::db::schema;
use crate::db::Database;
use crate::models::chat::{Chat, ChatMessage};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, State};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct OllamaStatus {
    pub available: bool,
    pub models: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct OllamaTagsResponse {
    models: Option<Vec<OllamaModel>>,
}

#[derive(Debug, Deserialize)]
struct OllamaModel {
    name: String,
}

#[derive(Debug, Serialize)]
struct OllamaChatRequest {
    model: String,
    messages: Vec<OllamaChatMsg>,
    stream: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct OllamaChatMsg {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct OllamaChatResponse {
    message: Option<OllamaChatMsg>,
}

const OLLAMA_BASE: &str = "http://127.0.0.1:11434";

#[tauri::command]
pub async fn check_ollama_status() -> Result<OllamaStatus, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(3))
        .build()
        .map_err(|e| format!("HTTP client error: {}", e))?;

    // Check if Ollama is reachable
    let health = client.get(OLLAMA_BASE).send().await;
    if health.is_err() {
        return Ok(OllamaStatus {
            available: false,
            models: vec![],
        });
    }

    // Fetch models
    let models_resp = client
        .get(&format!("{}/api/tags", OLLAMA_BASE))
        .send()
        .await
        .map_err(|e| format!("Failed to fetch models: {}", e))?;

    let models: Vec<String> = if models_resp.status().is_success() {
        let tags: OllamaTagsResponse = models_resp
            .json()
            .await
            .unwrap_or(OllamaTagsResponse { models: None });
        tags.models
            .unwrap_or_default()
            .into_iter()
            .map(|m| m.name)
            .collect()
    } else {
        vec![]
    };

    Ok(OllamaStatus {
        available: true,
        models,
    })
}

#[tauri::command]
pub async fn list_ollama_models() -> Result<Vec<String>, String> {
    let status = check_ollama_status().await?;
    Ok(status.models)
}

#[tauri::command]
pub fn list_chats(db: State<'_, Arc<Database>>) -> Result<Vec<Chat>, String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::list_chats(&conn)
}

#[tauri::command]
pub fn get_chat_messages(
    db: State<'_, Arc<Database>>,
    chat_id: String,
) -> Result<Vec<ChatMessage>, String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::get_chat_messages(&conn, &chat_id)
}

#[tauri::command]
pub fn delete_chat(
    db: State<'_, Arc<Database>>,
    chat_id: String,
) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::delete_chat(&conn, &chat_id)
}

#[tauri::command]
pub async fn chat_send_message(
    app: AppHandle,
    db: State<'_, Arc<Database>>,
    chat_id: Option<String>,
    message: String,
    context_note_id: Option<String>,
    model: Option<String>,
) -> Result<ChatMessage, String> {
    let db = db.inner().clone();
    let now = chrono::Utc::now().to_rfc3339();
    let model_name = model.unwrap_or_else(|| "llama3.2".to_string());

    // ── Phase 1: DB reads/writes (lock held briefly) ──
    let (cid, ollama_messages, context_msgs) = {
        let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;

        // Create or get chat
        let cid = match chat_id {
            Some(id) => id,
            None => {
                let new_id = Uuid::new_v4().to_string();
                let chat = Chat {
                    id: new_id.clone(),
                    scope_type: context_note_id.as_ref().map(|_| "note".to_string()),
                    scope_ref: context_note_id.clone(),
                    title: message.chars().take(50).collect::<String>(),
                    created_at: now.clone(),
                    updated_at: now.clone(),
                    model: Some(model_name.clone()),
                };
                schema::create_chat(&conn, &chat)?;
                new_id
            }
        };

        // Save user message
        let user_msg = ChatMessage {
            id: Uuid::new_v4().to_string(),
            chat_id: cid.clone(),
            role: "user".to_string(),
            content: message.clone(),
            context_json: None,
            created_at: now.clone(),
        };
        schema::add_chat_message(&conn, &user_msg)?;

        // Build message history from DB
        let history = schema::get_chat_messages(&conn, &cid)?;
        let ollama_messages: Vec<OllamaChatMsg> = history
            .iter()
            .map(|m| OllamaChatMsg {
                role: m.role.clone(),
                content: m.content.clone(),
            })
            .collect();

        // Build context
        let mut context_msgs = vec![OllamaChatMsg {
            role: "system".to_string(),
            content: "You are a helpful AI assistant integrated into Memjar, a local-first note and task manager. Be concise, helpful, and respect the user's data privacy. All data stays local.".to_string(),
        }];

        if let Some(ref note_id) = context_note_id {
            if let Ok(Some(note)) = schema::get_note_by_id(&conn, note_id) {
                let workspace: std::path::PathBuf = app.state::<std::path::PathBuf>().inner().clone();
                let note_path = workspace.join(&note.file_path);
                if let Ok(content) = std::fs::read_to_string(&note_path) {
                    let truncated: String = content.chars().take(4000).collect();
                    context_msgs.push(OllamaChatMsg {
                        role: "system".to_string(),
                        content: format!("The user is working on a note titled '{}'. Here is the note content:\n\n{}", note.title, truncated),
                    });
                }
            }
        }

        (cid, ollama_messages, context_msgs)
    }; // conn dropped here — lock released before HTTP request

    // ── Phase 2: HTTP request to Ollama (no DB lock held) ──
    let assistant_content = call_ollama(&model_name, context_msgs, ollama_messages).await?;

    // ── Phase 3: Save assistant message (lock held briefly) ──
    let assistant_msg = ChatMessage {
        id: Uuid::new_v4().to_string(),
        chat_id: cid.clone(),
        role: "assistant".to_string(),
        content: assistant_content,
        context_json: None,
        created_at: chrono::Utc::now().to_rfc3339(),
    };

    {
        let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
        schema::add_chat_message(&conn, &assistant_msg)?;
    } // conn dropped — lock released

    // Emit event to notify frontend
    let _ = app.emit("chat-response", &assistant_msg);

    Ok(assistant_msg)
}

async fn call_ollama(
    model: &str,
    system_msgs: Vec<OllamaChatMsg>,
    history_msgs: Vec<OllamaChatMsg>,
) -> Result<String, String> {
    let mut all_messages = system_msgs;
    all_messages.extend(history_msgs);

    let request_body = OllamaChatRequest {
        model: model.to_string(),
        messages: all_messages,
        stream: false,
    };

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| format!("HTTP client error: {}", e))?;

    let response = client
        .post(&format!("{}/api/chat", OLLAMA_BASE))
        .json(&request_body)
        .send()
        .await
        .map_err(|e| {
            if e.is_connect() {
                "Ollama is not running. Please start Ollama first: https://ollama.com".to_string()
            } else if e.is_timeout() {
                "Ollama request timed out. The model may be loading.".to_string()
            } else {
                format!("Ollama request failed: {}", e)
            }
        })?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        return Err(format!("Ollama error ({}): {}", status, body));
    }

    let ollama_resp: OllamaChatResponse = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse Ollama response: {}", e))?;

    Ok(ollama_resp
        .message
        .map(|m| m.content)
        .unwrap_or_else(|| "No response from model.".to_string()))
}
