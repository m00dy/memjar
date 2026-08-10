pub mod schema;
pub mod migrations;

use rusqlite::Connection;
use std::path::Path;
use std::sync::Mutex;

pub struct Database {
    pub conn: Mutex<Connection>,
}

impl Database {
    pub fn new(workspace_path: &Path) -> Result<Self, String> {
        let db_dir = workspace_path.join(".memjar");
        std::fs::create_dir_all(&db_dir).map_err(|e| format!("Failed to create .memjar dir: {}", e))?;

        let db_path = db_dir.join("index.db");
        let conn = Connection::open(&db_path)
            .map_err(|e| format!("Failed to open database: {}", e))?;

        // Enable WAL mode for better concurrent read performance
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")
            .map_err(|e| format!("Failed to set pragmas: {}", e))?;

        let db = Database {
            conn: Mutex::new(conn),
        };

        db.run_migrations(workspace_path)?;

        Ok(db)
    }

    fn run_migrations(&self, workspace_path: &Path) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
        migrations::run_all(&conn, workspace_path)
    }
}
