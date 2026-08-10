use crate::db::schema;
use crate::db::Database;
use crate::models::chat::{Chat, ChatMessage};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, State};
use uuid::Uuid;

use super::web_search::{search_duckduckgo, web_fetch};
use super::resolve_workspace_path;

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
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<Vec<OllamaTool>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct OllamaChatMsg {
    role: String,
    content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_calls: Option<Vec<OllamaToolCall>>,
}

#[derive(Debug, Deserialize)]
struct OllamaChatResponse {
    message: Option<OllamaChatMsg>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct OllamaTool {
    #[serde(rename = "type")]
    tool_type: String,
    function: OllamaFunction,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct OllamaFunction {
    name: String,
    description: String,
    parameters: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct OllamaToolCall {
    function: OllamaFunctionCall,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct OllamaFunctionCall {
    name: String,
    arguments: serde_json::Value,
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
    let model_name = model.unwrap_or_else(|| "llama3.2".to_string());

    // Build the request payload first. Nothing is persisted until the model
    // answers, so a failed first message can't leave an orphan chat behind.
    let (existing_chat_id, ollama_messages, context_msgs) = {
        let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;

        let history = match &chat_id {
            Some(id) => schema::get_chat_messages(&conn, id)?,
            None => Vec::new(),
        };
        let ollama_messages: Vec<OllamaChatMsg> = history
            .iter()
            .map(|m| OllamaChatMsg {
                role: m.role.clone(),
                content: m.content.clone(),
                tool_calls: None,
            })
            .collect();

        let mut context_msgs = vec![OllamaChatMsg {
            role: "system".to_string(),
            content: "You are a helpful AI assistant integrated into Memjar. Be concise. You have a web search tool. If the user asks for current events or info you don't know, use the search tool.".to_string(),
            tool_calls: None,
        }];

        if let Some(ref note_id) = context_note_id {
            if let Ok(Some(note)) = schema::get_note_by_id(&conn, note_id) {
                let workspace: std::path::PathBuf = app.state::<std::path::PathBuf>().inner().clone();
                if let Ok(note_path) = resolve_workspace_path(&workspace, &note.file_path) {
                    if let Ok(content) = std::fs::read_to_string(&note_path) {
                    let truncated: String = content.chars().take(4000).collect();
                    context_msgs.push(OllamaChatMsg {
                        role: "system".to_string(),
                        content: format!("Note content:\n\n{}", truncated),
                        tool_calls: None,
                    });
                    }
                }
            }
        }

        (chat_id, ollama_messages, context_msgs)
    };

    let assistant_content = call_ollama_with_tools(&model_name, context_msgs, ollama_messages).await?;

    let (_cid, assistant_msg) = {
        let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
        let now = chrono::Utc::now().to_rfc3339();

        let cid = match existing_chat_id {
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

        let user_msg = ChatMessage {
            id: Uuid::new_v4().to_string(),
            chat_id: cid.clone(),
            role: "user".to_string(),
            content: message.clone(),
            context_json: None,
            created_at: now.clone(),
        };
        schema::add_chat_message(&conn, &user_msg)?;

        let assistant_msg = ChatMessage {
            id: Uuid::new_v4().to_string(),
            chat_id: cid.clone(),
            role: "assistant".to_string(),
            content: assistant_content,
            context_json: None,
            created_at: chrono::Utc::now().to_rfc3339(),
        };
        schema::add_chat_message(&conn, &assistant_msg)?;
        schema::update_chat_model(&conn, &cid, &model_name)?;

        (cid, assistant_msg)
    };

    let _ = app.emit("chat-response", &assistant_msg);

    Ok(assistant_msg)
}

async fn call_ollama_with_tools(
    model: &str,
    system_msgs: Vec<OllamaChatMsg>,
    history_msgs: Vec<OllamaChatMsg>,
) -> Result<String, String> {
    let mut all_messages = system_msgs;
    all_messages.extend(history_msgs);

    let tools = vec![
        OllamaTool {
            tool_type: "function".to_string(),
            function: OllamaFunction {
                name: "web_search".to_string(),
                description: "Search the web for information using DuckDuckGo. Returns the extracted text of the search results.".to_string(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "query": {
                            "type": "string",
                            "description": "The search query to search for"
                        }
                    },
                    "required": ["query"]
                }),
            },
        },
        OllamaTool {
            tool_type: "function".to_string(),
            function: OllamaFunction {
                name: "web_fetch".to_string(),
                description: "Fetch the content of a specific URL and returns a markdown formatted version of the content.".to_string(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "url": {
                            "type": "string",
                            "description": "The URL to fetch"
                        }
                    },
                    "required": ["url"]
                }),
            },
        },
    ];

    let mut tool_rounds = 0;
    loop {
        // Guard against models that loop on tool calls forever.
        if tool_rounds >= 6 {
            return Err("Too many tool calls in one response".to_string());
        }

        let request_body = OllamaChatRequest {
            model: model.to_string(),
            messages: all_messages.clone(),
            stream: false,
            tools: Some(tools.clone()),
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
            .map_err(|e| format!("Ollama request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(format!("Ollama error ({}): {}", status, body));
        }

        let ollama_resp: OllamaChatResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse Ollama response: {}", e))?;

        if let Some(msg) = ollama_resp.message {
            all_messages.push(msg.clone());

            if let Some(tool_calls) = msg.tool_calls {
                tool_rounds += 1;
                for call in tool_calls {
                    let tool_name = call.function.name.as_str();
                    let args = call.function.arguments.clone();
                    
                    let result_content = if tool_name == "web_search" {
                        if let Some(query) = args.get("query").and_then(|v| v.as_str()) {
                            search_duckduckgo(query).await
                        } else {
                            "Error: query missing".to_string()
                        }
                    } else if tool_name == "web_fetch" {
                        if let Some(url) = args.get("url").and_then(|v| v.as_str()) {
                            web_fetch(url).await
                        } else {
                            "Error: url missing".to_string()
                        }
                    } else {
                        "Error: Unknown tool".to_string()
                    };

                    all_messages.push(OllamaChatMsg {
                        role: "tool".to_string(),
                        content: result_content,
                        tool_calls: None,
                    });
                }
            } else {
                return Ok(msg.content);
            }
        } else {
            return Err("No response from model.".to_string());
        }
    }
}

/// Single-shot, tool-free Ollama call used by the AI note actions.
pub(crate) async fn call_ollama_plain(
    model: &str,
    system: &str,
    user: &str,
) -> Result<String, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| format!("HTTP client error: {}", e))?;

    let body = OllamaChatRequest {
        model: model.to_string(),
        messages: vec![
            OllamaChatMsg {
                role: "system".to_string(),
                content: system.to_string(),
                tool_calls: None,
            },
            OllamaChatMsg {
                role: "user".to_string(),
                content: user.to_string(),
                tool_calls: None,
            },
        ],
        stream: false,
        tools: None,
    };

    let response = client
        .post(&format!("{}/api/chat", OLLAMA_BASE))
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Ollama request failed: {}", e))?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        return Err(format!("Ollama error ({}): {}", status, body));
    }

    let parsed: OllamaChatResponse = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse Ollama response: {}", e))?;

    parsed
        .message
        .map(|m| m.content)
        .ok_or_else(|| "No response from model.".to_string())
}
