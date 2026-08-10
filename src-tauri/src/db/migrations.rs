use rusqlite::Connection;
use std::path::Path;

pub fn run_all(conn: &Connection, workspace_path: &Path) -> Result<(), String> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS notes (
            id TEXT PRIMARY KEY,
            file_path TEXT NOT NULL UNIQUE,
            title TEXT NOT NULL DEFAULT '',
            project TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            archived INTEGER NOT NULL DEFAULT 0,
            pinned INTEGER NOT NULL DEFAULT 0,
            content_hash TEXT NOT NULL DEFAULT '',
            word_count INTEGER NOT NULL DEFAULT 0,
            task_open_count INTEGER NOT NULL DEFAULT 0,
            task_done_count INTEGER NOT NULL DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS note_tags (
            note_id TEXT NOT NULL,
            tag TEXT NOT NULL,
            PRIMARY KEY (note_id, tag),
            FOREIGN KEY (note_id) REFERENCES notes(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS tasks (
            id TEXT PRIMARY KEY,
            note_id TEXT NOT NULL,
            block_ref TEXT NOT NULL DEFAULT '',
            text TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'todo',
            priority TEXT,
            project TEXT,
            due_at TEXT,
            scheduled_at TEXT,
            completed_at TEXT,
            position INTEGER NOT NULL DEFAULT 0,
            is_recurring INTEGER NOT NULL DEFAULT 0,
            recurrence TEXT,
            FOREIGN KEY (note_id) REFERENCES notes(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS task_tags (
            task_id TEXT NOT NULL,
            tag TEXT NOT NULL,
            PRIMARY KEY (task_id, tag),
            FOREIGN KEY (task_id) REFERENCES tasks(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS links (
            source_note_id TEXT NOT NULL,
            target_note_id TEXT,
            raw_target TEXT NOT NULL,
            link_type TEXT NOT NULL DEFAULT 'wiki',
            PRIMARY KEY (source_note_id, raw_target),
            FOREIGN KEY (source_note_id) REFERENCES notes(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS chats (
            id TEXT PRIMARY KEY,
            scope_type TEXT,
            scope_ref TEXT,
            title TEXT NOT NULL DEFAULT 'New Chat',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            model TEXT
        );

        CREATE TABLE IF NOT EXISTS chat_messages (
            id TEXT PRIMARY KEY,
            chat_id TEXT NOT NULL,
            role TEXT NOT NULL,
            content TEXT NOT NULL,
            context_json TEXT,
            created_at TEXT NOT NULL,
            FOREIGN KEY (chat_id) REFERENCES chats(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS app_state (
            key TEXT PRIMARY KEY,
            value_json TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_tasks_note_id ON tasks(note_id);
        CREATE INDEX IF NOT EXISTS idx_tasks_status ON tasks(status);
        CREATE INDEX IF NOT EXISTS idx_tasks_due_at ON tasks(due_at);
        CREATE INDEX IF NOT EXISTS idx_tasks_priority ON tasks(priority);
        CREATE INDEX IF NOT EXISTS idx_note_tags_tag ON note_tags(tag);
        CREATE INDEX IF NOT EXISTS idx_links_target ON links(raw_target);
        CREATE INDEX IF NOT EXISTS idx_chat_messages_chat ON chat_messages(chat_id);

        -- FTS5 virtual table for full-text search on notes.
        -- NOT contentless (content=''): contentless tables cannot be
        -- deleted from, which left stale search terms behind forever.
        CREATE VIRTUAL TABLE IF NOT EXISTS notes_fts USING fts5(
            title,
            content,
            tokenize='porter unicode61'
        );
        ",
    )
    .map_err(|e| format!("Migration error: {}", e))?;

    // Older databases created a contentless notes_fts table. Detect it and
    // rebuild so deletes and content updates behave correctly.
    let existing_fts_sql: Option<String> = conn
        .query_row(
            "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'notes_fts'",
            [],
            |row| row.get(0),
        )
        .ok();

    let is_contentless = existing_fts_sql
        .as_deref()
        .map(|sql| sql.contains("content=''") || sql.contains("content=\"\""))
        .unwrap_or(false);

    if is_contentless {
        conn.execute_batch(
            "DROP TABLE notes_fts;
             CREATE VIRTUAL TABLE notes_fts USING fts5(
                title,
                content,
                tokenize='porter unicode61'
             );",
        )
        .map_err(|e| format!("FTS migration error: {}", e))?;
        rebuild_fts_from_files(conn, workspace_path)?;
    }

    // Additive schema upgrades for existing databases.
    let task_columns: Vec<String> = conn
        .prepare("PRAGMA table_info(tasks)")
        .map_err(|e| format!("Prepare error: {}", e))?
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(|e| format!("Query error: {}", e))?
        .filter_map(|r| r.ok())
        .collect();
    if !task_columns.iter().any(|c| c == "recurrence") {
        conn.execute_batch("ALTER TABLE tasks ADD COLUMN recurrence TEXT")
            .map_err(|e| format!("Migration error: {}", e))?;
    }

    Ok(())
}

/// Repopulate the FTS index from the notes' markdown files on disk.
fn rebuild_fts_from_files(conn: &Connection, workspace_path: &Path) -> Result<(), String> {
    let mut stmt = conn
        .prepare("SELECT id, file_path, title FROM notes")
        .map_err(|e| format!("Prepare error: {}", e))?;

    let rows: Vec<(String, String, String)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .map_err(|e| format!("Query error: {}", e))?
        .filter_map(|r| r.ok())
        .collect();

    for (id, file_path, title) in rows {
        let full_path = workspace_path.join(&file_path);
        if let Ok(raw) = std::fs::read_to_string(&full_path) {
            let content = crate::indexer::parser::parse_markdown(&raw).content;
            conn.execute(
                "INSERT INTO notes_fts (rowid, title, content)
                 VALUES ((SELECT rowid FROM notes WHERE id = ?1), ?2, ?3)",
                rusqlite::params![id, title, content],
            )
            .map_err(|e| format!("FTS rebuild insert error: {}", e))?;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contentless_fts_table_is_rebuilt_and_repopulated() {
        let conn = Connection::open_in_memory().unwrap();
        // Simulate the old schema: a contentless FTS table with an indexed note.
        conn.execute_batch(
            "CREATE TABLE notes (
                id TEXT PRIMARY KEY,
                file_path TEXT NOT NULL UNIQUE,
                title TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                content_hash TEXT NOT NULL DEFAULT '',
                word_count INTEGER NOT NULL DEFAULT 0,
                task_open_count INTEGER NOT NULL DEFAULT 0,
                task_done_count INTEGER NOT NULL DEFAULT 0
            );
            CREATE VIRTUAL TABLE notes_fts USING fts5(
                title, content, content='', tokenize='porter unicode61'
            );",
        )
        .unwrap();
        conn.execute(
            "INSERT INTO notes (id, file_path, title, created_at, updated_at)
             VALUES ('n1', 'a.md', 'Alpha', '2026-01-01', '2026-01-01')",
            [],
        )
        .unwrap();

        let ws = std::env::temp_dir().join("memjar-migration-test");
        std::fs::create_dir_all(&ws).unwrap();
        std::fs::write(ws.join("a.md"), "hello world").unwrap();

        run_all(&conn, &ws).unwrap();

        let sql: String = conn
            .query_row(
                "SELECT sql FROM sqlite_master WHERE name = 'notes_fts'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert!(
            !sql.contains("content=''"),
            "migrated FTS table must not be contentless"
        );

        let count: i64 = conn
            .query_row(
                "SELECT count(*) FROM notes_fts WHERE notes_fts MATCH 'hello'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(count, 1, "FTS index should be repopulated from files");

        std::fs::remove_dir_all(&ws).ok();
    }
}
