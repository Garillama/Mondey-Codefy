//! Repositorio SQLite de vínculos tarea ↔ Orca (`task_orca_links`).
//!
//! Un vínculo por tarea (`task_id` UNIQUE). El upsert conserva `id` y
//! `created_at` del vínculo existente.

use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

use crate::error::AppError;

/// Estados válidos de `agent_status` (espejo del CHECK de la migración 004).
pub const AGENT_STATUSES: [&str; 6] = ["idle", "running", "waiting", "done", "failed", "unknown"];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskOrcaLinkDto {
    pub id: String,
    pub task_id: String,
    pub project_id: String,
    pub worktree_id: Option<String>,
    pub worktree_path: Option<String>,
    pub branch: Option<String>,
    pub agent_name: Option<String>,
    pub agent_status: String,
    pub terminal_handle: Option<String>,
    pub last_activity_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Fila de `task_orca_links` usada para insertar/actualizar.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskOrcaLinkRecord {
    pub id: String,
    pub task_id: String,
    pub project_id: String,
    pub worktree_id: Option<String>,
    pub worktree_path: Option<String>,
    pub branch: Option<String>,
    pub agent_name: Option<String>,
    pub agent_status: String,
    pub terminal_handle: Option<String>,
    pub last_activity_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

const LINK_SELECT: &str = "SELECT id, task_id, project_id, worktree_id, worktree_path, branch,
        agent_name, agent_status, terminal_handle, last_activity_at, created_at, updated_at
     FROM task_orca_links";

fn map_link(row: &Row<'_>) -> rusqlite::Result<TaskOrcaLinkDto> {
    Ok(TaskOrcaLinkDto {
        id: row.get(0)?,
        task_id: row.get(1)?,
        project_id: row.get(2)?,
        worktree_id: row.get(3)?,
        worktree_path: row.get(4)?,
        branch: row.get(5)?,
        agent_name: row.get(6)?,
        agent_status: row.get(7)?,
        terminal_handle: row.get(8)?,
        last_activity_at: row.get(9)?,
        created_at: row.get(10)?,
        updated_at: row.get(11)?,
    })
}

pub fn find_by_task(conn: &Connection, task_id: &str) -> Result<Option<TaskOrcaLinkDto>, AppError> {
    let sql = format!("{LINK_SELECT} WHERE task_id = ?1");
    Ok(conn.query_row(&sql, [task_id], map_link).optional()?)
}

pub fn list_links(
    conn: &Connection,
    task_id: Option<&str>,
) -> Result<Vec<TaskOrcaLinkDto>, AppError> {
    let rows = match task_id {
        Some(id) => {
            let sql = format!("{LINK_SELECT} WHERE task_id = ?1 ORDER BY updated_at DESC, id DESC");
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt
                .query_map([id], map_link)?
                .collect::<Result<Vec<_>, _>>()?;
            rows
        }
        None => {
            let sql = format!("{LINK_SELECT} ORDER BY updated_at DESC, id DESC");
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt
                .query_map([], map_link)?
                .collect::<Result<Vec<_>, _>>()?;
            rows
        }
    };
    Ok(rows)
}

pub fn upsert_link(
    conn: &Connection,
    record: &TaskOrcaLinkRecord,
) -> Result<TaskOrcaLinkDto, AppError> {
    conn.execute(
        "INSERT INTO task_orca_links (
            id, task_id, project_id, worktree_id, worktree_path, branch, agent_name,
            agent_status, terminal_handle, last_activity_at, created_at, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
         ON CONFLICT(task_id) DO UPDATE SET
            project_id = excluded.project_id,
            worktree_id = excluded.worktree_id,
            worktree_path = excluded.worktree_path,
            branch = excluded.branch,
            agent_name = excluded.agent_name,
            agent_status = excluded.agent_status,
            terminal_handle = excluded.terminal_handle,
            last_activity_at = excluded.last_activity_at,
            updated_at = excluded.updated_at",
        params![
            record.id,
            record.task_id,
            record.project_id,
            record.worktree_id,
            record.worktree_path,
            record.branch,
            record.agent_name,
            record.agent_status,
            record.terminal_handle,
            record.last_activity_at,
            record.created_at,
            record.updated_at,
        ],
    )?;
    find_by_task(conn, &record.task_id)?
        .ok_or_else(|| AppError::orca_task_link_not_found("No se encontró el vínculo de Orca."))
}

pub fn delete_by_task(conn: &Connection, task_id: &str) -> Result<bool, AppError> {
    let n = conn.execute("DELETE FROM task_orca_links WHERE task_id = ?1", [task_id])?;
    Ok(n > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::AppDatabase;
    use crate::services::project_service::{self, CreateProjectInput};
    use crate::services::task_service::{self, CreateTaskInput};
    use tempfile::{tempdir, TempDir};

    fn setup(db: &AppDatabase, name: &str) -> (String, String, TempDir) {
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
        let t = task_service::create_task(
            db,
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
        (p.id, t.id, dir)
    }

    fn record(id: &str, task_id: &str, project_id: &str) -> TaskOrcaLinkRecord {
        TaskOrcaLinkRecord {
            id: id.to_string(),
            task_id: task_id.to_string(),
            project_id: project_id.to_string(),
            worktree_id: Some("wt-1".into()),
            worktree_path: Some("/tmp/wt-1".into()),
            branch: Some("feat/a".into()),
            agent_name: Some("claude".into()),
            agent_status: "running".into(),
            terminal_handle: Some("term-1".into()),
            last_activity_at: Some("2026-01-01T00:00:00Z".into()),
            created_at: "2026-01-01T00:00:00Z".into(),
            updated_at: "2026-01-01T00:00:00Z".into(),
        }
    }

    #[test]
    fn insert_find_y_list() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (pid, tid, _d) = setup(&db, "P");
        db.with_conn(|c| {
            assert!(find_by_task(c, &tid)?.is_none());
            let dto = upsert_link(c, &record("l1", &tid, &pid))?;
            assert_eq!(dto.id, "l1");
            assert_eq!(dto.agent_status, "running");
            assert_eq!(dto.branch.as_deref(), Some("feat/a"));
            assert_eq!(find_by_task(c, &tid)?.unwrap().id, "l1");
            assert_eq!(list_links(c, None)?.len(), 1);
            assert_eq!(list_links(c, Some(&tid))?.len(), 1);
            assert!(list_links(c, Some("otra"))?.is_empty());
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn upsert_actualiza_conservando_id_y_created_at_sin_duplicar() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (pid, tid, _d) = setup(&db, "P");
        db.with_conn(|c| {
            upsert_link(c, &record("l1", &tid, &pid))?;
            let mut r2 = record("l2", &tid, &pid);
            r2.worktree_path = Some("/tmp/wt-2".into());
            r2.branch = Some("feat/b".into());
            r2.agent_status = "done".into();
            r2.created_at = "2027-01-01T00:00:00Z".into();
            r2.updated_at = "2027-01-01T00:00:00Z".into();
            let dto = upsert_link(c, &r2)?;
            assert_eq!(dto.id, "l1");
            assert_eq!(dto.created_at, "2026-01-01T00:00:00Z");
            assert_eq!(dto.updated_at, "2027-01-01T00:00:00Z");
            assert_eq!(dto.worktree_path.as_deref(), Some("/tmp/wt-2"));
            assert_eq!(dto.branch.as_deref(), Some("feat/b"));
            assert_eq!(dto.agent_status, "done");
            assert_eq!(list_links(c, None)?.len(), 1);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn list_ordena_por_updated_at_desc() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (pid, t1, _d) = setup(&db, "P");
        let t2 = task_service::create_task(
            &db,
            CreateTaskInput {
                project_id: pid.clone(),
                title: "T2".into(),
                ticket: None,
                notes: None,
                status: None,
                priority: None,
                scheduled_date: None,
                start_time: None,
                end_time: None,
            },
        )
        .unwrap()
        .id;
        db.with_conn(|c| {
            upsert_link(c, &record("l1", &t1, &pid))?;
            let mut r = record("l2", &t2, &pid);
            r.updated_at = "2027-01-01T00:00:00Z".into();
            upsert_link(c, &r)?;
            let ids: Vec<_> = list_links(c, None)?.into_iter().map(|l| l.id).collect();
            assert_eq!(ids, vec!["l2", "l1"]);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn delete_by_task_elimina() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (pid, tid, _d) = setup(&db, "P");
        db.with_conn(|c| {
            upsert_link(c, &record("l1", &tid, &pid))?;
            assert!(delete_by_task(c, &tid)?);
            assert!(!delete_by_task(c, &tid)?);
            assert!(find_by_task(c, &tid)?.is_none());
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn cascada_al_borrar_tarea_o_proyecto() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (pid, tid, _d) = setup(&db, "P1");
        db.with_conn(|c| upsert_link(c, &record("l1", &tid, &pid)).map(|_| ()))
            .unwrap();
        task_service::delete_task(&db, &tid).unwrap();
        db.with_conn(|c| {
            assert!(list_links(c, None)?.is_empty());
            Ok(())
        })
        .unwrap();

        let (pid2, tid2, _d2) = setup(&db, "P2");
        db.with_conn(|c| upsert_link(c, &record("l2", &tid2, &pid2)).map(|_| ()))
            .unwrap();
        project_service::delete_project(&db, &pid2).unwrap();
        db.with_conn(|c| {
            assert!(list_links(c, None)?.is_empty());
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn agent_status_invalido_falla_y_validos_pasan() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (pid, tid, _d) = setup(&db, "P");
        db.with_conn(|c| {
            let mut r = record("l1", &tid, &pid);
            r.agent_status = "bogus".into();
            assert!(upsert_link(c, &r).is_err());
            for s in AGENT_STATUSES {
                let mut r = record("l1", &tid, &pid);
                r.agent_status = s.into();
                assert_eq!(upsert_link(c, &r)?.agent_status, s);
            }
            Ok(())
        })
        .unwrap();
    }
}
