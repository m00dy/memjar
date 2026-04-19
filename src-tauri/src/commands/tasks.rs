use crate::db::schema;
use crate::db::Database;
use crate::models::task::TaskListItem;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::State;

#[tauri::command]
pub fn list_tasks_today(db: State<'_, Arc<Database>>) -> Result<Vec<TaskListItem>, String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
    schema::list_tasks_today(&conn, &today)
}

#[tauri::command]
pub fn list_tasks_all(db: State<'_, Arc<Database>>) -> Result<Vec<TaskListItem>, String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::list_tasks_all_open(&conn)
}

#[tauri::command]
pub fn list_tasks_by_project(
    db: State<'_, Arc<Database>>,
    project: String,
) -> Result<Vec<TaskListItem>, String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::list_tasks_by_project(&conn, &project)
}

#[tauri::command]
pub fn list_tasks_in_range(
    db: State<'_, Arc<Database>>,
    start_date: String,
    end_date: String,
) -> Result<Vec<TaskListItem>, String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::list_tasks_in_range(&conn, &start_date, &end_date)
}

#[tauri::command]
pub fn update_task_due(
    workspace: State<'_, PathBuf>,
    db: State<'_, Arc<Database>>,
    task_id: String,
    new_due: String,
) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;

    // Get task file info
    let (block_ref, _note_id, file_path) = schema::get_task_file_info(&conn, &task_id)?;
    let full_path = workspace.join(&file_path);

    let line_num: usize = block_ref
        .trim_start_matches('L')
        .parse()
        .map_err(|_| "Invalid block_ref".to_string())?;

    let content = std::fs::read_to_string(&full_path)
        .map_err(|e| format!("Read error: {}", e))?;

    let mut lines: Vec<String> = content.lines().map(|l| l.to_string()).collect();

    if line_num == 0 || line_num > lines.len() {
        return Err("Line number out of range".to_string());
    }

    // Look for existing due:: line in the metadata lines after the task
    let mut due_line_idx: Option<usize> = None;
    let mut j = line_num; // line_num is 1-indexed, so j starts at the line after
    while j < lines.len() {
        let meta_line = lines[j].trim();
        if meta_line.is_empty() || (!meta_line.contains("::") && !lines[j].starts_with("  ")) {
            break;
        }
        if meta_line.starts_with("due::") {
            due_line_idx = Some(j);
            break;
        }
        j += 1;
    }

    if let Some(idx) = due_line_idx {
        // Replace existing due:: line
        lines[idx] = format!("  due:: {}", new_due);
    } else {
        // Insert a new due:: line after the task line
        lines.insert(line_num, format!("  due:: {}", new_due));
    }

    let new_content = lines.join("\n");
    let final_content = if content.ends_with('\n') && !new_content.ends_with('\n') {
        format!("{}\n", new_content)
    } else {
        new_content
    };

    std::fs::write(&full_path, &final_content)
        .map_err(|e| format!("Write error: {}", e))?;

    // Update DB and re-index
    schema::update_task_due(&conn, &task_id, &new_due)?;
    crate::indexer::index_single_file(&conn, &workspace, &full_path)?;

    Ok(())
}

#[tauri::command]
pub fn toggle_task(
    workspace: State<'_, PathBuf>,
    db: State<'_, Arc<Database>>,
    task_id: String,
) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;

    // Get the task to find its note and line reference
    let mut stmt = conn
        .prepare("SELECT t.note_id, t.block_ref, t.status, n.file_path FROM tasks t JOIN notes n ON t.note_id = n.id WHERE t.id = ?1")
        .map_err(|e| format!("Prepare error: {}", e))?;

    let task_info: (String, String, String, String) = stmt
        .query_row(rusqlite::params![task_id], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })
        .map_err(|e| format!("Task not found: {}", e))?;

    let (_note_id, block_ref, current_status, file_path) = task_info;
    let full_path = workspace.join(&file_path);

    // Parse line number from block_ref "L42"
    let line_num: usize = block_ref
        .trim_start_matches('L')
        .parse()
        .map_err(|_| "Invalid block_ref".to_string())?;

    // Read the file and toggle the checkbox on that specific line
    let content = std::fs::read_to_string(&full_path)
        .map_err(|e| format!("Read error: {}", e))?;

    let mut lines: Vec<String> = content.lines().map(|l| l.to_string()).collect();

    if line_num == 0 || line_num > lines.len() {
        return Err("Line number out of range".to_string());
    }

    let line_idx = line_num - 1;
    let line = &lines[line_idx];

    // Toggle checkbox — careful string replacement
    let new_line = if current_status == "done" {
        // Uncheck: [x] or [X] → [ ]
        line.replacen("- [x] ", "- [ ] ", 1)
            .replacen("- [X] ", "- [ ] ", 1)
    } else {
        // Check: [ ] → [x]
        line.replacen("- [ ] ", "- [x] ", 1)
    };

    lines[line_idx] = new_line;
    let new_content = lines.join("\n");

    // Add trailing newline if original had one
    let final_content = if content.ends_with('\n') && !new_content.ends_with('\n') {
        format!("{}\n", new_content)
    } else {
        new_content
    };

    std::fs::write(&full_path, &final_content)
        .map_err(|e| format!("Write error: {}", e))?;

    // Re-index
    drop(stmt);
    crate::indexer::index_single_file(&conn, &workspace, &full_path)?;

    Ok(())
}
