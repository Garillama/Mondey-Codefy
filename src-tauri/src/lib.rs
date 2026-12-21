mod commands;
mod db;
mod error;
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
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar Mondey-Codefy");
}
