use notify_debouncer_mini::new_debouncer;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

use crate::db::Database;

/// Start watching the workspace directory for file changes.
/// Emits "index-updated" events to the frontend when files change.
pub fn start_watcher(
    app_handle: AppHandle,
    db: Arc<Database>,
    workspace_path: PathBuf,
) -> Result<(), String> {
    let wp = workspace_path.clone();

    std::thread::spawn(move || {
        let (tx, rx) = std::sync::mpsc::channel();

        let mut debouncer = match new_debouncer(Duration::from_millis(500), tx) {
            Ok(d) => d,
            Err(e) => {
                log::error!("Failed to create file watcher: {}", e);
                return;
            }
        };

        if let Err(e) = debouncer
            .watcher()
            .watch(&wp, notify::RecursiveMode::Recursive)
        {
            log::error!("Failed to watch directory: {}", e);
            return;
        }

        log::info!("File watcher started for: {}", wp.display());

        loop {
            match rx.recv() {
                Ok(Ok(events)) => {
                    let mut changed_files: Vec<PathBuf> = Vec::new();

                    for event in events {
                        let path = &event.path;

                        // Only process .md files
                        if path.extension().and_then(|e| e.to_str()) != Some("md") {
                            continue;
                        }

                        // Skip .memjar directory
                        let rel = path.strip_prefix(&wp).unwrap_or(path);
                        let rel_str = rel.to_string_lossy();
                        if rel_str.starts_with('.') || rel_str.contains("/.") {
                            continue;
                        }

                        if !changed_files.contains(path) {
                            changed_files.push(path.clone());
                        }
                    }

                    if changed_files.is_empty() {
                        continue;
                    }

                    let conn = match db.conn.lock() {
                        Ok(c) => c,
                        Err(e) => {
                            log::error!("DB lock error in watcher: {}", e);
                            continue;
                        }
                    };

                    for file_path in &changed_files {
                        if file_path.exists() {
                            if let Err(e) =
                                super::index_single_file(&conn, &wp, file_path)
                            {
                                log::warn!(
                                    "Watcher: failed to index {}: {}",
                                    file_path.display(),
                                    e
                                );
                            }
                        } else {
                            // File was deleted
                            let rel = file_path
                                .strip_prefix(&wp)
                                .unwrap_or(file_path)
                                .to_string_lossy()
                                .to_string();
                            crate::db::schema::delete_note_by_path(&conn, &rel).ok();
                            log::info!("Watcher: removed deleted note: {}", rel);
                        }
                    }

                    // Notify the frontend
                    let _ = app_handle.emit("index-updated", ());
                }
                Ok(Err(e)) => {
                    log::error!("Watcher error: {:?}", e);
                }
                Err(e) => {
                    log::error!("Watcher channel error: {}", e);
                    break;
                }
            }
        }
    });

    Ok(())
}
