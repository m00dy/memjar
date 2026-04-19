pub mod parser;
pub mod watcher;

use crate::db::Database;
use crate::db::schema;
use crate::models::note::Note;
use crate::models::task::Task;
use sha2::{Sha256, Digest};
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// Full re-index of the workspace. Scans all .md files, parses them, and upserts into DB.
pub fn reindex_workspace(db: &Database, workspace_path: &Path) -> Result<usize, String> {
    let md_files = collect_markdown_files(workspace_path);
    let conn = db.conn.lock().map_err(|e| format!("Lock error: {}", e))?;

    let mut count = 0;
    for file_path in &md_files {
        if let Err(e) = index_single_file(&conn, workspace_path, file_path) {
            log::warn!("Failed to index {}: {}", file_path.display(), e);
        } else {
            count += 1;
        }
    }

    // Remove notes whose files no longer exist
    let mut stmt = conn
        .prepare("SELECT id, file_path FROM notes")
        .map_err(|e| format!("Prepare error: {}", e))?;
    let existing: Vec<(String, String)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .map_err(|e| format!("Query error: {}", e))?
        .filter_map(|r| r.ok())
        .collect();

    for (id, fp) in existing {
        let abs = workspace_path.join(&fp);
        if !abs.exists() {
            schema::delete_note_by_path(&conn, &fp).ok();
            log::info!("Removed stale note: {}", fp);
        }
        let _ = id; // used by delete cascade
    }

    Ok(count)
}

/// Index a single file: parse it and upsert note/tasks/links/tags/FTS.
pub fn index_single_file(
    conn: &rusqlite::Connection,
    workspace_path: &Path,
    file_path: &Path,
) -> Result<(), String> {
    let rel_path = file_path
        .strip_prefix(workspace_path)
        .map_err(|_| "Path is not inside workspace".to_string())?
        .to_string_lossy()
        .to_string();

    // Skip dotfiles and the .memjar directory
    if rel_path.starts_with('.') || rel_path.starts_with(".memjar") {
        return Ok(());
    }

    let raw = std::fs::read_to_string(file_path)
        .map_err(|e| format!("Read error: {}", e))?;

    let content_hash = compute_hash(&raw);

    // Skip if hash is unchanged
    if let Ok(Some(existing_hash)) = schema::get_note_hash_by_path(conn, &rel_path) {
        if existing_hash == content_hash {
            return Ok(());
        }
    }

    let parsed = parser::parse_markdown(&raw);
    let now = chrono::Utc::now().to_rfc3339();

    let note_id = parsed
        .frontmatter
        .id
        .clone()
        .unwrap_or_else(|| Uuid::new_v4().to_string());

    let title = parsed
        .frontmatter
        .title
        .clone()
        .unwrap_or_else(|| title_from_filename(file_path));

    let word_count = raw.split_whitespace().count() as i64;
    let task_open = parsed.tasks.iter().filter(|t| !t.checked).count() as i64;
    let task_done = parsed.tasks.iter().filter(|t| t.checked).count() as i64;

    let note = Note {
        id: note_id.clone(),
        file_path: rel_path.clone(),
        title: title.clone(),
        project: parsed.frontmatter.project.clone(),
        created_at: parsed.frontmatter.created_at.clone().unwrap_or_else(|| now.clone()),
        updated_at: parsed.frontmatter.updated_at.clone().unwrap_or_else(|| now.clone()),
        archived: parsed.frontmatter.archived.unwrap_or(false),
        pinned: parsed.frontmatter.pinned.unwrap_or(false),
        content_hash,
        word_count,
        task_open_count: task_open,
        task_done_count: task_done,
    };

    schema::upsert_note(conn, &note)?;

    // Tags
    let tags = parsed.frontmatter.tags.clone().unwrap_or_default();
    schema::set_note_tags(conn, &note_id, &tags)?;

    // Tasks — inherit note-level due/priority if task doesn't have its own
    let note_due = parsed.frontmatter.due.clone();
    let note_priority = parsed.frontmatter.priority.clone();
    let tasks: Vec<Task> = parsed
        .tasks
        .iter()
        .enumerate()
        .map(|(i, pt)| {
            let status = if pt.checked {
                "done".to_string()
            } else {
                pt.status.clone().unwrap_or_else(|| "todo".to_string())
            };
            Task {
                id: Uuid::new_v4().to_string(),
                note_id: note_id.clone(),
                block_ref: format!("L{}", pt.line_number),
                text: pt.text.clone(),
                status,
                priority: pt.priority.clone().or_else(|| note_priority.clone()),
                project: pt.project.clone().or_else(|| parsed.frontmatter.project.clone()),
                due_at: pt.due.clone().or_else(|| note_due.clone()),
                scheduled_at: pt.scheduled.clone(),
                completed_at: None,
                position: i as i64,
                is_recurring: false,
                tags: pt.tags.clone().unwrap_or_default(),
            }
        })
        .collect();

    schema::replace_tasks_for_note(conn, &note_id, &tasks)?;

    // Links
    let links: Vec<(String, String)> = parsed
        .links
        .iter()
        .map(|l| (l.raw_target.clone(), l.link_type.clone()))
        .collect();
    schema::replace_links_for_note(conn, &note_id, &links)?;

    // FTS
    schema::update_fts(conn, &note_id, &title, &parsed.content)?;

    Ok(())
}

fn collect_markdown_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if let Ok(entries) = glob::glob(&format!("{}/**/*.md", dir.display())) {
        for entry in entries.flatten() {
            // Skip hidden directories and .memjar
            let rel = entry.strip_prefix(dir).unwrap_or(&entry);
            let rel_str = rel.to_string_lossy();
            if rel_str.starts_with('.') || rel_str.contains("/.") {
                continue;
            }
            files.push(entry);
        }
    }
    files
}

fn title_from_filename(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "Untitled".to_string())
}

fn compute_hash(content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    hex::encode(hasher.finalize())
}
