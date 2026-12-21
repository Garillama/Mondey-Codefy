use serde::Deserialize;
use tauri::State;

use crate::db::AppDatabase;
use crate::error::CommandErrorDto;
use crate::services::orca_service::{
    self, CreateTaskWorktreeInput, LaunchTaskAgentInput, OrcaProjectLinkDto, TaskOrcaLinkDto,
};

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RefreshTaskLinksInput {
    pub task_id: Option<String>,
}

#[tauri::command]
pub fn orca_register_project_folder(
    db: State<'_, AppDatabase>,
    project_id: String,
) -> Result<OrcaProjectLinkDto, CommandErrorDto> {
    orca_service::register_project_folder(&db, &project_id).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn orca_create_task_worktree(
    db: State<'_, AppDatabase>,
    input: CreateTaskWorktreeInput,
) -> Result<TaskOrcaLinkDto, CommandErrorDto> {
    orca_service::create_task_worktree(&db, input).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn orca_launch_task_agent(
    db: State<'_, AppDatabase>,
    input: LaunchTaskAgentInput,
) -> Result<TaskOrcaLinkDto, CommandErrorDto> {
    orca_service::launch_task_agent(&db, input).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn orca_refresh_task_links(
    db: State<'_, AppDatabase>,
    input: Option<RefreshTaskLinksInput>,
) -> Result<Vec<TaskOrcaLinkDto>, CommandErrorDto> {
    let task_id = input.and_then(|i| i.task_id);
    orca_service::refresh_task_links(&db, task_id.as_deref()).map_err(CommandErrorDto::from)
}
