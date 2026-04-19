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
    let mut stmt = conn
        .prepare(
            "SELECT n.id, n.file_path, n.title, n.project, n.updated_at, n.pinned, n.task_open_count, n.task_done_count
             FROM notes n WHERE n.archived = 0 ORDER BY n.pinned DESC, n.updated_at DESC",
        )
        .map_err(|e| format!("Prepare error: {}", e))?;

    let notes: Vec<NoteListItem> = stmt
        .query_map([], |row| {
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
            "INSERT INTO tasks (id, note_id, block_ref, text, status, priority, project, due_at, scheduled_at, completed_at, position, is_recurring)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                task.id, task.note_id, task.block_ref, task.text, task.status,
                task.priority, task.project, task.due_at, task.scheduled_at,
                task.completed_at, task.position, task.is_recurring as i32,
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
            "SELECT t.id, t.note_id, n.title, t.text, t.status, t.priority, t.project, t.due_at, t.scheduled_at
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
            "SELECT t.id, t.note_id, n.title, t.text, t.status, t.priority, t.project, t.due_at, t.scheduled_at
             FROM tasks t JOIN notes n ON t.note_id = n.id
             WHERE t.status != 'done' AND t.status != 'canceled'
             ORDER BY t.due_at ASC NULLS LAST, t.position ASC",
        )
        .map_err(|e| format!("Prepare error: {}", e))?;

    let tasks = query_task_list(&mut stmt, [])?;
    Ok(tasks)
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
    .ok(); // Ignore error if not found

    conn.execute(
        "INSERT INTO notes_fts (rowid, title, content) VALUES ((SELECT rowid FROM notes WHERE id = ?1), ?2, ?3)",
        params![note_id, title, content],
    )
    .map_err(|e| format!("FTS insert error: {}", e))?;

    Ok(())
}

pub fn search_notes(conn: &Connection, query: &str) -> Result<Vec<NoteListItem>, String> {
    if query.trim().is_empty() {
        return Ok(Vec::new());
    }

    let fts_query = query
        .split_whitespace()
        .map(|w| format!("\"{}\"*", w.replace('"', "")))
        .collect::<Vec<_>>()
        .join(" ");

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

    let notes: Vec<NoteListItem> = stmt
        .query_map(params![fts_query], |row| {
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
        .map_err(|e| format!("Search error: {}", e))?
        .filter_map(|r| r.ok())
        .collect();

    Ok(notes)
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
            "SELECT t.id, t.note_id, n.title, t.text, t.status, t.priority, t.project, t.due_at, t.scheduled_at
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
            "SELECT t.id, t.note_id, n.title, t.text, t.status, t.priority, t.project, t.due_at, t.scheduled_at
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
            "SELECT t.id, t.note_id, n.title, t.text, t.status, t.priority, t.project, t.due_at, t.scheduled_at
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
        .prepare("SELECT id, chat_id, role, content, context_json, created_at FROM chat_messages WHERE chat_id = ?1 ORDER BY created_at ASC")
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
