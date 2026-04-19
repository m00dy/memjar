use crate::db::schema;
use crate::db::Database;
use crate::models::note::NoteListItem;
use std::sync::Arc;
use tauri::State;

#[tauri::command]
pub fn search_notes(
    db: State<'_, Arc<Database>>,
    query: String,
) -> Result<Vec<NoteListItem>, String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::search_notes(&conn, &query)
}
