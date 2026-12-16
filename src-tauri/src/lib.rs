pub mod application;
pub mod context;
pub mod domain;
pub mod infrastructure;
pub mod orchestration;
mod presentation;

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use application::{approvals::Approvals, hub::Hub, task_runner::TaskRunner};
use infrastructure::{
    acp::{self, AcpRuntime},
    attachments::PastedImages,
    cli_installer::CliInstaller,
    godot,
    hub_server::{self, HubDoor},
    microphone,
    models::{CachedModels, CliModels},
    plans::CliPlans,
    sqlite::SqliteDatabase,
    voice::VoiceKit,
};
use orchestration::workspace_manager::WorkspaceManager;
use presentation::{
    commands::{self, OfficeRunner},
    events::TauriEvents,
};
use tauri::{
    AppHandle, Emitter, Manager, RunEvent, WindowEvent,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

/// Without a tray icon there is no way back to a hidden window, so closing must really close.
static TRAY_READY: AtomicBool = AtomicBool::new(false);
const MAIN_WINDOW: &str = "main";
/// Tells the page when the tray hides or shows the window, so it can stop drawing while nobody looks.
const WINDOW_SHOWN_EVENT: &str = "window-shown";
const OPEN_ITEM: &str = "open";
const QUIT_ITEM: &str = "quit";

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
            let renewing = Arc::clone(&runner);
            tauri::async_runtime::spawn(async move {
                let every = std::time::Duration::from_secs(5 * 60);
                let mut ticker =
                    tokio::time::interval_at(tokio::time::Instant::now() + every, every);
                loop {
                    ticker.tick().await;
                    if let Err(error) = renewing.renew_idle_chats(None).await {
                        eprintln!("could not renew the chats of idle agents: {error}");
                    }
                }
            });
            let approvals = Arc::new(Approvals::default());
            let hub = Hub::new(
                Arc::clone(&database),
                plans.clone(),
                models.clone(),
                events,
                Box::new(Arc::clone(&runner)),
                Arc::clone(&approvals),
            )
            .with_godot(Arc::new(godot::GodotProcess));
            tauri::async_runtime::spawn(async move {
                if let Err(error) = hub_server::serve(listener, door, Arc::new(hub)).await {
                    eprintln!("the agents can no longer reach the app: {error}");
                }
            });
            tauri::async_runtime::spawn(presentation::events::watch_team(
                TauriEvents(app.handle().clone()),
                Arc::clone(&database),
            ));
            let sweeping = Arc::clone(&database);
            tauri::async_runtime::spawn_blocking(move || {
                if let Err(error) = WorkspaceManager::default().sweep_pending_cleanups(&*sweeping) {
                    eprintln!("could not clean the worktrees left by the last run: {error}");
                }
            });
            app.manage(database);
            app.manage(approvals);
            let recovering = Arc::clone(&runner);
            // Done before the window asks how many were recovered.
            let recovery =
                tauri::async_runtime::block_on(async move { recovering.recover_tasks() });
            if let Err(error) = recovery {
                eprintln!("could not recover the tasks of the last run: {error}");
            }
            app.manage(runner);
            app.manage(plans);
            app.manage(installer);
            app.manage(Arc::new(PastedImages::new(
                data_directory.join("attachments"),
            )));
            app.manage(models);
            app.manage(Arc::new(VoiceKit::new(data_directory.join("voice"))));
            microphone::allow_dictation(app)?;
            if let Err(error) = keep_in_tray(app) {
                eprintln!("closing the window will quit the app, the tray icon failed: {error}");
            }
            Ok(())
        })
        // Closing the window only hides it, so the agents keep working and notifying.
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event
                && window.label() == MAIN_WINDOW
                && TRAY_READY.load(Ordering::Relaxed)
            {
                api.prevent_close();
                let _ = window.hide();
                let _ = window.emit(WINDOW_SHOWN_EVENT, false);
            }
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
            commands::list_cli_extensions,
            commands::list_plugins,
            commands::set_plugin_enabled,
            commands::detect_plugins,
            commands::acknowledge_plugin_detection,
            commands::get_godot_status,
            commands::set_godot_executable,
            commands::read_project_git,
            commands::list_project_changes,
            commands::read_project_diff,
            commands::commit_project_changes,
            commands::read_protected_paths,
            commands::list_work_item_dependencies,
            commands::add_work_item_dependency,
            commands::remove_work_item_dependency,
            commands::set_work_item_autonomy,
            commands::read_work_item_workflow,
            commands::read_workflow_enabled,
            commands::save_workflow_enabled,
            commands::read_auto_merge,
            commands::read_dag_proposal,
            commands::approve_dag_proposal,
            commands::discard_dag_proposal,
            commands::list_playbooks,
            commands::run_playbook,
            commands::save_auto_merge,
            commands::reopen_run,
            commands::approve_run_merge,
            commands::advance_project_merge_queue,
            commands::save_protected_paths,
            commands::read_sandbox_rules,
            commands::save_sandbox_rules,
            commands::set_work_item_max_effort,
            commands::suggest_commit_message,
            commands::push_project,
            commands::pull_project,
            commands::list_memories,
            commands::save_memory,
            commands::delete_memory,
            commands::read_memory_budget,
            commands::save_memory_budget,
            commands::list_project_skills,
            commands::save_project_skill,
            commands::delete_project_skill,
            commands::list_meetings,
            commands::list_meeting_messages,
            commands::open_meeting,
            commands::say_in_meeting,
            commands::request_meeting_minutes,
            commands::approve_meeting_minutes,
            commands::close_meeting,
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
            commands::transcribe_draft,
            commands::save_pasted_image,
            commands::read_image,
            commands::read_aloud,
            commands::list_tasks,
            commands::meeting_of_task,
            commands::list_entries,
            commands::clear_chat,
            commands::assign_task,
            commands::cancel_task,
            commands::cancel_all_tasks,
            commands::send_task_now,
            commands::recovered_task_count,
            commands::cycle_report,
            commands::list_working_agents,
            commands::list_context_usage,
            commands::list_daily_spends,
            commands::answer_permission,
            commands::list_pending_approvals,
            commands::answer_approval,
            commands::set_permissions,
            commands::set_cycle_cost_cap,
            commands::set_resumes_after_limit,
            commands::set_ceo_updates,
            commands::set_idle_renewal_percent,
            commands::renew_idle_chats,
            commands::renew_agent_chat,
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
            commands::list_comments,
            commands::add_comment,
            commands::list_attachments,
            commands::attach_document,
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

fn show_main_window(app: &AppHandle) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    let _ = window.show();
    let _ = window.emit(WINDOW_SHOWN_EVENT, true);
    let _ = window.unminimize();
    let _ = window.set_focus();
}

/// The tray icon is the only way back to a hidden window, and the only way to quit.
fn keep_in_tray(app: &tauri::App) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, OPEN_ITEM, "Abrir o AgentHub", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, QUIT_ITEM, "Sair (para os agentes)", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &quit])?;
    let mut tray = TrayIconBuilder::new()
        .tooltip("AgentHub")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            OPEN_ITEM => show_main_window(app),
            QUIT_ITEM => {
                tauri::async_runtime::spawn(stop_agents_and_exit(app.clone()));
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    TRAY_READY.store(true, Ordering::Relaxed);
    Ok(())
}
