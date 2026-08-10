use crate::db::schema;
use crate::db::Database;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{AppHandle, State};

/// The original default workspace (~/memjar). The active workspace lives in
/// the `PathBuf` state; this wrapper exists so both can be managed at once.
pub struct DefaultWorkspace(pub PathBuf);

#[tauri::command]
pub fn get_workspace_path(workspace: State<'_, PathBuf>) -> Result<String, String> {
    Ok(workspace.to_string_lossy().to_string())
}

#[tauri::command]
pub fn set_workspace_path(
    app: AppHandle,
    default_workspace: State<'_, DefaultWorkspace>,
    path: String,
) -> Result<(), String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("Workspace path cannot be empty".to_string());
    }
    let target = PathBuf::from(trimmed);
    if !target.is_absolute() {
        return Err("Workspace path must be absolute".to_string());
    }
    if !target.is_dir() {
        std::fs::create_dir_all(&target)
            .map_err(|e| format!("Failed to create workspace: {}", e))?;
    }
    crate::workspace_config::save_workspace_path(&default_workspace.0, trimmed)?;
    // Relaunch so the new workspace's database and file watcher take over.
    app.restart()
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
