use rusqlite::{params, params_from_iter, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::services::folder_inspector::{FolderHealth, ProjectStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Todo,
    InProgress,
    InReview,
    Done,
    Blocked,
    MissingMaterial,
    Cancelled,
}

impl TaskStatus {
    pub fn as_db(self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::InProgress => "in_progress",
            Self::InReview => "in_review",
            Self::Done => "done",
            Self::Blocked => "blocked",
            Self::MissingMaterial => "missing_material",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn from_db(value: &str) -> Option<Self> {
        match value {
            "todo" => Some(Self::Todo),
            "in_progress" => Some(Self::InProgress),
            "in_review" => Some(Self::InReview),
            "done" => Some(Self::Done),
            "blocked" => Some(Self::Blocked),
            "missing_material" => Some(Self::MissingMaterial),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskPriority {
    Critical,
    High,
    Medium,
    Low,
}

impl TaskPriority {
    pub fn as_db(self) -> &'static str {
        match self {
            Self::Critical => "critical",
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
        }
    }

    pub fn from_db(value: &str) -> Option<Self> {
        match value {
            "critical" => Some(Self::Critical),
            "high" => Some(Self::High),
            "medium" => Some(Self::Medium),
            "low" => Some(Self::Low),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskDto {
    pub id: String,
    pub project_id: String,
    pub project_name: String,
    pub project_color: String,
    pub project_status: ProjectStatus,
    pub project_folder_path: String,
    pub project_folder_health: FolderHealth,
    pub title: String,
    pub ticket: Option<String>,
    pub notes: Option<String>,
    pub status: TaskStatus,
    pub priority: TaskPriority,
    pub scheduled_date: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub external_source: Option<String>,
    pub external_id: Option<String>,
    pub completed_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Registro de columnas de `tasks` sin metadatos de proyecto.
#[derive(Debug, Clone)]
pub struct TaskRecord {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub ticket: Option<String>,
    pub notes: Option<String>,
    pub status: TaskStatus,
    pub priority: TaskPriority,
    pub scheduled_date: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub external_source: Option<String>,
    pub external_id: Option<String>,
    pub completed_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListTasksFilter {
    pub project_ids: Option<Vec<String>>,
    pub statuses: Option<Vec<TaskStatus>>,
    pub priorities: Option<Vec<TaskPriority>>,
    pub hide_completed: Option<bool>,
    pub include_archived_projects: Option<bool>,
    pub only_unscheduled: Option<bool>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub query: Option<String>,
}

const SELECT_JOINED: &str = "
    SELECT
        t.id, t.project_id, p.name, p.color, p.status, p.folder_path, p.folder_health,
        t.title, t.ticket, t.notes, t.status, t.priority,
        t.scheduled_date, t.start_time, t.end_time,
        t.external_source, t.external_id, t.completed_at, t.created_at, t.updated_at
    FROM tasks t
    INNER JOIN projects p ON p.id = t.project_id
";

fn map_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<TaskDto> {
    let project_status_raw: String = row.get(4)?;
    let health_raw: String = row.get(6)?;
    let status_raw: String = row.get(10)?;
    let priority_raw: String = row.get(11)?;

    Ok(TaskDto {
        id: row.get(0)?,
        project_id: row.get(1)?,
        project_name: row.get(2)?,
        project_color: row.get(3)?,
        project_status: ProjectStatus::from_db(&project_status_raw)
            .unwrap_or(ProjectStatus::Active),
        project_folder_path: row.get(5)?,
        project_folder_health: FolderHealth::from_db(&health_raw)
            .unwrap_or(FolderHealth::NotFound),
        title: row.get(7)?,
        ticket: row.get(8)?,
        notes: row.get(9)?,
        status: TaskStatus::from_db(&status_raw).unwrap_or(TaskStatus::Todo),
        priority: TaskPriority::from_db(&priority_raw).unwrap_or(TaskPriority::Medium),
        scheduled_date: row.get(12)?,
        start_time: row.get(13)?,
        end_time: row.get(14)?,
        external_source: row.get(15)?,
        external_id: row.get(16)?,
        completed_at: row.get(17)?,
        created_at: row.get(18)?,
        updated_at: row.get(19)?,
    })
}

pub fn insert_task(conn: &Connection, task: &TaskRecord) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO tasks (
            id, project_id, title, ticket, notes, status, priority,
            scheduled_date, start_time, end_time, external_source, external_id,
            completed_at, created_at, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
        params![
            task.id,
            task.project_id,
            task.title,
            task.ticket,
            task.notes,
            task.status.as_db(),
            task.priority.as_db(),
            task.scheduled_date,
            task.start_time,
            task.end_time,
            task.external_source,
            task.external_id,
            task.completed_at,
            task.created_at,
            task.updated_at,
        ],
    )?;
    Ok(())
}

pub fn find_by_id(conn: &Connection, id: &str) -> Result<Option<TaskDto>, AppError> {
    let sql = format!("{SELECT_JOINED} WHERE t.id = ?1");
    conn.query_row(&sql, params![id], map_row)
        .optional()
        .map_err(AppError::from)
}

fn push_in_clause(
    conditions: &mut Vec<String>,
    values: &mut Vec<String>,
    column: &str,
    items: impl Iterator<Item = String>,
) {
    let start = values.len();
    values.extend(items);
    let placeholders: Vec<String> = (start..values.len())
        .map(|i| format!("?{}", i + 1))
        .collect();
    conditions.push(format!("{column} IN ({})", placeholders.join(", ")));
}

pub fn list_tasks(conn: &Connection, filter: &ListTasksFilter) -> Result<Vec<TaskDto>, AppError> {
    let mut conditions: Vec<String> = Vec::new();
    let mut values: Vec<String> = Vec::new();

    if filter.include_archived_projects != Some(true) {
        conditions.push("p.status = 'active'".to_string());
    }

    if let Some(ids) = filter.project_ids.as_ref().filter(|v| !v.is_empty()) {
        push_in_clause(&mut conditions, &mut values, "t.project_id", ids.iter().cloned());
    }
    if let Some(statuses) = filter.statuses.as_ref().filter(|v| !v.is_empty()) {
        push_in_clause(
            &mut conditions,
            &mut values,
            "t.status",
            statuses.iter().map(|s| s.as_db().to_string()),
        );
    }
    if let Some(priorities) = filter.priorities.as_ref().filter(|v| !v.is_empty()) {
        push_in_clause(
            &mut conditions,
            &mut values,
            "t.priority",
            priorities.iter().map(|p| p.as_db().to_string()),
        );
    }

    if filter.hide_completed == Some(true) {
        conditions.push("t.status NOT IN ('done', 'cancelled')".to_string());
    }
    if filter.only_unscheduled == Some(true) {
        conditions.push("t.scheduled_date IS NULL".to_string());
    }
    if let Some(from) = &filter.date_from {
        values.push(from.clone());
        conditions.push(format!("t.scheduled_date >= ?{}", values.len()));
    }
    if let Some(to) = &filter.date_to {
        values.push(to.clone());
        conditions.push(format!("t.scheduled_date <= ?{}", values.len()));
    }

    if let Some(q) = filter.query.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
        let escaped = q
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
        values.push(format!("%{escaped}%"));
        let idx = values.len();
        conditions.push(format!(
            "(LOWER(t.title) LIKE LOWER(?{idx}) ESCAPE '\\'
              OR LOWER(COALESCE(t.ticket, '')) LIKE LOWER(?{idx}) ESCAPE '\\'
              OR LOWER(COALESCE(t.notes, '')) LIKE LOWER(?{idx}) ESCAPE '\\')"
        ));
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };

    let sql = format!(
        "{SELECT_JOINED} {where_clause}
         ORDER BY t.scheduled_date ASC NULLS LAST,
                  t.start_time ASC NULLS FIRST,
                  CASE t.priority WHEN 'critical' THEN 1 WHEN 'high' THEN 2 WHEN 'medium' THEN 3 ELSE 4 END ASC,
                  t.updated_at DESC"
    );

    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params_from_iter(values.iter()), map_row)?;
    let mut tasks = Vec::new();
    for item in rows {
        tasks.push(item?);
    }
    Ok(tasks)
}

pub fn update_task(conn: &Connection, task: &TaskRecord) -> Result<(), AppError> {
    let affected = conn.execute(
        "UPDATE tasks
         SET project_id = ?1,
             title = ?2,
             ticket = ?3,
             notes = ?4,
             status = ?5,
             priority = ?6,
             scheduled_date = ?7,
             start_time = ?8,
             end_time = ?9,
             completed_at = ?10,
             updated_at = ?11
         WHERE id = ?12",
        params![
            task.project_id,
            task.title,
            task.ticket,
            task.notes,
            task.status.as_db(),
            task.priority.as_db(),
            task.scheduled_date,
            task.start_time,
            task.end_time,
            task.completed_at,
            task.updated_at,
            task.id,
        ],
    )?;
    if affected == 0 {
        return Err(AppError::task_not_found(
            "No se encontró la tarea a actualizar.",
        ));
    }
    Ok(())
}

pub fn update_schedule(
    conn: &Connection,
    id: &str,
    scheduled_date: Option<&str>,
    start_time: Option<&str>,
    end_time: Option<&str>,
    updated_at: &str,
) -> Result<(), AppError> {
    let affected = conn.execute(
        "UPDATE tasks
         SET scheduled_date = ?1, start_time = ?2, end_time = ?3, updated_at = ?4
         WHERE id = ?5",
        params![scheduled_date, start_time, end_time, updated_at, id],
    )?;
    if affected == 0 {
        return Err(AppError::task_not_found("No se encontró la tarea."));
    }
    Ok(())
}

pub fn update_status(
    conn: &Connection,
    id: &str,
    status: TaskStatus,
    completed_at: Option<&str>,
    updated_at: &str,
) -> Result<(), AppError> {
    let affected = conn.execute(
        "UPDATE tasks SET status = ?1, completed_at = ?2, updated_at = ?3 WHERE id = ?4",
        params![status.as_db(), completed_at, updated_at, id],
    )?;
    if affected == 0 {
        return Err(AppError::task_not_found("No se encontró la tarea."));
    }
    Ok(())
}

pub fn delete_task(conn: &Connection, id: &str) -> Result<bool, AppError> {
    let affected = conn.execute("DELETE FROM tasks WHERE id = ?1", params![id])?;
    Ok(affected > 0)
}

pub fn count_by_project(conn: &Connection, project_id: &str) -> Result<i64, AppError> {
    let count = conn.query_row(
        "SELECT COUNT(*) FROM tasks WHERE project_id = ?1",
        params![project_id],
        |row| row.get::<_, i64>(0),
    )?;
    Ok(count)
}
