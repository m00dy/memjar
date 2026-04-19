use crate::db::schema;
use crate::db::Database;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::State;

#[tauri::command]
pub fn get_workspace_path(workspace: State<'_, PathBuf>) -> Result<String, String> {
    Ok(workspace.to_string_lossy().to_string())
}

#[tauri::command]
pub fn set_workspace_path(
    db: State<'_, Arc<Database>>,
    path: String,
) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::set_app_state(
        &conn,
        "workspace_path",
        &serde_json::json!(path).to_string(),
    )
}

#[tauri::command]
pub fn get_app_setting(
    db: State<'_, Arc<Database>>,
    key: String,
) -> Result<Option<String>, String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::get_app_state(&conn, &key)
}

#[tauri::command]
pub fn set_app_setting(
    db: State<'_, Arc<Database>>,
    key: String,
    value: String,
) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::set_app_state(&conn, &key, &value)
}
