pub mod application;
pub mod domain;
pub mod infrastructure;
mod presentation;

use infrastructure::sqlite::SqliteDatabase;
use presentation::commands;
use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_directory = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_directory)?;
            app.manage(SqliteDatabase::open(&data_directory.join("agenthub.db"))?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_projects,
            commands::create_project,
            commands::list_agents,
            commands::create_agent,
            commands::update_agent,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run AgentHub");
}
