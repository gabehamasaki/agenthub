pub mod application;
pub mod domain;
pub mod infrastructure;
mod presentation;

use std::sync::Arc;

use application::{hub::Hub, task_runner::TaskRunner};
use infrastructure::{
    acp::AcpRuntime,
    hub_server::{self, HubDoor},
    microphone,
    models::CliModels,
    plans::CliPlans,
    sqlite::SqliteDatabase,
    voice::VoiceKit,
};
use presentation::{
    commands::{self, OfficeRunner},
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
            let events = TauriEvents(app.handle().clone());
            let plans = CliPlans::default();
            // Each window has its own agents, and the path of a socket cannot be long.
            let socket = format!("agenthub-{}.sock", std::process::id());
            let folder = app
                .path()
                .runtime_dir()
                .or_else(|_| app.path().temp_dir())?;
            let door = HubDoor::new(folder.join(socket), std::env::current_exe()?);
            let hub = Hub::new(
                Arc::clone(&database),
                plans.clone(),
                CliModels::default(),
                events.clone(),
            );
            let listener = door.listen()?;
            app.manage(door.clone());
            let runner: OfficeRunner = TaskRunner::new(
                Arc::clone(&database),
                AcpRuntime::default().with_hub(door.clone()),
                events,
            );
            tauri::async_runtime::spawn(async move {
                if let Err(error) = hub_server::serve(listener, door, Arc::new(hub)).await {
                    eprintln!("the agents can no longer reach the app: {error}");
                }
            });
            runner.fail_interrupted_tasks()?;
            app.manage(database);
            app.manage(Arc::new(runner));
            app.manage(plans);
            app.manage(CliModels::default());
            app.manage(Arc::new(VoiceKit::new(data_directory.join("voice"))));
            microphone::allow_dictation(app)?;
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
            commands::describe_project,
            commands::list_candidates,
            commands::discard_proposal,
            commands::hire_team,
            commands::list_prompts,
            commands::save_prompt,
            commands::reset_prompt,
            commands::list_documents,
            commands::read_document,
            commands::find_project_files,
            commands::missing_dictation,
            commands::missing_speech,
            commands::install_dictation,
            commands::install_speech,
            commands::transcribe,
            commands::read_aloud,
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
    app.state::<CliPlans>().shut_down().await;
    app.state::<HubDoor>().close();
    app.exit(0);
}
