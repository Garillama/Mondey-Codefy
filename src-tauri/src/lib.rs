mod commands;
mod db;
mod error;
mod mcp;
mod services;

use tauri::Manager;

use db::AppDatabase;
use services::project_service;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let db_path = data_dir.join("mondey_codefy.db");
            let db = AppDatabase::open(&db_path)?;
            let _ = project_service::revalidate_projects(&db, None);
            app.manage(db);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::projects::inspect_folder,
            commands::projects::list_projects,
            commands::projects::create_project,
            commands::projects::update_project,
            commands::projects::relocate_project_folder,
            commands::projects::set_project_status,
            commands::projects::delete_project,
            commands::projects::revalidate_projects,
            commands::projects::open_project_folder,
            commands::tasks::list_tasks,
            commands::tasks::get_task,
            commands::tasks::create_task,
            commands::tasks::update_task,
            commands::tasks::schedule_task,
            commands::tasks::set_task_status,
            commands::tasks::delete_task,
            commands::tasks::count_project_tasks,
            commands::sync::list_mcp_servers,
            commands::sync::check_mcp_server,
            commands::sync::list_project_bindings,
            commands::sync::save_project_binding,
            commands::sync::delete_project_binding,
            commands::sync::sync_project_tasks,
            commands::sync::list_sync_runs,
            commands::orca::orca_register_project_folder,
            commands::orca::orca_create_task_worktree,
            commands::orca::orca_launch_task_agent,
            commands::orca::orca_refresh_task_links,
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar Mondey-Codefy");
}
