use crate::db::Database;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::State;

use super::chat::call_ollama_plain;
use super::resolve_workspace_path;

fn note_prompt_context(db: &Arc<Database>, note_id: &str, workspace: &PathBuf) -> Result<String, String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    let note = crate::db::schema::get_note_by_id(&conn, note_id)?
        .ok_or_else(|| "Note not found".to_string())?;
    let full_path = resolve_workspace_path(workspace, &note.file_path)?;
    let content = std::fs::read_to_string(&full_path)
        .map_err(|e| format!("Failed to read note: {}", e))?;
    let truncated: String = content.chars().take(4000).collect();
    Ok(format!(
        "Note title: {}\n\n{}",
        note.title, truncated
    ))
}

fn default_model(model: Option<String>) -> String {
    model.unwrap_or_else(|| "llama3.2".to_string())
}

#[tauri::command]
pub async fn ai_summarize_note(
    db: State<'_, Arc<Database>>,
    workspace: State<'_, PathBuf>,
    note_id: String,
    model: Option<String>,
) -> Result<String, String> {
    let context = note_prompt_context(db.inner(), &note_id, &workspace)?;
    call_ollama_plain(
        &default_model(model),
        "You are a concise assistant. Summarize the user's note in a few clear sentences. \
         Preserve any concrete facts, dates, and action items.",
        &context,
    )
    .await
}

#[tauri::command]
pub async fn ai_suggest_tags(
    db: State<'_, Arc<Database>>,
    workspace: State<'_, PathBuf>,
    note_id: String,
    model: Option<String>,
) -> Result<String, String> {
    let context = note_prompt_context(db.inner(), &note_id, &workspace)?;
    call_ollama_plain(
        &default_model(model),
        "You suggest tags for notes. Return ONLY a comma-separated list of 2-5 \
         short lowercase tags. No explanations, no markdown.",
        &context,
    )
    .await
}

#[tauri::command]
pub async fn ai_extract_tasks(
    db: State<'_, Arc<Database>>,
    workspace: State<'_, PathBuf>,
    note_id: String,
    model: Option<String>,
) -> Result<String, String> {
    let context = note_prompt_context(db.inner(), &note_id, &workspace)?;
    call_ollama_plain(
        &default_model(model),
        "Extract actionable tasks from the note. Return ONLY markdown checkbox lines, \
         one per line, starting with '- [ ] '. Do not include anything else.",
        &context,
    )
    .await
}
