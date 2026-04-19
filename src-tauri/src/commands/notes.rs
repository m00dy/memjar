use crate::db::schema;
use crate::db::Database;
use crate::models::note::NoteListItem;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::State;
use uuid::Uuid;

#[tauri::command]
pub fn list_notes(db: State<'_, Arc<Database>>) -> Result<Vec<NoteListItem>, String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::list_notes(&conn)
}

#[tauri::command]
pub fn get_note(db: State<'_, Arc<Database>>, id: String) -> Result<Option<crate::models::note::Note>, String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::get_note_by_id(&conn, &id)
}

#[tauri::command]
pub fn read_note_content(
    workspace: State<'_, PathBuf>,
    file_path: String,
) -> Result<String, String> {
    // Validate the path doesn't escape workspace
    let full_path = workspace.join(&file_path);
    if !full_path.starts_with(workspace.as_path()) {
        return Err("Path traversal not allowed".to_string());
    }
    std::fs::read_to_string(&full_path)
        .map_err(|e| format!("Failed to read file: {}", e))
}

#[tauri::command]
pub fn save_note_content(
    workspace: State<'_, PathBuf>,
    db: State<'_, Arc<Database>>,
    file_path: String,
    content: String,
) -> Result<(), String> {
    let full_path = workspace.join(&file_path);
    if !full_path.starts_with(workspace.as_path()) {
        return Err("Path traversal not allowed".to_string());
    }

    // Ensure parent directory exists
    if let Some(parent) = full_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create directory: {}", e))?;
    }

    std::fs::write(&full_path, &content)
        .map_err(|e| format!("Failed to write file: {}", e))?;

    // Re-index the file immediately
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    crate::indexer::index_single_file(&conn, &workspace, &full_path)?;

    Ok(())
}

#[tauri::command]
pub fn create_note(
    workspace: State<'_, PathBuf>,
    db: State<'_, Arc<Database>>,
    title: String,
    project: Option<String>,
    tags: Option<Vec<String>>,
) -> Result<String, String> {
    let note_id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    // Build frontmatter
    let mut fm = format!(
        "---\nid: {}\ntitle: {}\ncreatedAt: {}\nupdatedAt: {}",
        note_id, title, now, now
    );
    if let Some(ref proj) = project {
        fm.push_str(&format!("\nproject: {}", proj));
    }
    if let Some(ref t) = tags {
        if !t.is_empty() {
            fm.push_str(&format!("\ntags: [{}]", t.join(", ")));
        }
    }
    fm.push_str("\n---\n\n");
    fm.push_str(&format!("# {}\n\n", title));

    // Sanitize filename
    let safe_title: String = title
        .chars()
        .map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let file_name = format!("{}.md", safe_title.trim());
    let full_path = workspace.join(&file_name);

    if full_path.exists() {
        return Err(format!("A note with filename '{}' already exists", file_name));
    }

    std::fs::write(&full_path, &fm)
        .map_err(|e| format!("Failed to write file: {}", e))?;

    // Index it
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    crate::indexer::index_single_file(&conn, &workspace, &full_path)?;

    Ok(note_id)
}

#[tauri::command]
pub fn delete_note(
    workspace: State<'_, PathBuf>,
    db: State<'_, Arc<Database>>,
    file_path: String,
) -> Result<(), String> {
    let full_path = workspace.join(&file_path);
    if !full_path.starts_with(workspace.as_path()) {
        return Err("Path traversal not allowed".to_string());
    }

    if full_path.exists() {
        std::fs::remove_file(&full_path)
            .map_err(|e| format!("Failed to delete file: {}", e))?;
    }

    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::delete_note_by_path(&conn, &file_path)?;

    Ok(())
}

#[tauri::command]
pub fn get_backlinks(db: State<'_, Arc<Database>>, note_id: String) -> Result<Vec<NoteListItem>, String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::get_backlinks(&conn, &note_id)
}

#[tauri::command]
pub fn list_tags(db: State<'_, Arc<Database>>) -> Result<Vec<String>, String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::list_all_tags(&conn)
}

#[tauri::command]
pub fn list_projects(db: State<'_, Arc<Database>>) -> Result<Vec<String>, String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::list_all_projects(&conn)
}

#[tauri::command]
pub fn list_notes_by_project(
    db: State<'_, Arc<Database>>,
    project: String,
) -> Result<Vec<NoteListItem>, String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::list_notes_by_project(&conn, &project)
}

#[tauri::command]
pub fn list_notes_by_tag(
    db: State<'_, Arc<Database>>,
    tag: String,
) -> Result<Vec<NoteListItem>, String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::list_notes_by_tag(&conn, &tag)
}
