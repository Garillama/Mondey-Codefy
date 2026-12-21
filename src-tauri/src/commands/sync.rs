use tauri::State;

use crate::db::AppDatabase;
use crate::error::CommandErrorDto;
use crate::mcp::config::McpServerSummaryDto;
use crate::mcp::protocol::McpServerCheckDto;
use crate::services::sync_service::{
    self, ProjectSyncBindingDto, SaveSyncBindingInput, SyncProjectInput, SyncRunSummaryDto,
};

#[tauri::command]
pub fn list_mcp_servers() -> Result<Vec<McpServerSummaryDto>, CommandErrorDto> {
    sync_service::list_mcp_servers().map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn check_mcp_server(server_name: String) -> Result<McpServerCheckDto, CommandErrorDto> {
    sync_service::check_mcp_server(&server_name).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn list_project_bindings(
    db: State<'_, AppDatabase>,
) -> Result<Vec<ProjectSyncBindingDto>, CommandErrorDto> {
    sync_service::list_project_bindings(&db).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn save_project_binding(
    db: State<'_, AppDatabase>,
    input: SaveSyncBindingInput,
) -> Result<ProjectSyncBindingDto, CommandErrorDto> {
    sync_service::save_project_binding(&db, input).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn delete_project_binding(
    db: State<'_, AppDatabase>,
    project_id: String,
) -> Result<(), CommandErrorDto> {
    sync_service::delete_project_binding(&db, &project_id).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn sync_project_tasks(
    db: State<'_, AppDatabase>,
    input: SyncProjectInput,
) -> Result<SyncRunSummaryDto, CommandErrorDto> {
    sync_service::sync_project_tasks(&db, input).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn list_sync_runs(
    db: State<'_, AppDatabase>,
    project_id: Option<String>,
) -> Result<Vec<SyncRunSummaryDto>, CommandErrorDto> {
    sync_service::list_sync_runs(&db, project_id.as_deref()).map_err(CommandErrorDto::from)
}
