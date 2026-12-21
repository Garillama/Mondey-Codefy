use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;
use crate::services::folder_inspector::{FolderHealth, FolderKind, ProjectStatus};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDto {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub color: String,
    pub status: ProjectStatus,
    pub folder_path: String,
    pub canonical_path: String,
    pub folder_kind: FolderKind,
    pub git_branch: Option<String>,
    pub git_has_commits: bool,
    pub folder_health: FolderHealth,
    pub last_verified_at: String,
    pub created_at: String,
    pub updated_at: String,
}

fn map_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ProjectDto> {
    let status_raw: String = row.get(4)?;
    let kind_raw: String = row.get(7)?;
    let has_commits_raw: i64 = row.get(9)?;
    let health_raw: String = row.get(10)?;

    Ok(ProjectDto {
        id: row.get(0)?,
        name: row.get(1)?,
        description: row.get(2)?,
        color: row.get(3)?,
        status: ProjectStatus::from_db(&status_raw).unwrap_or(ProjectStatus::Active),
        folder_path: row.get(5)?,
        canonical_path: row.get(6)?,
        folder_kind: FolderKind::from_db(&kind_raw).unwrap_or(FolderKind::StandardFolder),
        git_branch: row.get(8)?,
        git_has_commits: has_commits_raw != 0,
        folder_health: FolderHealth::from_db(&health_raw).unwrap_or(FolderHealth::NotFound),
        last_verified_at: row.get(11)?,
        created_at: row.get(12)?,
        updated_at: row.get(13)?,
    })
}

const SELECT_COLUMNS: &str = "
    id, name, description, color, status,
    folder_path, canonical_path, folder_kind, git_branch, git_has_commits,
    folder_health, last_verified_at, created_at, updated_at
";

pub fn find_by_id(conn: &Connection, id: &str) -> Result<Option<ProjectDto>, AppError> {
    let sql = format!("SELECT {SELECT_COLUMNS} FROM projects WHERE id = ?1");
    conn.query_row(&sql, params![id], map_row)
        .optional()
        .map_err(AppError::from)
}

pub fn find_active_conflict(
    conn: &Connection,
    canonical_path: &str,
    exclude_id: Option<&str>,
) -> Result<Option<(String, String)>, AppError> {
    let sql = match exclude_id {
        Some(_) => {
            "SELECT id, name FROM projects WHERE status = 'active' AND canonical_path = ?1 AND id != ?2 LIMIT 1"
        }
        None => {
            "SELECT id, name FROM projects WHERE status = 'active' AND canonical_path = ?1 LIMIT 1"
        }
    };

    let result = match exclude_id {
        Some(excluded) => conn
            .query_row(sql, params![canonical_path, excluded], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .optional()?,
        None => conn
            .query_row(sql, params![canonical_path], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .optional()?,
    };

    Ok(result)
}

pub fn insert_project(conn: &Connection, project: &ProjectDto) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO projects (
            id, name, description, color, status,
            folder_path, canonical_path, folder_kind, git_branch, git_has_commits,
            folder_health, last_verified_at, created_at, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        params![
            project.id,
            project.name,
            project.description,
            project.color,
            project.status.as_db(),
            project.folder_path,
            project.canonical_path,
            project.folder_kind.as_db(),
            project.git_branch,
            i64::from(project.git_has_commits),
            project.folder_health.as_db(),
            project.last_verified_at,
            project.created_at,
            project.updated_at,
        ],
    )?;
    Ok(())
}

pub fn list_projects(
    conn: &Connection,
    status_filter: &str,
    query: Option<&str>,
) -> Result<Vec<ProjectDto>, AppError> {
    let trimmed_query = query.map(str::trim).filter(|q| !q.is_empty());
    let mut conditions = Vec::new();
    let mut values: Vec<String> = Vec::new();

    match status_filter {
        "active" | "archived" => {
            conditions.push(format!("status = ?{}", values.len() + 1));
            values.push(status_filter.to_string());
        }
        "all" => {}
        other => {
            return Err(AppError::validation(format!(
                "Filtro de estado inválido: {other}"
            )));
        }
    }

    if let Some(q) = trimmed_query {
        let idx = values.len() + 1;
        conditions.push(format!(
            "(LOWER(name) LIKE LOWER(?{idx}) ESCAPE '\\' OR LOWER(folder_path) LIKE LOWER(?{idx}) ESCAPE '\\')"
        ));
        let escaped = q
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
        values.push(format!("%{escaped}%"));
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };

    let sql = format!(
        "SELECT {SELECT_COLUMNS} FROM projects {where_clause} ORDER BY updated_at DESC, created_at DESC"
    );

    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(rusqlite::params_from_iter(values.iter()), map_row)?;
    let mut projects = Vec::new();
    for item in rows {
        projects.push(item?);
    }
    Ok(projects)
}

pub fn update_project(conn: &Connection, project: &ProjectDto) -> Result<(), AppError> {
    let affected = conn.execute(
        "UPDATE projects
         SET name = ?1,
             description = ?2,
             color = ?3,
             folder_path = ?4,
             canonical_path = ?5,
             folder_kind = ?6,
             git_branch = ?7,
             git_has_commits = ?8,
             folder_health = ?9,
             last_verified_at = ?10,
             updated_at = ?11
         WHERE id = ?12",
        params![
            project.name,
            project.description,
            project.color,
            project.folder_path,
            project.canonical_path,
            project.folder_kind.as_db(),
            project.git_branch,
            i64::from(project.git_has_commits),
            project.folder_health.as_db(),
            project.last_verified_at,
            project.updated_at,
            project.id,
        ],
    )?;

    if affected == 0 {
        return Err(AppError::project_not_found("No se encontró el proyecto."));
    }
    Ok(())
}

pub fn update_status(
    conn: &Connection,
    id: &str,
    status: ProjectStatus,
    updated_at: &str,
) -> Result<(), AppError> {
    let affected = conn.execute(
        "UPDATE projects SET status = ?1, updated_at = ?2 WHERE id = ?3",
        params![status.as_db(), updated_at, id],
    )?;
    if affected == 0 {
        return Err(AppError::project_not_found("No se encontró el proyecto."));
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn update_health_check(
    conn: &Connection,
    id: &str,
    canonical_path: &str,
    folder_kind: FolderKind,
    git_branch: Option<&str>,
    git_has_commits: bool,
    folder_health: FolderHealth,
    last_verified_at: &str,
) -> Result<(), AppError> {
    conn.execute(
        "UPDATE projects
         SET canonical_path = ?1,
             folder_kind = ?2,
             git_branch = ?3,
             git_has_commits = ?4,
             folder_health = ?5,
             last_verified_at = ?6
         WHERE id = ?7",
        params![
            canonical_path,
            folder_kind.as_db(),
            git_branch,
            i64::from(git_has_commits),
            folder_health.as_db(),
            last_verified_at,
            id,
        ],
    )?;
    Ok(())
}

pub fn delete_project(conn: &Connection, id: &str) -> Result<bool, AppError> {
    let affected = conn.execute("DELETE FROM projects WHERE id = ?1", params![id])?;
    Ok(affected > 0)
}
