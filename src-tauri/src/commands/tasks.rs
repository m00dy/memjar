use crate::db::schema;
use crate::db::Database;
use crate::models::task::TaskListItem;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::State;

use super::resolve_workspace_path;

#[tauri::command]
pub fn list_tasks_today(db: State<'_, Arc<Database>>) -> Result<Vec<TaskListItem>, String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    // "Today" is a local concept — UTC would shift tasks in/out of the view
    // depending on the user's timezone.
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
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
pub fn list_tasks_by_tag(
    db: State<'_, Arc<Database>>,
    tag: String,
) -> Result<Vec<TaskListItem>, String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::list_tasks_by_tag(&conn, &tag)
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
pub fn list_tasks_completed_today(
    db: State<'_, Arc<Database>>,
) -> Result<Vec<TaskListItem>, String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    schema::list_tasks_completed_on(&conn, &today)
}

#[tauri::command]
pub fn update_task_due(
    workspace: State<'_, PathBuf>,
    db: State<'_, Arc<Database>>,
    task_id: String,
    new_due: String,
) -> Result<(), String> {
    if chrono::NaiveDate::parse_from_str(&new_due, "%Y-%m-%d").is_err() {
        return Err("Invalid due date (expected YYYY-MM-DD)".to_string());
    }

    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;

    // Get task file info
    let (block_ref, _note_id, file_path) = schema::get_task_file_info(&conn, &task_id)?;
    let full_path = resolve_workspace_path(&workspace, &file_path)?;

    let line_num: usize = block_ref
        .trim_start_matches('L')
        .parse()
        .map_err(|_| "Invalid block_ref".to_string())?;

    let content = std::fs::read_to_string(&full_path)
        .map_err(|e| format!("Read error: {}", e))?;

    let final_content = set_due_in_content(&content, line_num, &new_due)?;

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
        .prepare(
            "SELECT t.note_id, t.block_ref, t.status, n.file_path, t.due_at, t.recurrence
             FROM tasks t JOIN notes n ON t.note_id = n.id WHERE t.id = ?1",
        )
        .map_err(|e| format!("Prepare error: {}", e))?;

    let task_info: (String, String, String, String, Option<String>, Option<String>) = stmt
        .query_row(rusqlite::params![task_id], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
            ))
        })
        .map_err(|e| format!("Task not found: {}", e))?;

    let (_note_id, block_ref, _current_status, file_path, current_due, recurrence) = task_info;
    let full_path = resolve_workspace_path(&workspace, &file_path)?;

    // Parse line number from block_ref "L42"
    let line_num: usize = block_ref
        .trim_start_matches('L')
        .parse()
        .map_err(|_| "Invalid block_ref".to_string())?;

    // Read the file and toggle the checkbox on that specific line
    let content = std::fs::read_to_string(&full_path)
        .map_err(|e| format!("Read error: {}", e))?;

    let final_content =
        toggle_task_in_content(&content, line_num, current_due.as_deref(), recurrence.as_deref())?;

    std::fs::write(&full_path, &final_content)
        .map_err(|e| format!("Write error: {}", e))?;

    // Re-index
    drop(stmt);
    crate::indexer::index_single_file(&conn, &workspace, &full_path)?;

    Ok(())
}

fn join_lines_preserving_trailing_newline(original: &str, lines: Vec<String>) -> String {
    let joined = lines.join("\n");
    if original.ends_with('\n') && !joined.ends_with('\n') {
        format!("{}\n", joined)
    } else {
        joined
    }
}

/// Rewrite the `due::` metadata line for the task at `line_num` (1-indexed),
/// inserting one if the task has none. Pure function so the file-rewrite
/// logic can be unit tested.
fn set_due_in_content(content: &str, line_num: usize, new_due: &str) -> Result<String, String> {
    let mut lines: Vec<String> = content.lines().map(|l| l.to_string()).collect();

    if line_num == 0 || line_num > lines.len() {
        return Err("Line number out of range".to_string());
    }

    // Look for an existing due:: line in the metadata lines after the task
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
        lines[idx] = format!("  due:: {}", new_due);
    } else {
        // Insert a new due:: line right after the task line
        lines.insert(line_num, format!("  due:: {}", new_due));
    }

    Ok(join_lines_preserving_trailing_newline(content, lines))
}

/// Toggle the checkbox for the task at `line_num` (1-indexed) and keep
/// `completed::` metadata in sync so completion dates survive re-indexing.
/// Recurring tasks (with a `recur::` metadata line and a due date) roll
/// forward to their next due date instead of being marked done.
/// Pure function so the file-rewrite logic can be unit tested.
fn toggle_task_in_content(
    content: &str,
    line_num: usize,
    current_due: Option<&str>,
    recurrence: Option<&str>,
) -> Result<String, String> {
    let mut lines: Vec<String> = content.lines().map(|l| l.to_string()).collect();

    if line_num == 0 || line_num > lines.len() {
        return Err("Line number out of range".to_string());
    }

    let line_idx = line_num - 1;
    let line = &lines[line_idx];

    // Decide the target state from the actual checkbox in the file, not from
    // any stored status — the checkbox is the source of truth.
    let marking_done = line.contains("- [ ] ");
    let marking_open = line.contains("- [x] ") || line.contains("- [X] ");

    if !marking_done && !marking_open {
        return Err("Task checkbox not found in file".to_string());
    }

    let next_due = if marking_done && recurrence.is_some() && current_due.is_some() {
        advance_due_date(current_due.unwrap(), recurrence.unwrap())
    } else {
        None
    };

    if next_due.is_none() {
        // Normal toggle: check or uncheck the box.
        let new_line = if marking_done {
            line.replacen("- [ ] ", "- [x] ", 1)
        } else {
            line.replacen("- [x] ", "- [ ] ", 1)
                .replacen("- [X] ", "- [ ] ", 1)
        };
        lines[line_idx] = new_line;
    }
    // Recurring tasks stay unchecked and roll to the next due date.

    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let mut j = line_num; // task line is line_num - 1; scan starts right after
    let mut completed_idx: Option<usize> = None;
    let mut due_idx: Option<usize> = None;
    let mut metadata_start: Option<usize> = None;
    while j < lines.len() {
        let meta_line = lines[j].trim();
        if meta_line.is_empty() || (!meta_line.contains("::") && !lines[j].starts_with("  ")) {
            break;
        }
        if metadata_start.is_none() {
            metadata_start = Some(j);
        }
        if meta_line.starts_with("completed::") {
            completed_idx = Some(j);
        }
        if meta_line.starts_with("due::") {
            due_idx = Some(j);
        }
        j += 1;
    }

    let insert_metadata =
        |lines: &mut Vec<String>, insert_at: usize, key: &str, value: &str| {
            lines.insert(insert_at, format!("  {}:: {}", key, value));
        };

    if let Some(next) = next_due {
        // Roll the due date forward and record today's completion.
        match due_idx {
            Some(idx) => lines[idx] = format!("  due:: {}", next),
            None => {
                let insert_at = metadata_start.unwrap_or(line_num);
                insert_metadata(&mut lines, insert_at, "due", &next);
            }
        }
        match completed_idx {
            Some(idx) => lines[idx] = format!("  completed:: {}", today),
            None => {
                let insert_at = metadata_start.unwrap_or(line_num);
                insert_metadata(&mut lines, insert_at, "completed", &today);
            }
        }
    } else if marking_done {
        match completed_idx {
            Some(idx) => lines[idx] = format!("  completed:: {}", today),
            None => {
                let insert_at = metadata_start.unwrap_or(line_num);
                insert_metadata(&mut lines, insert_at, "completed", &today);
            }
        }
    } else if let Some(idx) = completed_idx {
        lines.remove(idx);
    }

    Ok(join_lines_preserving_trailing_newline(content, lines))
}

/// Compute the next occurrence for a recurring task. Supports daily, weekly,
/// monthly and yearly recurrence. Returns None for unknown rules or bad dates.
fn advance_due_date(due: &str, recurrence: &str) -> Option<String> {
    let date = chrono::NaiveDate::parse_from_str(due, "%Y-%m-%d").ok()?;
    let next = match recurrence.trim().to_lowercase().as_str() {
        "daily" => date.succ_opt()?,
        "weekly" => date.checked_add_days(chrono::Days::new(7))?,
        "monthly" => date.checked_add_months(chrono::Months::new(1))?,
        "yearly" => date.checked_add_months(chrono::Months::new(12))?,
        _ => return None,
    };
    Some(next.format("%Y-%m-%d").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_checks_and_records_completion() {
        let content = "- [ ] Buy groceries\n";
        let toggled = toggle_task_in_content(content, 1, None, None).unwrap();
        assert!(toggled.starts_with("- [x] Buy groceries\n  completed:: "));
        assert!(toggled.ends_with('\n'));

        // Unchecking removes the completion line again.
        let untoggled = toggle_task_in_content(&toggled, 1, None, None).unwrap();
        assert_eq!(untoggled, "- [ ] Buy groceries\n");
    }

    #[test]
    fn toggle_keeps_existing_metadata() {
        let content = "- [ ] Review flow\n  due:: 2026-04-18\n";
        let toggled = toggle_task_in_content(content, 1, None, None).unwrap();
        assert!(toggled.contains("- [x] Review flow\n"));
        assert!(toggled.contains("  due:: 2026-04-18\n"));
        assert!(toggled.contains("  completed:: "));
    }

    #[test]
    fn toggle_rejects_non_task_lines_and_bad_ranges() {
        assert!(toggle_task_in_content("# Heading\n", 1, None, None).is_err());
        assert!(toggle_task_in_content("- [ ] Task\n", 5, None, None).is_err());
        assert!(toggle_task_in_content("- [ ] Task\n", 0, None, None).is_err());
    }

    #[test]
    fn recurring_task_rolls_forward_instead_of_completing() {
        let content = "- [ ] Water plants\n  due:: 2026-08-10\n  recur:: weekly\n";
        let toggled = toggle_task_in_content(content, 1, Some("2026-08-10"), Some("weekly")).unwrap();
        assert!(toggled.contains("- [ ] Water plants\n"));
        assert!(toggled.contains("  due:: 2026-08-17\n"));
        assert!(toggled.contains("  completed:: "));
        assert!(!toggled.contains("[x]"));
    }

    #[test]
    fn recurring_task_without_due_completes_normally() {
        let content = "- [ ] Water plants\n  recur:: weekly\n";
        let toggled = toggle_task_in_content(content, 1, None, Some("weekly")).unwrap();
        assert!(toggled.contains("- [x] Water plants\n"));
        assert!(toggled.contains("  completed:: "));
    }

    #[test]
    fn advance_due_date_supports_intervals() {
        assert_eq!(advance_due_date("2026-08-10", "daily").as_deref(), Some("2026-08-11"));
        assert_eq!(advance_due_date("2026-08-10", "weekly").as_deref(), Some("2026-08-17"));
        assert_eq!(advance_due_date("2026-01-31", "monthly").as_deref(), Some("2026-02-28"));
        assert_eq!(advance_due_date("2024-02-29", "yearly").as_deref(), Some("2025-02-28"));
        assert_eq!(advance_due_date("2026-08-10", "hourly"), None);
        assert_eq!(advance_due_date("not-a-date", "daily"), None);
    }

    #[test]
    fn due_updates_existing_line_and_preserves_rest() {
        let content = "- [ ] Task\n  due:: 2026-04-18\n  priority:: high\n";
        let updated = set_due_in_content(content, 1, "2026-08-10").unwrap();
        assert!(updated.contains("  due:: 2026-08-10\n"));
        assert!(updated.contains("  priority:: high\n"));
        assert_eq!(updated.matches("due::").count(), 1);
    }

    #[test]
    fn due_inserts_after_task_and_keeps_trailing_newline() {
        let content = "- [ ] Task\n\nSome paragraph\n";
        let updated = set_due_in_content(content, 1, "2026-08-10").unwrap();
        assert_eq!(updated, "- [ ] Task\n  due:: 2026-08-10\n\nSome paragraph\n");
    }

    #[test]
    fn due_rejects_bad_ranges() {
        assert!(set_due_in_content("x\n", 9, "2026-08-10").is_err());
    }
}
