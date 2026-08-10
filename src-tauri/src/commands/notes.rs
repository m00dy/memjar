use crate::db::schema;
use crate::db::Database;
use crate::models::note::NoteListItem;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::State;
use uuid::Uuid;

use super::{resolve_workspace_parent, resolve_workspace_path};

#[tauri::command]
pub fn list_notes(db: State<'_, Arc<Database>>) -> Result<Vec<NoteListItem>, String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::list_notes(&conn)
}

#[tauri::command]
pub fn list_archived_notes(db: State<'_, Arc<Database>>) -> Result<Vec<NoteListItem>, String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::list_archived_notes(&conn)
}

#[tauri::command]
pub fn get_note_by_title(
    db: State<'_, Arc<Database>>,
    title: String,
) -> Result<Option<NoteListItem>, String> {
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::get_note_by_title(&conn, &title)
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
    let full_path = resolve_workspace_path(&workspace, &file_path)?;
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
    let full_path = resolve_workspace_parent(&workspace, &file_path)?;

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
    content: Option<String>,
) -> Result<String, String> {
    write_new_note(&workspace, &db, &title, project, tags, content)
}

fn write_new_note(
    workspace: &PathBuf,
    db: &State<'_, Arc<Database>>,
    title: &str,
    project: Option<String>,
    tags: Option<Vec<String>>,
    content: Option<String>,
) -> Result<String, String> {
    if title.trim().is_empty() {
        return Err("Note title cannot be empty".to_string());
    }

    let note_id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    // Build frontmatter
    let fm_title = title.replace(['\r', '\n'], " ");
    let mut fm = format!(
        "---\nid: {}\ntitle: {}\ncreatedAt: {}\nupdatedAt: {}",
        note_id, fm_title, now, now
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
    if let Some(body) = content {
        if !body.trim().is_empty() {
            fm.push_str(&body);
            if !body.ends_with('\n') {
                fm.push_str("\n");
            }
        }
    }

    // Sanitize filename
    let safe_title: String = title
        .chars()
        .map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let file_name = format!("{}.md", safe_title.trim());
    let full_path = resolve_workspace_parent(&workspace, &file_name)?;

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

#[derive(Debug, Clone, Serialize)]
pub struct TemplateInfo {
    pub file_path: String,
    pub title: String,
    pub project: Option<String>,
    pub tags: Vec<String>,
}

#[tauri::command]
pub fn list_templates(workspace: State<'_, PathBuf>) -> Result<Vec<TemplateInfo>, String> {
    let mut templates = Vec::new();
    let pattern = format!("{}/**/*.md", workspace.display());
    for entry in glob::glob(&pattern).map_err(|e| format!("Glob error: {}", e))?.flatten() {
        let rel = entry
            .strip_prefix(workspace.as_path())
            .map_err(|_| "Path is not inside workspace".to_string())?;
        let rel_str = rel.to_string_lossy().to_string();
        if rel_str.starts_with('.') || rel_str.contains("/.") {
            continue;
        }
        if let Ok(raw) = std::fs::read_to_string(&entry) {
            let parsed = crate::indexer::parser::parse_markdown(&raw);
            if parsed.frontmatter.template == Some(true) {
                templates.push(TemplateInfo {
                    file_path: rel_str,
                    title: parsed
                        .frontmatter
                        .title
                        .unwrap_or_else(|| {
                            entry
                                .file_stem()
                                .map(|s| s.to_string_lossy().to_string())
                                .unwrap_or_else(|| "Untitled".to_string())
                        }),
                    project: parsed.frontmatter.project.clone(),
                    tags: parsed.frontmatter.tags.clone().unwrap_or_default(),
                });
            }
        }
    }
    templates.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    Ok(templates)
}

#[tauri::command]
pub fn create_note_from_template(
    workspace: State<'_, PathBuf>,
    db: State<'_, Arc<Database>>,
    title: String,
    template_file_path: String,
    project: Option<String>,
    tags: Option<Vec<String>>,
) -> Result<String, String> {
    let template_path = resolve_workspace_path(&workspace, &template_file_path)?;
    let raw = std::fs::read_to_string(&template_path)
        .map_err(|e| format!("Failed to read template: {}", e))?;
    let body = crate::indexer::parser::parse_markdown(&raw).content;
    write_new_note(&workspace, &db, &title, project, tags, Some(body))
}

#[tauri::command]
pub fn delete_note(
    workspace: State<'_, PathBuf>,
    db: State<'_, Arc<Database>>,
    file_path: String,
) -> Result<(), String> {
    if workspace.join(&file_path).exists() {
        let full_path = resolve_workspace_path(&workspace, &file_path)?;
        std::fs::remove_file(&full_path)
            .map_err(|e| format!("Failed to delete file: {}", e))?;
    }

    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    schema::delete_note_by_path(&conn, &file_path)?;

    Ok(())
}

#[tauri::command]
pub fn render_markdown(content: String) -> Result<String, String> {
    Ok(crate::markdown::render_markdown(&content))
}

/// Add, update or create a frontmatter `key: value` line, preserving all
/// other frontmatter fields and the file's trailing newline.
fn update_frontmatter_field(content: &str, key: &str, value: &str) -> String {
    let mut lines: Vec<String> = content.lines().map(|l| l.to_string()).collect();
    let mut close_idx: Option<usize> = None;

    if lines.first().map(|l| l.trim() == "---").unwrap_or(false) {
        if let Some(pos) = lines.iter().skip(1).position(|l| l.trim() == "---") {
            close_idx = Some(pos + 1);
        }
    }

    let key_value = format!("{}: {}", key, value);
    match close_idx {
        Some(close) => {
            let prefix = format!("{}:", key);
            let existing = lines[1..close]
                .iter()
                .position(|l| l.trim_start().starts_with(&prefix));
            match existing {
                Some(i) => lines[i + 1] = key_value,
                None => lines.insert(close, key_value),
            }
        }
        None => {
            let mut new_lines = vec!["---".to_string(), key_value, "---".to_string()];
            new_lines.extend(lines);
            lines = new_lines;
        }
    }

    let joined = lines.join("\n");
    if content.ends_with('\n') && !joined.ends_with('\n') {
        format!("{}\n", joined)
    } else {
        joined
    }
}

#[tauri::command]
pub fn toggle_pin_note(
    workspace: State<'_, PathBuf>,
    db: State<'_, Arc<Database>>,
    file_path: String,
) -> Result<(), String> {
    let full_path = resolve_workspace_path(&workspace, &file_path)?;
    let content = std::fs::read_to_string(&full_path)
        .map_err(|e| format!("Failed to read file: {}", e))?;
    let pinned = crate::indexer::parser::parse_markdown(&content)
        .frontmatter
        .pinned
        .unwrap_or(false);
    let new_content =
        update_frontmatter_field(&content, "pinned", if pinned { "false" } else { "true" });
    std::fs::write(&full_path, &new_content)
        .map_err(|e| format!("Failed to write file: {}", e))?;
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    crate::indexer::index_single_file(&conn, &workspace, &full_path)?;
    Ok(())
}

#[tauri::command]
pub fn toggle_archive_note(
    workspace: State<'_, PathBuf>,
    db: State<'_, Arc<Database>>,
    file_path: String,
) -> Result<(), String> {
    let full_path = resolve_workspace_path(&workspace, &file_path)?;
    let content = std::fs::read_to_string(&full_path)
        .map_err(|e| format!("Failed to read file: {}", e))?;
    let archived = crate::indexer::parser::parse_markdown(&content)
        .frontmatter
        .archived
        .unwrap_or(false);
    let new_content = update_frontmatter_field(
        &content,
        "archived",
        if archived { "false" } else { "true" },
    );
    std::fs::write(&full_path, &new_content)
        .map_err(|e| format!("Failed to write file: {}", e))?;
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    crate::indexer::index_single_file(&conn, &workspace, &full_path)?;
    Ok(())
}

#[tauri::command]
pub fn apply_note_tags(
    workspace: State<'_, PathBuf>,
    db: State<'_, Arc<Database>>,
    file_path: String,
    tags: Vec<String>,
) -> Result<(), String> {
    let full_path = resolve_workspace_path(&workspace, &file_path)?;
    let content = std::fs::read_to_string(&full_path)
        .map_err(|e| format!("Failed to read file: {}", e))?;
    let value = format!("[{}]", tags.join(", "));
    let new_content = update_frontmatter_field(&content, "tags", &value);
    std::fs::write(&full_path, &new_content)
        .map_err(|e| format!("Failed to write file: {}", e))?;
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
    crate::indexer::index_single_file(&conn, &workspace, &full_path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frontmatter_field_added_when_missing() {
        let content = "---\ntitle: T\n---\nBody\n";
        let out = update_frontmatter_field(content, "pinned", "true");
        assert!(out.contains("pinned: true"));
        assert!(out.contains("title: T"));
        assert!(out.contains("\n---\nBody\n"));
    }

    #[test]
    fn frontmatter_field_updated_in_place() {
        let content = "---\ntitle: T\npinned: false\n---\nBody\n";
        let out = update_frontmatter_field(content, "pinned", "true");
        assert_eq!(out.matches("pinned:").count(), 1);
        assert!(out.contains("pinned: true"));
        assert!(out.starts_with("---\ntitle: T\npinned: true\n---\n"));
    }

    #[test]
    fn frontmatter_created_when_absent() {
        let content = "# Heading\nBody";
        let out = update_frontmatter_field(content, "archived", "true");
        assert!(out.starts_with("---\narchived: true\n---\n# Heading\nBody"));
    }

    #[test]
    fn tags_are_serialized_as_list() {
        let content = "---\ntitle: T\n---\n";
        let out = update_frontmatter_field(content, "tags", "[ops, launch]");
        assert!(out.contains("tags: [ops, launch]"));
    }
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
