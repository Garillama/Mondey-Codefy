//! Repositorio SQLite de enlaces de sincronización (`project_sync_bindings`)
//! y corridas (`sync_runs`).
//!
//! Representación de errores: `sync_runs.error_summary` guarda los mensajes
//! separados por `\n`; `split_error_summary` los convierte a `Vec<String>`
//! (campo `errors` de los DTO de la capa de servicio/IPC).

use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

use crate::error::AppError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSyncBindingRecord {
    pub project_id: String,
    pub provider: String,
    pub server_name: String,
    pub remote_base_id: Option<String>,
    pub remote_table_id: Option<String>,
    pub remote_view_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSyncBindingDto {
    pub project_id: String,
    pub project_name: String,
    pub provider: String,
    pub server_name: String,
    pub remote_base_id: Option<String>,
    pub remote_table_id: Option<String>,
    pub remote_view_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Fila de `sync_runs`. `error_summary` contiene los errores unidos por `\n`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncRunRecord {
    pub id: String,
    pub project_id: String,
    pub provider: String,
    pub direction: String,
    pub status: String,
    pub pulled: i64,
    pub pushed: i64,
    pub created_remote: i64,
    pub updated_remote: i64,
    pub created_local: i64,
    pub updated_local: i64,
    pub skipped: i64,
    pub error_count: i64,
    pub error_summary: Option<String>,
    pub started_at: String,
    pub finished_at: Option<String>,
}

/// DTO de resumen de corrida; `errors` se deriva de `error_summary`
/// con `split_error_summary`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncRunSummaryDto {
    pub id: String,
    pub project_id: String,
    pub provider: String,
    pub direction: String,
    pub status: String,
    pub pulled: i64,
    pub pushed: i64,
    pub created_remote: i64,
    pub updated_remote: i64,
    pub created_local: i64,
    pub updated_local: i64,
    pub skipped: i64,
    pub error_count: i64,
    pub errors: Vec<String>,
    pub started_at: String,
    pub finished_at: Option<String>,
}

impl From<SyncRunRecord> for SyncRunSummaryDto {
    fn from(r: SyncRunRecord) -> Self {
        let errors = split_error_summary(r.error_summary.as_deref());
        Self {
            id: r.id,
            project_id: r.project_id,
            provider: r.provider,
            direction: r.direction,
            status: r.status,
            pulled: r.pulled,
            pushed: r.pushed,
            created_remote: r.created_remote,
            updated_remote: r.updated_remote,
            created_local: r.created_local,
            updated_local: r.updated_local,
            skipped: r.skipped,
            error_count: r.error_count,
            errors,
            started_at: r.started_at,
            finished_at: r.finished_at,
        }
    }
}

/// Separa `error_summary` por `\n`, descartando líneas vacías.
pub fn split_error_summary(summary: Option<&str>) -> Vec<String> {
    summary
        .map(|s| {
            s.split('\n')
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

const BINDING_SELECT: &str =
    "SELECT b.project_id, p.name AS project_name, b.provider, b.server_name,
        b.remote_base_id, b.remote_table_id, b.remote_view_id, b.created_at, b.updated_at
     FROM project_sync_bindings b
     JOIN projects p ON p.id = b.project_id";

fn map_binding(row: &Row<'_>) -> rusqlite::Result<ProjectSyncBindingDto> {
    Ok(ProjectSyncBindingDto {
        project_id: row.get(0)?,
        project_name: row.get(1)?,
        provider: row.get(2)?,
        server_name: row.get(3)?,
        remote_base_id: row.get(4)?,
        remote_table_id: row.get(5)?,
        remote_view_id: row.get(6)?,
        created_at: row.get(7)?,
        updated_at: row.get(8)?,
    })
}

fn map_run(row: &Row<'_>) -> rusqlite::Result<SyncRunRecord> {
    Ok(SyncRunRecord {
        id: row.get(0)?,
        project_id: row.get(1)?,
        provider: row.get(2)?,
        direction: row.get(3)?,
        status: row.get(4)?,
        pulled: row.get(5)?,
        pushed: row.get(6)?,
        created_remote: row.get(7)?,
        updated_remote: row.get(8)?,
        created_local: row.get(9)?,
        updated_local: row.get(10)?,
        skipped: row.get(11)?,
        error_count: row.get(12)?,
        error_summary: row.get(13)?,
        started_at: row.get(14)?,
        finished_at: row.get(15)?,
    })
}

pub fn save_binding(
    conn: &Connection,
    binding: &ProjectSyncBindingRecord,
) -> Result<ProjectSyncBindingDto, AppError> {
    conn.execute(
        "INSERT INTO project_sync_bindings
            (project_id, provider, server_name, remote_base_id, remote_table_id,
             remote_view_id, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT(project_id) DO UPDATE SET
            provider = excluded.provider,
            server_name = excluded.server_name,
            remote_base_id = excluded.remote_base_id,
            remote_table_id = excluded.remote_table_id,
            remote_view_id = excluded.remote_view_id,
            updated_at = excluded.updated_at",
        params![
            binding.project_id,
            binding.provider,
            binding.server_name,
            binding.remote_base_id,
            binding.remote_table_id,
            binding.remote_view_id,
            binding.created_at,
            binding.updated_at,
        ],
    )?;
    find_binding(conn, &binding.project_id)?
        .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))
}

pub fn find_binding(
    conn: &Connection,
    project_id: &str,
) -> Result<Option<ProjectSyncBindingDto>, AppError> {
    let sql = format!("{BINDING_SELECT} WHERE b.project_id = ?1");
    Ok(conn
        .query_row(&sql, params![project_id], map_binding)
        .optional()?)
}

pub fn list_bindings(conn: &Connection) -> Result<Vec<ProjectSyncBindingDto>, AppError> {
    let sql = format!("{BINDING_SELECT} ORDER BY p.name COLLATE NOCASE ASC");
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([], map_binding)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn delete_binding(conn: &Connection, project_id: &str) -> Result<bool, AppError> {
    let affected = conn.execute(
        "DELETE FROM project_sync_bindings WHERE project_id = ?1",
        params![project_id],
    )?;
    Ok(affected > 0)
}

pub fn insert_run(conn: &Connection, run: &SyncRunRecord) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO sync_runs
            (id, project_id, provider, direction, status, pulled, pushed, created_remote,
             updated_remote, created_local, updated_local, skipped, error_count,
             error_summary, started_at, finished_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
        params![
            run.id,
            run.project_id,
            run.provider,
            run.direction,
            run.status,
            run.pulled,
            run.pushed,
            run.created_remote,
            run.updated_remote,
            run.created_local,
            run.updated_local,
            run.skipped,
            run.error_count,
            run.error_summary,
            run.started_at,
            run.finished_at,
        ],
    )?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn finish_run(
    conn: &Connection,
    id: &str,
    status: &str,
    pulled: i64,
    pushed: i64,
    created_remote: i64,
    updated_remote: i64,
    created_local: i64,
    updated_local: i64,
    skipped: i64,
    error_count: i64,
    error_summary: Option<&str>,
    finished_at: &str,
) -> Result<(), AppError> {
    let affected = conn.execute(
        "UPDATE sync_runs SET status = ?2, pulled = ?3, pushed = ?4, created_remote = ?5,
            updated_remote = ?6, created_local = ?7, updated_local = ?8, skipped = ?9,
            error_count = ?10, error_summary = ?11, finished_at = ?12
         WHERE id = ?1",
        params![
            id,
            status,
            pulled,
            pushed,
            created_remote,
            updated_remote,
            created_local,
            updated_local,
            skipped,
            error_count,
            error_summary,
            finished_at,
        ],
    )?;
    if affected == 0 {
        return Err(AppError::sync_error(
            "No se encontró la corrida de sincronización.",
        ));
    }
    Ok(())
}

pub fn list_runs(
    conn: &Connection,
    project_id: Option<&str>,
) -> Result<Vec<SyncRunRecord>, AppError> {
    const COLS: &str = "SELECT id, project_id, provider, direction, status, pulled, pushed,
        created_remote, updated_remote, created_local, updated_local, skipped, error_count,
        error_summary, started_at, finished_at FROM sync_runs";
    let mut out = Vec::new();
    if let Some(pid) = project_id {
        let sql = format!("{COLS} WHERE project_id = ?1 ORDER BY started_at DESC, id DESC");
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(params![pid], map_run)?;
        for row in rows {
            out.push(row?);
        }
    } else {
        let sql = format!("{COLS} ORDER BY started_at DESC, id DESC");
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map([], map_run)?;
        for row in rows {
            out.push(row?);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::AppDatabase;
    use crate::services::project_service::{self, CreateProjectInput};
    use tempfile::tempdir;

    fn make_project(db: &AppDatabase, name: &str) -> (String, tempfile::TempDir) {
        let dir = tempdir().unwrap();
        let p = project_service::create_project(
            db,
            CreateProjectInput {
                name: name.to_string(),
                description: None,
                color: None,
                folder_path: dir.path().to_string_lossy().into_owned(),
            },
        )
        .unwrap();
        (p.id, dir)
    }

    fn binding(pid: &str, server: &str, ts: &str) -> ProjectSyncBindingRecord {
        ProjectSyncBindingRecord {
            project_id: pid.to_string(),
            provider: "teable".to_string(),
            server_name: server.to_string(),
            remote_base_id: Some("bse1".to_string()),
            remote_table_id: None,
            remote_view_id: None,
            created_at: ts.to_string(),
            updated_at: ts.to_string(),
        }
    }

    fn run(id: &str, pid: &str, started: &str) -> SyncRunRecord {
        SyncRunRecord {
            id: id.to_string(),
            project_id: pid.to_string(),
            provider: "teable".to_string(),
            direction: "both".to_string(),
            status: "success".to_string(),
            pulled: 0,
            pushed: 0,
            created_remote: 0,
            updated_remote: 0,
            created_local: 0,
            updated_local: 0,
            skipped: 0,
            error_count: 0,
            error_summary: None,
            started_at: started.to_string(),
            finished_at: None,
        }
    }

    #[test]
    fn upsert_keeps_created_at_and_list_find_delete() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (a, _da) = make_project(&db, "beta");
        let (b, _db) = make_project(&db, "Alfa");
        db.with_conn(|conn| {
            let first = save_binding(conn, &binding(&a, "srv1", "2026-01-01T00:00:00Z"))?;
            assert_eq!(first.project_name, "beta");

            let mut upd = binding(&a, "srv2", "2026-02-01T00:00:00Z");
            upd.remote_table_id = Some("tbl9".to_string());
            let second = save_binding(conn, &upd)?;
            assert_eq!(second.server_name, "srv2");
            assert_eq!(second.remote_table_id.as_deref(), Some("tbl9"));
            assert_eq!(second.created_at, "2026-01-01T00:00:00Z");
            assert_eq!(second.updated_at, "2026-02-01T00:00:00Z");

            save_binding(conn, &binding(&b, "srv1", "2026-03-01T00:00:00Z"))?;
            let list = list_bindings(conn)?;
            let names: Vec<_> = list.iter().map(|d| d.project_name.as_str()).collect();
            assert_eq!(names, vec!["Alfa", "beta"]);

            assert!(find_binding(conn, &a)?.is_some());
            assert!(find_binding(conn, "nope")?.is_none());
            assert!(delete_binding(conn, &a)?);
            assert!(!delete_binding(conn, &a)?);
            assert!(find_binding(conn, &a)?.is_none());

            let err = save_binding(conn, &binding("ghost", "s", "t"));
            assert!(err.is_err());
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn runs_insert_finish_list_and_cascade() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (a, _da) = make_project(&db, "A");
        let (b, _db) = make_project(&db, "B");
        db.with_conn(|conn| {
            save_binding(conn, &binding(&a, "srv", "2026-01-01T00:00:00Z"))?;
            insert_run(conn, &run("r1", &a, "2026-01-01T10:00:00Z"))?;
            insert_run(conn, &run("r2", &a, "2026-01-02T10:00:00Z"))?;
            insert_run(conn, &run("r3", &b, "2026-01-03T10:00:00Z"))?;

            finish_run(
                conn,
                "r1",
                "partial",
                1,
                2,
                3,
                4,
                5,
                6,
                7,
                2,
                Some("e1\ne2"),
                "2026-01-01T10:05:00Z",
            )?;
            assert!(finish_run(conn, "zz", "error", 0, 0, 0, 0, 0, 0, 0, 0, None, "t").is_err());

            let all = list_runs(conn, None)?;
            let ids: Vec<_> = all.iter().map(|r| r.id.as_str()).collect();
            assert_eq!(ids, vec!["r3", "r2", "r1"]);

            let only_a = list_runs(conn, Some(&a))?;
            let ids: Vec<_> = only_a.iter().map(|r| r.id.as_str()).collect();
            assert_eq!(ids, vec!["r2", "r1"]);

            let r1 = only_a.iter().find(|r| r.id == "r1").unwrap();
            assert_eq!(r1.status, "partial");
            assert_eq!(r1.skipped, 7);
            assert_eq!(r1.finished_at.as_deref(), Some("2026-01-01T10:05:00Z"));
            assert_eq!(
                split_error_summary(r1.error_summary.as_deref()),
                vec!["e1", "e2"]
            );
            assert!(split_error_summary(None).is_empty());
            Ok(())
        })
        .unwrap();

        project_service::delete_project(&db, &a).unwrap();
        db.with_conn(|conn| {
            assert!(find_binding(conn, &a)?.is_none());
            assert!(list_runs(conn, Some(&a))?.is_empty());
            assert_eq!(list_runs(conn, None)?.len(), 1);
            Ok(())
        })
        .unwrap();
    }
}
