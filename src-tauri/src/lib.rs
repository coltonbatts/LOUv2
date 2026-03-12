mod db;
mod error;
mod models;
pub mod scan_diff;
mod scanner;
mod summary;
mod types;
mod workspace;

use std::sync::{Arc, Mutex};

use models::{StubSummaryProvider, SummaryProvider};
use rusqlite::Connection;
use tauri::Manager;

pub struct AppState {
    db: Mutex<Connection>,
    summary_provider: Arc<dyn SummaryProvider>,
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let connection = db::initialize(app.handle())?;
            app.manage(AppState {
                db: Mutex::new(connection),
                summary_provider: Arc::new(StubSummaryProvider),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            workspace::add_workspace,
            workspace::list_workspaces,
            workspace::scan_workspace,
            workspace::summarize_workspace,
            workspace::search_workspace,
            workspace::open_path,
            workspace::reveal_in_finder
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
