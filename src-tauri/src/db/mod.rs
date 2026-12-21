pub mod orca_repo;
pub mod projects_repo;
pub mod sync_repo;
pub mod tasks_repo;

use std::fs;
use std::path::Path;
use std::sync::Mutex;

use rusqlite::Connection;

use crate::error::AppError;

const MIGRATION_001: &str = include_str!("migrations/001_create_projects.sql");
const MIGRATION_002: &str = include_str!("migrations/002_create_tasks.sql");
const MIGRATION_003: &str = include_str!("migrations/003_create_sync_tables.sql");
const MIGRATION_004: &str = include_str!("migrations/004_create_orca_links.sql");
const MIGRATION_005: &str = include_str!("migrations/005_add_task_external_table.sql");

/// Gestor de conexión SQLite local en modo WAL con migraciones versionadas.
pub struct AppDatabase {
    conn: Mutex<Connection>,
}

impl AppDatabase {
    pub fn open(db_path: &Path) -> Result<Self, AppError> {
        if let Some(parent) = db_path.parent() {
            fs::create_dir_all(parent).map_err(|_| AppError::Storage)?;
        }
        let conn = Connection::open(db_path)?;
        Self::configure_and_migrate(conn)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, AppError> {
        let conn = Connection::open_in_memory()?;
        Self::configure_and_migrate(conn)
    }

    fn configure_and_migrate(mut conn: Connection) -> Result<Self, AppError> {
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;",
        )?;

        let version: i64 = conn.query_row("PRAGMA user_version;", [], |row| row.get(0))?;
        if version < 1 {
            let tx = conn.transaction()?;
            tx.execute_batch(MIGRATION_001)?;
            tx.execute_batch("PRAGMA user_version = 1;")?;
            tx.commit()?;
        }
        if version < 2 {
            let tx = conn.transaction()?;
            tx.execute_batch(MIGRATION_002)?;
            tx.execute_batch("PRAGMA user_version = 2;")?;
            tx.commit()?;
        }
        if version < 3 {
            let tx = conn.transaction()?;
            tx.execute_batch(MIGRATION_003)?;
            tx.execute_batch("PRAGMA user_version = 3;")?;
            tx.commit()?;
        }
        if version < 4 {
            let tx = conn.transaction()?;
            tx.execute_batch(MIGRATION_004)?;
            tx.execute_batch("PRAGMA user_version = 4;")?;
            tx.commit()?;
        }
        if version < 5 {
            let tx = conn.transaction()?;
            tx.execute_batch(MIGRATION_005)?;
            tx.execute_batch("PRAGMA user_version = 5;")?;
            tx.commit()?;
        }

        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn with_conn<T>(
        &self,
        f: impl FnOnce(&mut Connection) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        let mut guard = self.conn.lock().map_err(|_| AppError::Storage)?;
        f(&mut guard)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_in_memory_aplica_migracion_5_y_crea_tablas() {
        let db = AppDatabase::open_in_memory().expect("abre la base en memoria");
        db.with_conn(|conn| {
            let version: i64 = conn.query_row("PRAGMA user_version;", [], |r| r.get(0))?;
            assert_eq!(version, 5);
            for table in [
                "tasks",
                "project_sync_bindings",
                "sync_runs",
                "task_orca_links",
            ] {
                let count: i64 = conn.query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
                    [table],
                    |r| r.get(0),
                )?;
                assert_eq!(count, 1, "falta la tabla {table}");
            }
            Ok(())
        })
        .expect("consulta correcta");
    }
}
