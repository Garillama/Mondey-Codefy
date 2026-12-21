use rusqlite::{params, params_from_iter, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::db::orca_repo::TaskOrcaLinkDto;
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
    pub external_table_id: Option<String>,
    pub completed_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub orca_link: Option<TaskOrcaLinkDto>,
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
    pub external_table_id: Option<String>,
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
        t.external_source, t.external_id, t.completed_at, t.created_at, t.updated_at,
        l.id, l.task_id, l.project_id, l.worktree_id, l.worktree_path, l.branch,
        l.agent_name, l.agent_status, l.terminal_handle, l.last_activity_at,
        l.created_at, l.updated_at, t.external_table_id
    FROM tasks t
    INNER JOIN projects p ON p.id = t.project_id
    LEFT JOIN task_orca_links l ON l.task_id = t.id
";

fn map_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<TaskDto> {
    let project_status_raw: String = row.get(4)?;
    let health_raw: String = row.get(6)?;
    let status_raw: String = row.get(10)?;
    let priority_raw: String = row.get(11)?;

    let orca_link = match row.get::<_, Option<String>>(20)? {
        Some(id) => Some(TaskOrcaLinkDto {
            id,
            task_id: row.get(21)?,
            project_id: row.get(22)?,
            worktree_id: row.get(23)?,
            worktree_path: row.get(24)?,
            branch: row.get(25)?,
            agent_name: row.get(26)?,
            agent_status: row
                .get::<_, Option<String>>(27)?
                .unwrap_or_else(|| "unknown".to_string()),
            terminal_handle: row.get(28)?,
            last_activity_at: row.get(29)?,
            created_at: row.get(30)?,
            updated_at: row.get(31)?,
        }),
        None => None,
    };

    Ok(TaskDto {
        id: row.get(0)?,
        project_id: row.get(1)?,
        project_name: row.get(2)?,
        project_color: row.get(3)?,
        project_status: ProjectStatus::from_db(&project_status_raw)
            .unwrap_or(ProjectStatus::Active),
        project_folder_path: row.get(5)?,
        project_folder_health: FolderHealth::from_db(&health_raw).unwrap_or(FolderHealth::NotFound),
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
        external_table_id: row.get(32)?,
        completed_at: row.get(17)?,
        created_at: row.get(18)?,
        updated_at: row.get(19)?,
        orca_link,
    })
}

pub fn insert_task(conn: &Connection, task: &TaskRecord) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO tasks (
            id, project_id, title, ticket, notes, status, priority,
            scheduled_date, start_time, end_time, external_source, external_id,
            external_table_id, completed_at, created_at, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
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
            task.external_table_id,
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
        push_in_clause(
            &mut conditions,
            &mut values,
            "t.project_id",
            ids.iter().cloned(),
        );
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

    if let Some(q) = filter
        .query
        .as_deref()
        .map(str::trim)
        .filter(|q| !q.is_empty())
    {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::orca_repo::{self, TaskOrcaLinkRecord};
    use crate::db::AppDatabase;
    use crate::services::project_service::{self, CreateProjectInput};
    use crate::services::task_service::{self, CreateTaskInput};
    use tempfile::tempdir;

    #[test]
    fn tareas_incluyen_orca_link_y_cascada() {
        let db = AppDatabase::open_in_memory().unwrap();
        let dir = tempdir().unwrap();
        let p = project_service::create_project(
            &db,
            CreateProjectInput {
                name: "P".to_string(),
                description: None,
                color: None,
                folder_path: dir.path().to_string_lossy().into_owned(),
            },
        )
        .unwrap();
        let t = task_service::create_task(
            &db,
            CreateTaskInput {
                project_id: p.id.clone(),
                title: "Tarea".to_string(),
                ticket: None,
                notes: None,
                status: None,
                priority: None,
                scheduled_date: None,
                start_time: None,
                end_time: None,
            },
        )
        .unwrap();

        db.with_conn(|c| {
            assert!(find_by_id(c, &t.id)?.unwrap().orca_link.is_none());
            let all = list_tasks(c, &ListTasksFilter::default())?;
            assert_eq!(all.len(), 1);
            assert!(all[0].orca_link.is_none());

            orca_repo::upsert_link(
                c,
                &TaskOrcaLinkRecord {
                    id: "l1".into(),
                    task_id: t.id.clone(),
                    project_id: p.id.clone(),
                    worktree_id: Some("wt-1".into()),
                    worktree_path: Some("/tmp/wt-1".into()),
                    branch: Some("feat/a".into()),
                    agent_name: Some("claude".into()),
                    agent_status: "running".into(),
                    terminal_handle: Some("term-1".into()),
                    last_activity_at: Some("2026-01-01T00:00:00Z".into()),
                    created_at: "2026-01-01T00:00:00Z".into(),
                    updated_at: "2026-01-01T00:00:00Z".into(),
                },
            )?;

            let one = find_by_id(c, &t.id)?.unwrap();
            let l = one.orca_link.as_ref().unwrap();
            assert_eq!(l.id, "l1");
            assert_eq!(l.task_id, t.id);
            assert_eq!(l.agent_status, "running");
            assert_eq!(l.worktree_path.as_deref(), Some("/tmp/wt-1"));
            assert_eq!(l.branch.as_deref(), Some("feat/a"));
            assert_eq!(l.terminal_handle.as_deref(), Some("term-1"));

            let all = list_tasks(c, &ListTasksFilter::default())?;
            assert_eq!(all.len(), 1);
            assert_eq!(all[0].orca_link.as_ref().unwrap().agent_status, "running");
            let json = serde_json::to_value(&all[0]).unwrap();
            assert_eq!(json["orcaLink"]["agentStatus"], "running");

            assert!(delete_task(c, &t.id)?);
            assert!(find_by_id(c, &t.id)?.is_none());
            assert!(orca_repo::list_links(c, None)?.is_empty());
            assert!(list_tasks(c, &ListTasksFilter::default())?.is_empty());
            Ok(())
        })
        .unwrap();
    }
}
