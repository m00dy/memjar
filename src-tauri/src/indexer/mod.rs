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

    // Notes without a frontmatter `id` must keep a stable identity across
    // edits: reuse the existing row's id instead of minting a new UUID every
    // time the file changes (which broke re-indexing and note references).
    let note_id = parsed.frontmatter.id.clone().or_else(|| {
        conn.query_row(
            "SELECT id FROM notes WHERE file_path = ?1",
            rusqlite::params![rel_path],
            |row| row.get(0),
        )
        .ok()
    }).unwrap_or_else(|| Uuid::new_v4().to_string());

    // If the same file is now indexed under a different id (e.g. the user
    // changed the frontmatter id), remove the stale row so the unique
    // file_path constraint doesn't reject the upsert.
    conn.execute(
        "DELETE FROM notes WHERE file_path = ?1 AND id != ?2",
        rusqlite::params![rel_path, note_id],
    )
    .map_err(|e| format!("Failed to clean stale note row: {}", e))?;

    let title = parsed
        .frontmatter
        .title
        .clone()
        .unwrap_or_else(|| title_from_filename(file_path));

    let word_count = raw.split_whitespace().count() as i64;
    let task_open = parsed.tasks.iter().filter(|t| !t.checked).count() as i64;
    let task_done = parsed.tasks.iter().filter(|t| t.checked).count() as i64;

    // Keep the original creation time when the file has no createdAt
    // frontmatter field (otherwise every edit would look like a new note).
    let existing_created_at: Option<String> = conn
        .query_row(
            "SELECT created_at FROM notes WHERE file_path = ?1",
            rusqlite::params![rel_path],
            |row| row.get(0),
        )
        .ok();
    let created_at = parsed
        .frontmatter
        .created_at
        .clone()
        .or(existing_created_at)
        .unwrap_or_else(|| now.clone());

    // The file content changed, so surface it as recently updated even when
    // the frontmatter carries a stale updatedAt value. Unparseable values are
    // kept untouched.
    let updated_at = match parsed.frontmatter.updated_at.clone() {
        Some(fm_ts) => {
            let fm_dt = chrono::DateTime::parse_from_rfc3339(&fm_ts).ok();
            let now_dt = chrono::DateTime::parse_from_rfc3339(&now).ok();
            match (fm_dt, now_dt) {
                (Some(fm), Some(n)) => {
                    if fm >= n {
                        fm_ts
                    } else {
                        now.clone()
                    }
                }
                _ => fm_ts,
            }
        }
        None => now.clone(),
    };

    let note = Note {
        id: note_id.clone(),
        file_path: rel_path.clone(),
        title: title.clone(),
        project: parsed.frontmatter.project.clone(),
        created_at,
        updated_at,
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
                completed_at: pt.completed_at.clone(),
                position: i as i64,
                is_recurring: pt.recurrence.is_some(),
                recurrence: pt.recurrence.clone(),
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

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::params;
    use std::path::PathBuf;

    fn temp_workspace(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "memjar-indexer-test-{}-{}",
            tag,
            Uuid::new_v4()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn created_at_is_preserved_without_frontmatter() {
        let ws = temp_workspace("created");
        let db = crate::db::Database::new(&ws).unwrap();
        let file = ws.join("note.md");
        std::fs::write(&file, "# One\nhello").unwrap();

        let conn = db.conn.lock().unwrap();
        index_single_file(&conn, &ws, &file).unwrap();
        let (id, created1): (String, String) = conn
            .query_row("SELECT id, created_at FROM notes", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .unwrap();

        std::thread::sleep(std::time::Duration::from_millis(10));
        std::fs::write(&file, "# One\nhello changed").unwrap();
        index_single_file(&conn, &ws, &file).unwrap();

        let created2: String = conn
            .query_row("SELECT created_at FROM notes WHERE id = ?1", params![id], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(created1, created2, "created_at must not drift on edits");
        drop(conn);
        std::fs::remove_dir_all(&ws).ok();
    }

    #[test]
    fn stale_frontmatter_updated_at_is_bumped_on_edit() {
        let ws = temp_workspace("updated");
        let db = crate::db::Database::new(&ws).unwrap();
        let file = ws.join("note.md");
        std::fs::write(
            &file,
            "---\ntitle: T\nupdatedAt: 2020-01-01T00:00:00Z\n---\nold",
        )
        .unwrap();

        let conn = db.conn.lock().unwrap();
        index_single_file(&conn, &ws, &file).unwrap();

        std::thread::sleep(std::time::Duration::from_millis(10));
        std::fs::write(
            &file,
            "---\ntitle: T\nupdatedAt: 2020-01-01T00:00:00Z\n---\nnew content",
        )
        .unwrap();
        index_single_file(&conn, &ws, &file).unwrap();

        let updated: String = conn
            .query_row("SELECT updated_at FROM notes", [], |r| r.get(0))
            .unwrap();
        assert!(
            updated > "2020-01-01T00:00:00Z".to_string(),
            "edited notes should surface as recently updated"
        );
        drop(conn);
        std::fs::remove_dir_all(&ws).ok();
    }

    #[test]
    fn completed_metadata_is_indexed() {
        let ws = temp_workspace("completed");
        let db = crate::db::Database::new(&ws).unwrap();
        let file = ws.join("note.md");
        std::fs::write(&file, "- [x] Done\n  completed:: 2026-08-10\n").unwrap();

        let conn = db.conn.lock().unwrap();
        index_single_file(&conn, &ws, &file).unwrap();
        let completed: String = conn
            .query_row("SELECT completed_at FROM tasks", [], |r| r.get(0))
            .unwrap();
        assert_eq!(completed, "2026-08-10");
        drop(conn);
        std::fs::remove_dir_all(&ws).ok();
    }
}
