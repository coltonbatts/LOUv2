mod config;
mod db;
mod error;
mod models;
mod preview;
pub mod scan_diff;
mod scanner;
mod summary;
mod types;
mod workspace;

use std::sync::Mutex;

use models::ModelManager;
use rusqlite::Connection;
use tauri::Manager;

pub struct AppState {
    db: Mutex<Connection>,
    model_manager: ModelManager,
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let connection = db::initialize(app.handle())?;
            let config_store = config::ConfigStore::new(app.handle())?;
            app.manage(AppState {
                db: Mutex::new(connection),
                model_manager: ModelManager::new(config_store),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            workspace::add_workspace,
            workspace::list_workspaces,
            workspace::scan_workspace,
            workspace::list_local_models,
            workspace::test_local_provider,
            workspace::summarize_workspace,
            workspace::search_workspace,
            workspace::read_file_preview,
            workspace::open_path,
            workspace::reveal_in_finder
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
