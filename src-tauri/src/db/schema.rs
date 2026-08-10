// Schema helpers - query builders for the database layer
use rusqlite::{params, Connection};
use crate::models::note::{Note, NoteListItem};
use crate::models::task::{Task, TaskListItem};

// ── Notes ──

pub fn upsert_note(conn: &Connection, note: &Note) -> Result<(), String> {
    conn.execute(
        "INSERT INTO notes (id, file_path, title, project, created_at, updated_at, archived, pinned, content_hash, word_count, task_open_count, task_done_count)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
         ON CONFLICT(id) DO UPDATE SET
            file_path=excluded.file_path, title=excluded.title, project=excluded.project,
            updated_at=excluded.updated_at, archived=excluded.archived, pinned=excluded.pinned,
            content_hash=excluded.content_hash, word_count=excluded.word_count,
            task_open_count=excluded.task_open_count, task_done_count=excluded.task_done_count",
        params![
            note.id, note.file_path, note.title, note.project,
            note.created_at, note.updated_at, note.archived as i32, note.pinned as i32,
            note.content_hash, note.word_count, note.task_open_count, note.task_done_count,
        ],
    )
    .map_err(|e| format!("Failed to upsert note: {}", e))?;
    Ok(())
}

pub fn delete_note_by_path(conn: &Connection, file_path: &str) -> Result<(), String> {
    // Remove the FTS entry first so deleted notes can't match search terms.
    conn.execute(
        "DELETE FROM notes_fts WHERE rowid = (SELECT rowid FROM notes WHERE file_path = ?1)",
        params![file_path],
    )
    .ok();
    conn.execute("DELETE FROM notes WHERE file_path = ?1", params![file_path])
        .map_err(|e| format!("Failed to delete note: {}", e))?;
    Ok(())
}

pub fn get_note_by_id(conn: &Connection, id: &str) -> Result<Option<Note>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, file_path, title, project, created_at, updated_at, archived, pinned, content_hash, word_count, task_open_count, task_done_count
             FROM notes WHERE id = ?1",
        )
        .map_err(|e| format!("Prepare error: {}", e))?;

    let mut rows = stmt
        .query_map(params![id], |row| {
            Ok(Note {
                id: row.get(0)?,
                file_path: row.get(1)?,
                title: row.get(2)?,
                project: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
                archived: row.get::<_, i32>(6)? != 0,
                pinned: row.get::<_, i32>(7)? != 0,
                content_hash: row.get(8)?,
                word_count: row.get(9)?,
                task_open_count: row.get(10)?,
                task_done_count: row.get(11)?,
            })
        })
        .map_err(|e| format!("Query error: {}", e))?;

    match rows.next() {
        Some(Ok(note)) => Ok(Some(note)),
        Some(Err(e)) => Err(format!("Row error: {}", e)),
        None => Ok(None),
    }
}

pub fn get_note_hash_by_path(conn: &Connection, file_path: &str) -> Result<Option<String>, String> {
    let mut stmt = conn
        .prepare("SELECT content_hash FROM notes WHERE file_path = ?1")
        .map_err(|e| format!("Prepare error: {}", e))?;
    let mut rows = stmt
        .query_map(params![file_path], |row| row.get::<_, String>(0))
        .map_err(|e| format!("Query error: {}", e))?;
    match rows.next() {
        Some(Ok(hash)) => Ok(Some(hash)),
        Some(Err(e)) => Err(format!("Row error: {}", e)),
        None => Ok(None),
    }
}

pub fn list_notes(conn: &Connection) -> Result<Vec<NoteListItem>, String> {
    list_notes_filtered(conn, false)
}

pub fn list_archived_notes(conn: &Connection) -> Result<Vec<NoteListItem>, String> {
    list_notes_filtered(conn, true)
}

fn list_notes_filtered(conn: &Connection, archived: bool) -> Result<Vec<NoteListItem>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT n.id, n.file_path, n.title, n.project, n.updated_at, n.pinned, n.task_open_count, n.task_done_count
             FROM notes n WHERE n.archived = ?1 ORDER BY n.pinned DESC, n.updated_at DESC",
        )
        .map_err(|e| format!("Prepare error: {}", e))?;

    let notes: Vec<NoteListItem> = stmt
        .query_map(params![archived as i32], |row| {
            Ok(NoteListItem {
                id: row.get(0)?,
                file_path: row.get(1)?,
                title: row.get(2)?,
                project: row.get(3)?,
                updated_at: row.get(4)?,
                pinned: row.get::<_, i32>(5)? != 0,
                tags: Vec::new(), // filled below
                task_open_count: row.get(6)?,
                task_done_count: row.get(7)?,
            })
        })
        .map_err(|e| format!("Query error: {}", e))?
        .filter_map(|r| r.ok())
        .collect();

    // Batch-fetch tags
    let mut result = notes;
    for note in &mut result {
        let mut tag_stmt = conn
            .prepare("SELECT tag FROM note_tags WHERE note_id = ?1")
            .map_err(|e| format!("Prepare error: {}", e))?;
        let tags: Vec<String> = tag_stmt
            .query_map(params![note.id], |row| row.get(0))
            .map_err(|e| format!("Query error: {}", e))?
            .filter_map(|r| r.ok())
            .collect();
        note.tags = tags;
    }

    Ok(result)
}

// ── Tags ──

pub fn set_note_tags(conn: &Connection, note_id: &str, tags: &[String]) -> Result<(), String> {
    conn.execute("DELETE FROM note_tags WHERE note_id = ?1", params![note_id])
        .map_err(|e| format!("Delete tags error: {}", e))?;
    for tag in tags {
        conn.execute(
            "INSERT OR IGNORE INTO note_tags (note_id, tag) VALUES (?1, ?2)",
            params![note_id, tag],
        )
        .map_err(|e| format!("Insert tag error: {}", e))?;
    }
    Ok(())
}

pub fn list_all_tags(conn: &Connection) -> Result<Vec<String>, String> {
    let mut stmt = conn
        .prepare("SELECT DISTINCT tag FROM note_tags ORDER BY tag")
        .map_err(|e| format!("Prepare error: {}", e))?;
    let tags: Vec<String> = stmt
        .query_map([], |row| row.get(0))
        .map_err(|e| format!("Query error: {}", e))?
        .filter_map(|r| r.ok())
        .collect();
    Ok(tags)
}

pub fn list_all_projects(conn: &Connection) -> Result<Vec<String>, String> {
    let mut stmt = conn
        .prepare("SELECT DISTINCT project FROM notes WHERE project IS NOT NULL AND project != '' ORDER BY project")
        .map_err(|e| format!("Prepare error: {}", e))?;
    let projects: Vec<String> = stmt
        .query_map([], |row| row.get(0))
        .map_err(|e| format!("Query error: {}", e))?
        .filter_map(|r| r.ok())
        .collect();
    Ok(projects)
}

// ── Tasks ──

pub fn replace_tasks_for_note(conn: &Connection, note_id: &str, tasks: &[Task]) -> Result<(), String> {
    // Delete old tasks and their tags
    conn.execute(
        "DELETE FROM task_tags WHERE task_id IN (SELECT id FROM tasks WHERE note_id = ?1)",
        params![note_id],
    )
    .map_err(|e| format!("Delete task tags error: {}", e))?;
    conn.execute("DELETE FROM tasks WHERE note_id = ?1", params![note_id])
        .map_err(|e| format!("Delete tasks error: {}", e))?;

    for task in tasks {
        conn.execute(
            "INSERT INTO tasks (id, note_id, block_ref, text, status, priority, project, due_at, scheduled_at, completed_at, position, is_recurring, recurrence)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                task.id, task.note_id, task.block_ref, task.text, task.status,
                task.priority, task.project, task.due_at, task.scheduled_at,
                task.completed_at, task.position, task.is_recurring as i32,
                task.recurrence,
            ],
        )
        .map_err(|e| format!("Insert task error: {}", e))?;

        for tag in &task.tags {
            conn.execute(
                "INSERT OR IGNORE INTO task_tags (task_id, tag) VALUES (?1, ?2)",
                params![task.id, tag],
            )
            .map_err(|e| format!("Insert task tag error: {}", e))?;
        }
    }
    Ok(())
}

pub fn list_tasks_today(conn: &Connection, today: &str) -> Result<Vec<TaskListItem>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT t.id, t.note_id, n.title, t.text, t.status, t.priority, t.project, t.due_at, t.scheduled_at, n.file_path, t.recurrence
             FROM tasks t JOIN notes n ON t.note_id = n.id
             WHERE t.status != 'done' AND t.status != 'canceled'
               AND (t.due_at <= ?1 OR t.scheduled_at <= ?1)
             ORDER BY
               CASE t.priority WHEN 'urgent' THEN 0 WHEN 'high' THEN 1 WHEN 'normal' THEN 2 WHEN 'low' THEN 3 ELSE 4 END,
               t.due_at ASC NULLS LAST",
        )
        .map_err(|e| format!("Prepare error: {}", e))?;

    let tasks = query_task_list(&mut stmt, params![today])?;
    Ok(tasks)
}

pub fn list_tasks_all_open(conn: &Connection) -> Result<Vec<TaskListItem>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT t.id, t.note_id, n.title, t.text, t.status, t.priority, t.project, t.due_at, t.scheduled_at, n.file_path
             FROM tasks t JOIN notes n ON t.note_id = n.id
             WHERE t.status != 'done' AND t.status != 'canceled'
             ORDER BY t.due_at ASC NULLS LAST, t.position ASC",
        )
        .map_err(|e| format!("Prepare error: {}", e))?;

    let tasks = query_task_list(&mut stmt, [])?;
    Ok(tasks)
}

pub fn list_tasks_completed_on(conn: &Connection, date: &str) -> Result<Vec<TaskListItem>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT t.id, t.note_id, n.title, t.text, t.status, t.priority, t.project, t.due_at, t.scheduled_at, n.file_path, t.recurrence
             FROM tasks t JOIN notes n ON t.note_id = n.id
             WHERE t.status = 'done' AND t.completed_at = ?1
             ORDER BY t.position ASC",
        )
        .map_err(|e| format!("Prepare error: {}", e))?;

    query_task_list(&mut stmt, params![date])
}

fn query_task_list(
    stmt: &mut rusqlite::Statement,
    params: impl rusqlite::Params,
) -> Result<Vec<TaskListItem>, String> {
    let items: Vec<TaskListItem> = stmt
        .query_map(params, |row| {
            Ok(TaskListItem {
                id: row.get(0)?,
                note_id: row.get(1)?,
                note_title: row.get(2)?,
                text: row.get(3)?,
                status: row.get(4)?,
                priority: row.get(5)?,
                project: row.get(6)?,
                due_at: row.get(7)?,
                scheduled_at: row.get(8)?,
                file_path: row.get(9)?,
                recurrence: row.get(10)?,
                tags: Vec::new(),
            })
        })
        .map_err(|e| format!("Query error: {}", e))?
        .filter_map(|r| r.ok())
        .collect();
    Ok(items)
}

// ── Links ──

pub fn replace_links_for_note(
    conn: &Connection,
    source_note_id: &str,
    links: &[(String, String)], // (raw_target, link_type)
) -> Result<(), String> {
    conn.execute(
        "DELETE FROM links WHERE source_note_id = ?1",
        params![source_note_id],
    )
    .map_err(|e| format!("Delete links error: {}", e))?;

    for (raw_target, link_type) in links {
        // Try to resolve target_note_id
        let mut target_stmt = conn
            .prepare("SELECT id FROM notes WHERE title = ?1 OR file_path LIKE '%' || ?1 || '.md'")
            .map_err(|e| format!("Prepare error: {}", e))?;
        let target_id: Option<String> = target_stmt
            .query_map(params![raw_target], |row| row.get(0))
            .map_err(|e| format!("Query error: {}", e))?
            .filter_map(|r| r.ok())
            .next();

        conn.execute(
            "INSERT OR REPLACE INTO links (source_note_id, target_note_id, raw_target, link_type)
             VALUES (?1, ?2, ?3, ?4)",
            params![source_note_id, target_id, raw_target, link_type],
        )
        .map_err(|e| format!("Insert link error: {}", e))?;
    }
    Ok(())
}

pub fn get_backlinks(conn: &Connection, note_id: &str) -> Result<Vec<NoteListItem>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT n.id, n.file_path, n.title, n.project, n.updated_at, n.pinned, n.task_open_count, n.task_done_count
             FROM notes n
             JOIN links l ON l.source_note_id = n.id
             WHERE l.target_note_id = ?1
             ORDER BY n.updated_at DESC",
        )
        .map_err(|e| format!("Prepare error: {}", e))?;

    let notes: Vec<NoteListItem> = stmt
        .query_map(params![note_id], |row| {
            Ok(NoteListItem {
                id: row.get(0)?,
                file_path: row.get(1)?,
                title: row.get(2)?,
                project: row.get(3)?,
                updated_at: row.get(4)?,
                pinned: row.get::<_, i32>(5)? != 0,
                tags: Vec::new(),
                task_open_count: row.get(6)?,
                task_done_count: row.get(7)?,
            })
        })
        .map_err(|e| format!("Query error: {}", e))?
        .filter_map(|r| r.ok())
        .collect();

    Ok(notes)
}

// ── Search (FTS5) ──

pub fn update_fts(conn: &Connection, note_id: &str, title: &str, content: &str) -> Result<(), String> {
    // Delete old entry by rowid if it exists
    // FTS5 external content: we manage inserts/deletes manually
    conn.execute(
        "DELETE FROM notes_fts WHERE rowid = (SELECT rowid FROM notes WHERE id = ?1)",
        params![note_id],
    )
    .map_err(|e| format!("FTS delete error: {}", e))?;

    conn.execute(
        "INSERT INTO notes_fts (rowid, title, content) VALUES ((SELECT rowid FROM notes WHERE id = ?1), ?2, ?3)",
        params![note_id, title, content],
    )
    .map_err(|e| format!("FTS insert error: {}", e))?;

    Ok(())
}

enum SearchFilter {
    Tag(String),
    Project(String),
    Due(String),
    IsOpen,
    IsDone,
}

fn parse_search_filters(query: &str) -> (Vec<SearchFilter>, Vec<String>) {
    let mut filters = Vec::new();
    let mut terms = Vec::new();

    for token in query.split_whitespace() {
        if let Some(rest) = token.strip_prefix("tag:") {
            if !rest.is_empty() {
                filters.push(SearchFilter::Tag(rest.to_string()));
                continue;
            }
        }
        if let Some(rest) = token.strip_prefix("project:") {
            if !rest.is_empty() {
                filters.push(SearchFilter::Project(rest.to_string()));
                continue;
            }
        }
        if let Some(rest) = token.strip_prefix("due:") {
            if !rest.is_empty() {
                filters.push(SearchFilter::Due(rest.to_string()));
                continue;
            }
        }
        if token == "is:open" {
            filters.push(SearchFilter::IsOpen);
            continue;
        }
        if token == "is:done" {
            filters.push(SearchFilter::IsDone);
            continue;
        }
        terms.push(token.to_string());
    }

    (filters, terms)
}

fn row_to_note(row: &rusqlite::Row<'_>) -> rusqlite::Result<NoteListItem> {
    Ok(NoteListItem {
        id: row.get(0)?,
        file_path: row.get(1)?,
        title: row.get(2)?,
        project: row.get(3)?,
        updated_at: row.get(4)?,
        pinned: row.get::<_, i32>(5)? != 0,
        tags: Vec::new(),
        task_open_count: row.get(6)?,
        task_done_count: row.get(7)?,
    })
}

pub fn search_notes(conn: &Connection, query: &str) -> Result<Vec<NoteListItem>, String> {
    if query.trim().is_empty() {
        return Ok(Vec::new());
    }

    let (filters, raw_terms) = parse_search_filters(query);
    let terms: Vec<String> = raw_terms
        .iter()
        .map(|w| w.replace('"', ""))
        .filter(|w| !w.is_empty())
        .collect();

    if filters.is_empty() && terms.is_empty() {
        return Ok(Vec::new());
    }

    // Plain text search keeps the original FTS behavior (relevance ranking).
    if filters.is_empty() {
        let fts_query = terms
            .iter()
            .map(|w| format!("\"{}\"*", w))
            .collect::<Vec<_>>()
            .join(" ");

        let fts_result = (|| -> Result<Vec<NoteListItem>, String> {
            let mut stmt = conn
                .prepare(
                    "SELECT n.id, n.file_path, n.title, n.project, n.updated_at, n.pinned, n.task_open_count, n.task_done_count
                     FROM notes n
                     JOIN notes_fts f ON f.rowid = n.rowid
                     WHERE notes_fts MATCH ?1
                     ORDER BY rank
                     LIMIT 50",
                )
                .map_err(|e| format!("Prepare error: {}", e))?;
            let rows = stmt
                .query_map(params![fts_query], row_to_note)
                .map_err(|e| format!("Search error: {}", e))?;
            Ok(rows.filter_map(|r| r.ok()).collect())
        })();

        if let Ok(notes) = fts_result {
            return Ok(notes);
        }

        // FTS5 can reject exotic input (e.g. punctuation-only queries). Fall
        // back to a simple title substring match instead of failing.
        let like = format!("%{}%", terms.join(" "));
        let mut stmt = conn
            .prepare(
                "SELECT n.id, n.file_path, n.title, n.project, n.updated_at, n.pinned, n.task_open_count, n.task_done_count
                 FROM notes n
                 WHERE n.archived = 0 AND n.title LIKE ?1
                 ORDER BY n.updated_at DESC
                 LIMIT 50",
            )
            .map_err(|e| format!("Prepare error: {}", e))?;
        let notes: Vec<NoteListItem> = stmt
            .query_map(params![like], row_to_note)
            .map_err(|e| format!("Search error: {}", e))?
            .filter_map(|r| r.ok())
            .collect();
        return Ok(notes);
    }

    // Filtered search: build clauses for each filter, plus FTS text match when
    // the user typed terms. Unknown prefixes are searched as plain text.
    let mut clauses = vec!["n.archived = 0".to_string()];
    let mut params: Vec<rusqlite::types::Value> = Vec::new();

    for filter in &filters {
        match filter {
            SearchFilter::Tag(tag) => {
                clauses.push(
                    "EXISTS (SELECT 1 FROM note_tags nt WHERE nt.note_id = n.id AND nt.tag = ?)"
                        .to_string(),
                );
                params.push(tag.clone().into());
            }
            SearchFilter::Project(project) => {
                clauses.push("n.project = ?".to_string());
                params.push(project.clone().into());
            }
            SearchFilter::Due(date) => {
                clauses.push(
                    "EXISTS (SELECT 1 FROM tasks t WHERE t.note_id = n.id AND t.due_at = ?)"
                        .to_string(),
                );
                params.push(date.clone().into());
            }
            SearchFilter::IsOpen => {
                clauses.push("n.task_open_count > 0".to_string());
            }
            SearchFilter::IsDone => {
                clauses.push("n.task_done_count > 0".to_string());
            }
        }
    }

    let like = format!("%{}%", terms.join(" "));
    let fts_query = terms
        .iter()
        .map(|w| format!("\"{}\"*", w))
        .collect::<Vec<_>>()
        .join(" ");

    let run = |text_clause: &str, text_param: Option<&rusqlite::types::Value>| {
        let mut sql = format!(
            "SELECT n.id, n.file_path, n.title, n.project, n.updated_at, n.pinned, n.task_open_count, n.task_done_count
             FROM notes n WHERE {}",
            clauses.join(" AND ")
        );
        let mut values: Vec<rusqlite::types::Value> = params.clone();
        if let Some(param) = text_param {
            sql.push_str(" AND ");
            sql.push_str(text_clause);
            values.push(param.clone());
        }
        sql.push_str(" ORDER BY n.updated_at DESC LIMIT 50");

        let mut stmt = conn.prepare(&sql).map_err(|e| format!("Prepare error: {}", e))?;
        let rows = stmt
            .query_map(rusqlite::params_from_iter(values.iter()), row_to_note)
            .map_err(|e| format!("Search error: {}", e))?;
        Ok::<Vec<NoteListItem>, String>(rows.filter_map(|r| r.ok()).collect())
    };

    if terms.is_empty() {
        return run("", None);
    }

    let fts_value: rusqlite::types::Value = fts_query.into();
    match run(
        "n.rowid IN (SELECT rowid FROM notes_fts WHERE notes_fts MATCH ?)",
        Some(&fts_value),
    ) {
        Ok(notes) => Ok(notes),
        Err(_) => {
            let like_value: rusqlite::types::Value = like.into();
            run("n.title LIKE ?", Some(&like_value))
        }
    }
}

// ── App State ──

pub fn get_app_state(conn: &Connection, key: &str) -> Result<Option<String>, String> {
    let mut stmt = conn
        .prepare("SELECT value_json FROM app_state WHERE key = ?1")
        .map_err(|e| format!("Prepare error: {}", e))?;
    let mut rows = stmt
        .query_map(params![key], |row| row.get::<_, String>(0))
        .map_err(|e| format!("Query error: {}", e))?;
    match rows.next() {
        Some(Ok(val)) => Ok(Some(val)),
        _ => Ok(None),
    }
}

pub fn set_app_state(conn: &Connection, key: &str, value_json: &str) -> Result<(), String> {
    conn.execute(
        "INSERT INTO app_state (key, value_json) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json",
        params![key, value_json],
    )
    .map_err(|e| format!("Set state error: {}", e))?;
    Ok(())
}

// ── Filtered queries for Projects / Tags ──

pub fn list_notes_by_project(conn: &Connection, project: &str) -> Result<Vec<NoteListItem>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT n.id, n.file_path, n.title, n.project, n.updated_at, n.pinned, n.task_open_count, n.task_done_count
             FROM notes n WHERE n.archived = 0 AND n.project = ?1
             ORDER BY n.pinned DESC, n.updated_at DESC",
        )
        .map_err(|e| format!("Prepare error: {}", e))?;

    let mut notes: Vec<NoteListItem> = stmt
        .query_map(params![project], |row| {
            Ok(NoteListItem {
                id: row.get(0)?,
                file_path: row.get(1)?,
                title: row.get(2)?,
                project: row.get(3)?,
                updated_at: row.get(4)?,
                pinned: row.get::<_, i32>(5)? != 0,
                tags: Vec::new(),
                task_open_count: row.get(6)?,
                task_done_count: row.get(7)?,
            })
        })
        .map_err(|e| format!("Query error: {}", e))?
        .filter_map(|r| r.ok())
        .collect();

    for note in &mut notes {
        let mut tag_stmt = conn
            .prepare("SELECT tag FROM note_tags WHERE note_id = ?1")
            .map_err(|e| format!("Prepare error: {}", e))?;
        let tags: Vec<String> = tag_stmt
            .query_map(params![note.id], |row| row.get(0))
            .map_err(|e| format!("Query error: {}", e))?
            .filter_map(|r| r.ok())
            .collect();
        note.tags = tags;
    }

    Ok(notes)
}

pub fn list_notes_by_tag(conn: &Connection, tag: &str) -> Result<Vec<NoteListItem>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT n.id, n.file_path, n.title, n.project, n.updated_at, n.pinned, n.task_open_count, n.task_done_count
             FROM notes n
             JOIN note_tags nt ON nt.note_id = n.id
             WHERE n.archived = 0 AND nt.tag = ?1
             ORDER BY n.pinned DESC, n.updated_at DESC",
        )
        .map_err(|e| format!("Prepare error: {}", e))?;

    let mut notes: Vec<NoteListItem> = stmt
        .query_map(params![tag], |row| {
            Ok(NoteListItem {
                id: row.get(0)?,
                file_path: row.get(1)?,
                title: row.get(2)?,
                project: row.get(3)?,
                updated_at: row.get(4)?,
                pinned: row.get::<_, i32>(5)? != 0,
                tags: Vec::new(),
                task_open_count: row.get(6)?,
                task_done_count: row.get(7)?,
            })
        })
        .map_err(|e| format!("Query error: {}", e))?
        .filter_map(|r| r.ok())
        .collect();

    for note in &mut notes {
        let mut tag_stmt = conn
            .prepare("SELECT tag FROM note_tags WHERE note_id = ?1")
            .map_err(|e| format!("Prepare error: {}", e))?;
        let tags: Vec<String> = tag_stmt
            .query_map(params![note.id], |row| row.get(0))
            .map_err(|e| format!("Query error: {}", e))?
            .filter_map(|r| r.ok())
            .collect();
        note.tags = tags;
    }

    Ok(notes)
}

pub fn list_tasks_by_project(conn: &Connection, project: &str) -> Result<Vec<TaskListItem>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT t.id, t.note_id, n.title, t.text, t.status, t.priority, t.project, t.due_at, t.scheduled_at, n.file_path, t.recurrence
             FROM tasks t JOIN notes n ON t.note_id = n.id
             WHERE t.project = ?1
             ORDER BY
               CASE t.status WHEN 'todo' THEN 0 WHEN 'in-progress' THEN 1 WHEN 'done' THEN 2 WHEN 'canceled' THEN 3 ELSE 4 END,
               t.due_at ASC NULLS LAST, t.position ASC",
        )
        .map_err(|e| format!("Prepare error: {}", e))?;

    query_task_list(&mut stmt, params![project])
}

pub fn list_tasks_by_tag(conn: &Connection, tag: &str) -> Result<Vec<TaskListItem>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT t.id, t.note_id, n.title, t.text, t.status, t.priority, t.project, t.due_at, t.scheduled_at, n.file_path, t.recurrence
             FROM tasks t
             JOIN notes n ON t.note_id = n.id
             JOIN task_tags tt ON tt.task_id = t.id
             WHERE tt.tag = ?1
             ORDER BY t.due_at ASC NULLS LAST, t.position ASC",
        )
        .map_err(|e| format!("Prepare error: {}", e))?;

    query_task_list(&mut stmt, params![tag])
}

// ── Calendar ──

pub fn list_tasks_in_range(conn: &Connection, start_date: &str, end_date: &str) -> Result<Vec<TaskListItem>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT t.id, t.note_id, n.title, t.text, t.status, t.priority, t.project, t.due_at, t.scheduled_at, n.file_path, t.recurrence
             FROM tasks t JOIN notes n ON t.note_id = n.id
             WHERE t.due_at IS NOT NULL AND t.due_at >= ?1 AND t.due_at <= ?2
             ORDER BY t.due_at ASC, t.position ASC",
        )
        .map_err(|e| format!("Prepare error: {}", e))?;

    query_task_list(&mut stmt, params![start_date, end_date])
}

pub fn update_task_due(conn: &Connection, task_id: &str, new_due: &str) -> Result<(), String> {
    conn.execute(
        "UPDATE tasks SET due_at = ?1 WHERE id = ?2",
        params![new_due, task_id],
    )
    .map_err(|e| format!("Update task due error: {}", e))?;
    Ok(())
}

pub fn get_task_file_info(conn: &Connection, task_id: &str) -> Result<(String, String, String), String> {
    let mut stmt = conn
        .prepare("SELECT t.block_ref, t.note_id, n.file_path FROM tasks t JOIN notes n ON t.note_id = n.id WHERE t.id = ?1")
        .map_err(|e| format!("Prepare error: {}", e))?;
    stmt.query_row(params![task_id], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .map_err(|e| format!("Task not found: {}", e))
}

pub fn get_note_by_title(conn: &Connection, title: &str) -> Result<Option<NoteListItem>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT n.id, n.file_path, n.title, n.project, n.updated_at, n.pinned, n.task_open_count, n.task_done_count
             FROM notes n WHERE n.title = ?1 AND n.archived = 0
             ORDER BY n.updated_at DESC LIMIT 1",
        )
        .map_err(|e| format!("Prepare error: {}", e))?;
    let mut rows = stmt
        .query_map(params![title], |row| {
            Ok(NoteListItem {
                id: row.get(0)?,
                file_path: row.get(1)?,
                title: row.get(2)?,
                project: row.get(3)?,
                updated_at: row.get(4)?,
                pinned: row.get::<_, i32>(5)? != 0,
                tags: Vec::new(),
                task_open_count: row.get(6)?,
                task_done_count: row.get(7)?,
            })
        })
        .map_err(|e| format!("Query error: {}", e))?;
    match rows.next() {
        Some(Ok(note)) => Ok(Some(note)),
        Some(Err(e)) => Err(format!("Row error: {}", e)),
        None => Ok(None),
    }
}

pub fn update_chat_model(conn: &Connection, chat_id: &str, model: &str) -> Result<(), String> {
    conn.execute(
        "UPDATE chats SET model = ?1 WHERE id = ?2",
        params![model, chat_id],
    )
    .map_err(|e| format!("Update chat model error: {}", e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::migrations;
    use std::path::PathBuf;

    fn test_conn() -> (Connection, PathBuf) {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
        let ws = std::env::temp_dir();
        migrations::run_all(&conn, &ws).unwrap();
        (conn, ws)
    }

    fn insert_note(conn: &Connection, id: &str, path: &str, title: &str) {
        conn.execute(
            "INSERT INTO notes (id, file_path, title, created_at, updated_at, content_hash)
             VALUES (?1, ?2, ?3, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z', 'h')",
            params![id, path, title],
        )
        .unwrap();
    }

    #[test]
    fn fts_removes_stale_terms_on_update_and_delete() {
        let (conn, _ws) = test_conn();
        insert_note(&conn, "n1", "a.md", "Alpha");

        update_fts(&conn, "n1", "Alpha", "hello world").unwrap();
        assert_eq!(search_notes(&conn, "hello").unwrap().len(), 1);

        // Re-indexing with different content must not leave old terms searchable.
        update_fts(&conn, "n1", "Alpha", "goodbye moon").unwrap();
        assert_eq!(search_notes(&conn, "hello").unwrap().len(), 0);
        assert_eq!(search_notes(&conn, "goodbye").unwrap().len(), 1);

        // Deleting the note must remove it from search results too.
        delete_note_by_path(&conn, "a.md").unwrap();
        assert_eq!(search_notes(&conn, "goodbye").unwrap().len(), 0);
    }

    #[test]
    fn search_falls_back_on_fts_syntax_errors() {
        let (conn, _ws) = test_conn();
        insert_note(&conn, "n1", "a.md", "My Title");
        update_fts(&conn, "n1", "My Title", "some indexed content").unwrap();

        // Punctuation-only queries used to fail the whole search.
        let results = search_notes(&conn, "---").unwrap();
        assert!(results.is_empty());

        let results = search_notes(&conn, "My").unwrap();
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn search_supports_filter_chips() {
        let (conn, _ws) = test_conn();
        insert_note(&conn, "n1", "a.md", "Launch plan");
        insert_note(&conn, "n2", "b.md", "Groceries");
        update_fts(&conn, "n1", "Launch plan", "launch plan content").unwrap();

        conn.execute(
            "INSERT INTO note_tags (note_id, tag) VALUES ('n1', 'ops'), ('n2', 'errands')",
            [],
        )
        .unwrap();
        conn.execute(
            "UPDATE notes SET project = 'samebatch' WHERE id = 'n1'",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO tasks (id, note_id, block_ref, text, status, due_at, position)
             VALUES ('t1', 'n1', 'L1', 'Review flow', 'todo', '2026-08-10', 0)",
            [],
        )
        .unwrap();
        conn.execute(
            "UPDATE notes SET task_open_count = 1 WHERE id = 'n1'",
            [],
        )
        .unwrap();

        assert_eq!(search_notes(&conn, "tag:ops").unwrap().len(), 1);
        assert_eq!(search_notes(&conn, "tag:errands").unwrap().len(), 1);
        assert_eq!(search_notes(&conn, "tag:missing").unwrap().len(), 0);
        assert_eq!(search_notes(&conn, "project:samebatch").unwrap().len(), 1);
        assert_eq!(search_notes(&conn, "due:2026-08-10").unwrap().len(), 1);
        assert_eq!(search_notes(&conn, "due:2026-01-01").unwrap().len(), 0);
        assert_eq!(search_notes(&conn, "is:open").unwrap().len(), 1);
        // Filters combine with plain text terms.
        assert_eq!(search_notes(&conn, "tag:ops Launch").unwrap().len(), 1);
        assert_eq!(search_notes(&conn, "tag:errands Launch").unwrap().len(), 0);
    }

    #[test]
    fn lists_tasks_completed_on_given_date() {
        let (conn, _ws) = test_conn();
        insert_note(&conn, "n1", "a.md", "Alpha");
        conn.execute(
            "INSERT INTO tasks (id, note_id, block_ref, text, status, due_at, completed_at, position)
             VALUES
               ('t1', 'n1', 'L1', 'Done today', 'done', '2026-08-10', '2026-08-10', 0),
               ('t2', 'n1', 'L2', 'Done earlier', 'done', '2026-08-01', '2026-08-01', 1),
               ('t3', 'n1', 'L3', 'Open', 'todo', NULL, NULL, 2)",
            [],
        )
        .unwrap();

        let today = list_tasks_completed_on(&conn, "2026-08-10").unwrap();
        assert_eq!(today.len(), 1);
        assert_eq!(today[0].text, "Done today");

        let earlier = list_tasks_completed_on(&conn, "2026-08-01").unwrap();
        assert_eq!(earlier.len(), 1);
        assert_eq!(earlier[0].text, "Done earlier");
    }
}

// ── Chat ──

use crate::models::chat::{Chat, ChatMessage};

pub fn create_chat(conn: &Connection, chat: &Chat) -> Result<(), String> {
    conn.execute(
        "INSERT INTO chats (id, scope_type, scope_ref, title, created_at, updated_at, model)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![chat.id, chat.scope_type, chat.scope_ref, chat.title, chat.created_at, chat.updated_at, chat.model],
    )
    .map_err(|e| format!("Create chat error: {}", e))?;
    Ok(())
}

pub fn list_chats(conn: &Connection) -> Result<Vec<Chat>, String> {
    let mut stmt = conn
        .prepare("SELECT id, scope_type, scope_ref, title, created_at, updated_at, model FROM chats ORDER BY updated_at DESC")
        .map_err(|e| format!("Prepare error: {}", e))?;
    let chats: Vec<Chat> = stmt
        .query_map([], |row| {
            Ok(Chat {
                id: row.get(0)?,
                scope_type: row.get(1)?,
                scope_ref: row.get(2)?,
                title: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
                model: row.get(6)?,
            })
        })
        .map_err(|e| format!("Query error: {}", e))?
        .filter_map(|r| r.ok())
        .collect();
    Ok(chats)
}

pub fn add_chat_message(conn: &Connection, msg: &ChatMessage) -> Result<(), String> {
    conn.execute(
        "INSERT INTO chat_messages (id, chat_id, role, content, context_json, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![msg.id, msg.chat_id, msg.role, msg.content, msg.context_json, msg.created_at],
    )
    .map_err(|e| format!("Add message error: {}", e))?;
    // Update chat's updated_at
    conn.execute(
        "UPDATE chats SET updated_at = ?1 WHERE id = ?2",
        params![msg.created_at, msg.chat_id],
    )
    .map_err(|e| format!("Update chat error: {}", e))?;
    Ok(())
}

pub fn get_chat_messages(conn: &Connection, chat_id: &str) -> Result<Vec<ChatMessage>, String> {
    let mut stmt = conn
        .prepare("SELECT id, chat_id, role, content, context_json, created_at FROM chat_messages WHERE chat_id = ?1 ORDER BY created_at ASC, rowid ASC")
        .map_err(|e| format!("Prepare error: {}", e))?;
    let msgs: Vec<ChatMessage> = stmt
        .query_map(params![chat_id], |row| {
            Ok(ChatMessage {
                id: row.get(0)?,
                chat_id: row.get(1)?,
                role: row.get(2)?,
                content: row.get(3)?,
                context_json: row.get(4)?,
                created_at: row.get(5)?,
            })
        })
        .map_err(|e| format!("Query error: {}", e))?
        .filter_map(|r| r.ok())
        .collect();
    Ok(msgs)
}

pub fn delete_chat(conn: &Connection, chat_id: &str) -> Result<(), String> {
    conn.execute("DELETE FROM chats WHERE id = ?1", params![chat_id])
        .map_err(|e| format!("Delete chat error: {}", e))?;
    Ok(())
}
