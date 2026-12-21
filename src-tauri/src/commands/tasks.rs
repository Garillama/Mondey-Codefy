use tauri::State;

use crate::db::tasks_repo::TaskDto;
use crate::db::AppDatabase;
use crate::error::CommandErrorDto;
use crate::services::task_service::{
    self, CreateTaskInput, ListTasksFilter, ScheduleTaskInput, TaskStatus, UpdateTaskInput,
};

#[tauri::command]
pub fn list_tasks(
    db: State<'_, AppDatabase>,
    filter: Option<ListTasksFilter>,
) -> Result<Vec<TaskDto>, CommandErrorDto> {
    task_service::list_tasks(&db, filter).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn get_task(db: State<'_, AppDatabase>, id: String) -> Result<TaskDto, CommandErrorDto> {
    task_service::get_task(&db, &id).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn create_task(
    db: State<'_, AppDatabase>,
    input: CreateTaskInput,
) -> Result<TaskDto, CommandErrorDto> {
    task_service::create_task(&db, input).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn update_task(
    db: State<'_, AppDatabase>,
    input: UpdateTaskInput,
) -> Result<TaskDto, CommandErrorDto> {
    task_service::update_task(&db, input).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn schedule_task(
    db: State<'_, AppDatabase>,
    input: ScheduleTaskInput,
) -> Result<TaskDto, CommandErrorDto> {
    task_service::schedule_task(&db, input).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn set_task_status(
    db: State<'_, AppDatabase>,
    id: String,
    status: TaskStatus,
) -> Result<TaskDto, CommandErrorDto> {
    task_service::set_task_status(&db, &id, status).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn delete_task(db: State<'_, AppDatabase>, id: String) -> Result<(), CommandErrorDto> {
    task_service::delete_task(&db, &id).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn count_project_tasks(
    db: State<'_, AppDatabase>,
    project_id: String,
) -> Result<i64, CommandErrorDto> {
    task_service::count_project_tasks(&db, &project_id).map_err(CommandErrorDto::from)
}
