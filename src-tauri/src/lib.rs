mod commands;
mod db;
mod indexer;
mod markdown;
mod models;
mod tray;
mod workspace_config;

use db::Database;
use std::path::PathBuf;
use std::sync::Arc;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();

    // Default workspace: ~/memjar (also stores the active-workspace config)
    let default_workspace = dirs_next().join("memjar");
    std::fs::create_dir_all(&default_workspace).ok();

    let workspace = workspace_config::load_workspace_path(&default_workspace);

    let database = Arc::new(
        Database::new(&workspace).expect("Failed to initialize database"),
    );

    // Initial index
    let db_clone = Arc::clone(&database);
    let wp_clone = workspace.clone();
    std::thread::spawn(move || {
        match indexer::reindex_workspace(&db_clone, &wp_clone) {
            Ok(count) => log::info!("Initial index: {} notes indexed", count),
            Err(e) => log::error!("Initial index failed: {}", e),
        }
    });

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(Arc::clone(&database))
        .manage(workspace.clone())
        .manage(commands::workspace::DefaultWorkspace(default_workspace.clone()))
        .setup(move |app| {
            // Setup tray
            if let Err(e) = tray::setup_tray(app.handle()) {
                log::error!("Failed to setup tray area: {}", e);
            }

            // Start file watcher
            let app_handle = app.handle().clone();
            let db_for_watcher = Arc::clone(&database);
            let wp_for_watcher = workspace.clone();
            indexer::watcher::start_watcher(app_handle, db_for_watcher, wp_for_watcher)
                .map_err(|e| Box::new(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
            Ok(())
        })
        .on_window_event(|window, event| match event {
            tauri::WindowEvent::CloseRequested { api, .. } => {
                let _ = window.hide();
                api.prevent_close();
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            // Notes
            commands::notes::list_notes,
            commands::notes::list_archived_notes,
            commands::notes::get_note,
            commands::notes::get_note_by_title,
            commands::notes::read_note_content,
            commands::notes::save_note_content,
            commands::notes::create_note,
            commands::notes::create_note_from_template,
            commands::notes::list_templates,
            commands::notes::delete_note,
            commands::notes::get_backlinks,
            commands::notes::toggle_pin_note,
            commands::notes::toggle_archive_note,
            commands::notes::apply_note_tags,
            commands::notes::render_markdown,
            commands::notes::list_tags,
            commands::notes::list_projects,
            commands::notes::list_notes_by_project,
            commands::notes::list_notes_by_tag,
            // Tasks
            commands::tasks::list_tasks_today,
            commands::tasks::list_tasks_all,
            commands::tasks::toggle_task,
            commands::tasks::list_tasks_by_project,
            commands::tasks::list_tasks_by_tag,
            commands::tasks::list_tasks_in_range,
            commands::tasks::list_tasks_completed_today,
            commands::tasks::update_task_due,
            // AI note actions
            commands::ai::ai_summarize_note,
            commands::ai::ai_suggest_tags,
            commands::ai::ai_extract_tasks,
            // Search
            commands::search::search_notes,
            // Workspace
            commands::workspace::get_workspace_path,
            commands::workspace::set_workspace_path,
            commands::workspace::get_app_setting,
            commands::workspace::set_app_setting,
            // Chat / AI
            commands::chat::check_ollama_status,
            commands::chat::list_ollama_models,
            commands::chat::list_chats,
            commands::chat::get_chat_messages,
            commands::chat::delete_chat,
            commands::chat::chat_send_message,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn dirs_next() -> PathBuf {
    if let Some(home) = std::env::var_os("HOME") {
        PathBuf::from(home)
    } else {
        PathBuf::from(".")
    }
}
