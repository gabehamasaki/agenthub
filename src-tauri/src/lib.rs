pub mod application;
pub mod domain;
pub mod infrastructure;
mod presentation;

use std::sync::Arc;

use application::{task_runner::TaskRunner, team_scout::TeamScout};
use infrastructure::{acp::AcpRuntime, models::CliModels, plans::CliPlans, sqlite::SqliteDatabase};
use presentation::{
    commands::{self, OfficeRunner, OfficeScout},
    events::TauriEvents,
};
use tauri::{AppHandle, Manager, RunEvent};

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let data_directory = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_directory)?;
            let database = Arc::new(SqliteDatabase::open(&data_directory.join("agenthub.db"))?);
            let runner: OfficeRunner = TaskRunner::new(
                Arc::clone(&database),
                AcpRuntime::default(),
                TauriEvents(app.handle().clone()),
            );
            runner.fail_interrupted_tasks()?;
            app.manage(database);
            app.manage(Arc::new(runner));
            let plans = CliPlans::default();
            app.manage::<OfficeScout>(TeamScout::new(AcpRuntime::default(), plans.clone()));
            app.manage(plans);
            app.manage(CliModels::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_projects,
            commands::create_project,
            commands::change_team,
            commands::list_teams,
            commands::suggest_agent_name,
            commands::find_ceo,
            commands::create_ceo,
            commands::list_agents,
            commands::create_agent,
            commands::update_agent,
            commands::propose_team,
            commands::cancel_team_proposal,
            commands::hire_team,
            commands::list_documents,
            commands::read_document,
            commands::list_tasks,
            commands::list_entries,
            commands::assign_task,
            commands::cancel_task,
            commands::list_working_agents,
            commands::list_context_usage,
            commands::answer_permission,
            commands::list_models,
            commands::list_plan_limits,
            commands::start_login,
            commands::finish_login,
        ])
        .build(tauri::generate_context!())
        .expect("failed to start AgentHub")
        .run(|app, event| {
            // `code` is set only by our own `app.exit`, after the agents have stopped.
            if let RunEvent::ExitRequested {
                api, code: None, ..
            } = event
            {
                api.prevent_exit();
                tauri::async_runtime::spawn(stop_agents_and_exit(app.clone()));
            }
        });
}

async fn stop_agents_and_exit(app: AppHandle) {
    let runner = Arc::clone(&app.state::<Arc<OfficeRunner>>());
    runner.shut_down().await;
    app.state::<OfficeScout>().shut_down().await;
    app.state::<CliPlans>().shut_down().await;
    app.exit(0);
}
