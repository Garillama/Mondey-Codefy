use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::db::projects_repo::ProjectDto;
use crate::db::AppDatabase;
use crate::error::{AppError, CommandErrorDto};
use crate::services::folder_inspector::ProjectStatus;
use crate::services::project_service::{
    self, CreateProjectInput, FolderInspectionDto, ListProjectsFilter, UpdateProjectInput,
};

#[tauri::command]
pub fn inspect_folder(
    db: State<'_, AppDatabase>,
    path: String,
    exclude_project_id: Option<String>,
) -> Result<FolderInspectionDto, CommandErrorDto> {
    project_service::inspect_folder(&db, &path, exclude_project_id.as_deref())
        .map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn list_projects(
    db: State<'_, AppDatabase>,
    filter: Option<ListProjectsFilter>,
) -> Result<Vec<ProjectDto>, CommandErrorDto> {
    project_service::list_projects(&db, filter).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn create_project(
    db: State<'_, AppDatabase>,
    input: CreateProjectInput,
) -> Result<ProjectDto, CommandErrorDto> {
    project_service::create_project(&db, input).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn update_project(
    db: State<'_, AppDatabase>,
    input: UpdateProjectInput,
) -> Result<ProjectDto, CommandErrorDto> {
    project_service::update_project(&db, input).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn relocate_project_folder(
    db: State<'_, AppDatabase>,
    id: String,
    new_path: String,
) -> Result<ProjectDto, CommandErrorDto> {
    project_service::relocate_project_folder(&db, &id, &new_path).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn set_project_status(
    db: State<'_, AppDatabase>,
    id: String,
    status: ProjectStatus,
) -> Result<ProjectDto, CommandErrorDto> {
    project_service::set_project_status(&db, &id, status).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn delete_project(
    db: State<'_, AppDatabase>,
    id: String,
) -> Result<(), CommandErrorDto> {
    project_service::delete_project(&db, &id).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn revalidate_projects(
    db: State<'_, AppDatabase>,
    id: Option<String>,
) -> Result<Vec<ProjectDto>, CommandErrorDto> {
    project_service::revalidate_projects(&db, id.as_deref()).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn open_project_folder(
    app: AppHandle,
    db: State<'_, AppDatabase>,
    id: String,
) -> Result<(), CommandErrorDto> {
    let canonical_path =
        project_service::prepare_folder_to_open(&db, &id).map_err(CommandErrorDto::from)?;

    app.opener()
        .open_path(&canonical_path, None::<&str>)
        .map_err(|_| {
            CommandErrorDto::from(AppError::os_open(
                "No se pudo abrir la carpeta en el explorador del sistema.",
            ))
        })
}
