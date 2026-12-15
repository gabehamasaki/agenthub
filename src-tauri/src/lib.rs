pub mod application;
pub mod domain;
pub mod infrastructure;
mod presentation;

use std::sync::Arc;

use application::{hub::Hub, task_runner::TaskRunner};
use infrastructure::{
    acp::{self, AcpRuntime},
    attachments::PastedImages,
    cli_installer::CliInstaller,
    hub_server::{self, HubDoor},
    microphone,
    models::{CachedModels, CliModels},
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
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let data_directory = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_directory)?;
            let database = Arc::new(SqliteDatabase::open(&data_directory.join("agenthub.db"))?);
            let events = TauriEvents(app.handle().clone());
            let installer = CliInstaller::new(data_directory.join("clis"));
            acp::also_look_in(installer.program_folders());
            let plans = CliPlans::default();
            let models = CachedModels::new(CliModels::default(), Arc::clone(&database));
            let program = std::env::current_exe()?;
            let (door, listener) = HubDoor::listen(program.clone())?;
            tauri::async_runtime::spawn(presentation::events::refresh_models(
                events.clone(),
                models.clone(),
            ));
            let runner: Arc<OfficeRunner> = Arc::new(TaskRunner::new(
                Arc::clone(&database),
                AcpRuntime::installed(program).with_hub(door.clone()),
                events.clone(),
            ));
            let hub = Hub::new(
                Arc::clone(&database),
                plans.clone(),
                models.clone(),
                events,
                Box::new(Arc::clone(&runner)),
            );
            tauri::async_runtime::spawn(async move {
                if let Err(error) = hub_server::serve(listener, door, Arc::new(hub)).await {
                    eprintln!("the agents can no longer reach the app: {error}");
                }
            });
            runner.fail_interrupted_tasks()?;
            app.manage(database);
            app.manage(runner);
            app.manage(plans);
            app.manage(installer);
            app.manage(Arc::new(PastedImages::new(
                data_directory.join("attachments"),
            )));
            app.manage(models);
            app.manage(Arc::new(VoiceKit::new(data_directory.join("voice"))));
            microphone::allow_dictation(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_projects,
            commands::create_project,
            commands::clone_project,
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
            commands::read_project_git,
            commands::list_project_changes,
            commands::read_project_diff,
            commands::list_review_comments,
            commands::add_review_comment,
            commands::reword_review_comment,
            commands::resolve_review_comment,
            commands::delete_review_comment,
            commands::list_documents,
            commands::read_document,
            commands::find_project_files,
            commands::missing_voices,
            commands::install_voices,
            commands::missing_dictation,
            commands::missing_speech,
            commands::install_dictation,
            commands::install_speech,
            commands::transcribe,
            commands::save_pasted_image,
            commands::read_aloud,
            commands::list_tasks,
            commands::list_entries,
            commands::assign_task,
            commands::cancel_task,
            commands::cycle_report,
            commands::list_working_agents,
            commands::list_context_usage,
            commands::list_daily_spends,
            commands::answer_permission,
            commands::allow_everything,
            commands::list_models,
            commands::list_plan_limits,
            commands::install_cli,
            commands::start_login,
            commands::finish_login,
            commands::check_update,
            commands::install_update,
            commands::list_work_items,
            commands::create_work_item,
            commands::edit_work_item,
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
    stop_agents(&app).await;
    app.exit(0);
}

/// Ends every agent and CLI process, which would otherwise outlive the app.
async fn stop_agents(app: &AppHandle) {
    let runner = Arc::clone(&app.state::<Arc<OfficeRunner>>());
    runner.shut_down().await;
    app.state::<CliPlans>().shut_down().await;
}
