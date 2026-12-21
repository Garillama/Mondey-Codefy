use chrono::{NaiveDate, NaiveTime, Utc};
use serde::Deserialize;
use uuid::Uuid;

use crate::db::projects_repo;
use crate::db::tasks_repo::{self, TaskDto, TaskRecord};
use crate::db::AppDatabase;
use crate::error::AppError;
use crate::services::folder_inspector::ProjectStatus;

pub use crate::db::tasks_repo::{ListTasksFilter, TaskPriority, TaskStatus};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTaskInput {
    pub project_id: String,
    pub title: String,
    pub ticket: Option<String>,
    pub notes: Option<String>,
    pub status: Option<TaskStatus>,
    pub priority: Option<TaskPriority>,
    pub scheduled_date: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTaskInput {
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
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleTaskInput {
    pub id: String,
    pub scheduled_date: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
}

type Schedule = (Option<String>, Option<String>, Option<String>);

fn now_utc_iso() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

fn trim_to_option(raw: Option<String>) -> Option<String> {
    raw.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

fn validate_title(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if len == 0 {
        return Err(AppError::validation(
            "El título de la tarea es obligatorio.",
        ));
    }
    if len > 160 {
        return Err(AppError::validation(
            "El título de la tarea no puede superar los 160 caracteres.",
        ));
    }
    Ok(trimmed.to_string())
}

fn validate_ticket(raw: Option<String>) -> Result<Option<String>, AppError> {
    let value = trim_to_option(raw);
    if let Some(v) = &value {
        if v.chars().count() > 40 {
            return Err(AppError::validation(
                "El ticket no puede superar los 40 caracteres.",
            ));
        }
    }
    Ok(value)
}

fn validate_notes(raw: Option<String>) -> Result<Option<String>, AppError> {
    let value = trim_to_option(raw);
    if let Some(v) = &value {
        if v.chars().count() > 4000 {
            return Err(AppError::validation(
                "Las notas no pueden superar los 4000 caracteres.",
            ));
        }
    }
    Ok(value)
}

fn validate_date(raw: Option<String>) -> Result<Option<String>, AppError> {
    let Some(value) = trim_to_option(raw) else {
        return Ok(None);
    };
    let date = NaiveDate::parse_from_str(&value, "%Y-%m-%d")
        .map_err(|_| AppError::validation("La fecha programada debe tener formato YYYY-MM-DD."))?;
    Ok(Some(date.format("%Y-%m-%d").to_string()))
}

fn parse_time(raw: Option<String>) -> Result<Option<NaiveTime>, AppError> {
    let Some(value) = trim_to_option(raw) else {
        return Ok(None);
    };
    NaiveTime::parse_from_str(&value, "%H:%M")
        .map(Some)
        .map_err(|_| AppError::validation("La hora debe tener formato HH:MM en 24 horas."))
}

/// Valida fecha y rango horario; sin horas la tarea es de día completo.
fn validate_schedule(
    date: Option<String>,
    start: Option<String>,
    end: Option<String>,
) -> Result<Schedule, AppError> {
    let date = validate_date(date)?;
    let start = parse_time(start)?;
    let end = parse_time(end)?;

    match (start, end) {
        (None, None) => Ok((date, None, None)),
        (Some(s), Some(e)) => {
            if date.is_none() {
                return Err(AppError::validation(
                    "Las tareas sin fecha no pueden tener horario.",
                ));
            }
            if e <= s {
                return Err(AppError::validation(
                    "La hora de fin debe ser posterior a la hora de inicio.",
                ));
            }
            Ok((
                date,
                Some(s.format("%H:%M").to_string()),
                Some(e.format("%H:%M").to_string()),
            ))
        }
        _ => Err(AppError::validation(
            "Debes indicar hora de inicio y hora de fin.",
        )),
    }
}

fn task_not_found() -> AppError {
    AppError::task_not_found("No se encontró la tarea.")
}

fn reload(conn: &rusqlite::Connection, id: &str) -> Result<TaskDto, AppError> {
    tasks_repo::find_by_id(conn, id)?.ok_or_else(task_not_found)
}

pub fn list_tasks(
    db: &AppDatabase,
    filter: Option<ListTasksFilter>,
) -> Result<Vec<TaskDto>, AppError> {
    let filter = filter.unwrap_or_default();
    db.with_conn(|conn| tasks_repo::list_tasks(conn, &filter))
}

pub fn get_task(db: &AppDatabase, id: &str) -> Result<TaskDto, AppError> {
    db.with_conn(|conn| reload(conn, id))
}

pub fn create_task(db: &AppDatabase, input: CreateTaskInput) -> Result<TaskDto, AppError> {
    let title = validate_title(&input.title)?;
    let ticket = validate_ticket(input.ticket)?;
    let notes = validate_notes(input.notes)?;
    let (scheduled_date, start_time, end_time) =
        validate_schedule(input.scheduled_date, input.start_time, input.end_time)?;
    let status = input.status.unwrap_or(TaskStatus::Todo);
    let priority = input.priority.unwrap_or(TaskPriority::Medium);
    let now = now_utc_iso();

    let record = TaskRecord {
        id: Uuid::new_v4().to_string(),
        project_id: input.project_id,
        title,
        ticket,
        notes,
        status,
        priority,
        scheduled_date,
        start_time,
        end_time,
        external_source: None,
        external_id: None,
        external_table_id: None,
        completed_at: (status == TaskStatus::Done).then(|| now.clone()),
        created_at: now.clone(),
        updated_at: now,
    };

    db.with_conn(|conn| {
        let project = projects_repo::find_by_id(conn, &record.project_id)?
            .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))?;
        if project.status != ProjectStatus::Active {
            return Err(AppError::ProjectArchived);
        }
        tasks_repo::insert_task(conn, &record)?;
        reload(conn, &record.id)
    })
}

pub fn update_task(db: &AppDatabase, input: UpdateTaskInput) -> Result<TaskDto, AppError> {
    let title = validate_title(&input.title)?;
    let ticket = validate_ticket(input.ticket)?;
    let notes = validate_notes(input.notes)?;
    let (scheduled_date, start_time, end_time) =
        validate_schedule(input.scheduled_date, input.start_time, input.end_time)?;
    let now = now_utc_iso();

    db.with_conn(|conn| {
        let existing = tasks_repo::find_by_id(conn, &input.id)?.ok_or_else(task_not_found)?;
        let project = projects_repo::find_by_id(conn, &input.project_id)?
            .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))?;
        if input.project_id != existing.project_id && project.status != ProjectStatus::Active {
            return Err(AppError::ProjectArchived);
        }

        let completed_at = if input.status == TaskStatus::Done {
            existing.completed_at.clone().or_else(|| Some(now.clone()))
        } else {
            None
        };

        let record = TaskRecord {
            id: existing.id.clone(),
            project_id: input.project_id.clone(),
            title,
            ticket,
            notes,
            status: input.status,
            priority: input.priority,
            scheduled_date,
            start_time,
            end_time,
            external_source: existing.external_source.clone(),
            external_id: existing.external_id.clone(),
            external_table_id: existing.external_table_id.clone(),
            completed_at,
            created_at: existing.created_at.clone(),
            updated_at: now,
        };
        tasks_repo::update_task(conn, &record)?;
        reload(conn, &record.id)
    })
}

pub fn schedule_task(db: &AppDatabase, input: ScheduleTaskInput) -> Result<TaskDto, AppError> {
    let date = trim_to_option(input.scheduled_date);
    let (scheduled_date, start_time, end_time) = if date.is_none() {
        (None, None, None)
    } else {
        validate_schedule(date, input.start_time, input.end_time)?
    };
    let now = now_utc_iso();

    db.with_conn(|conn| {
        tasks_repo::find_by_id(conn, &input.id)?.ok_or_else(task_not_found)?;
        tasks_repo::update_schedule(
            conn,
            &input.id,
            scheduled_date.as_deref(),
            start_time.as_deref(),
            end_time.as_deref(),
            &now,
        )?;
        reload(conn, &input.id)
    })
}

pub fn set_task_status(
    db: &AppDatabase,
    id: &str,
    status: TaskStatus,
) -> Result<TaskDto, AppError> {
    let now = now_utc_iso();
    db.with_conn(|conn| {
        let existing = tasks_repo::find_by_id(conn, id)?.ok_or_else(task_not_found)?;
        let completed_at = if status == TaskStatus::Done {
            existing.completed_at.clone().or_else(|| Some(now.clone()))
        } else {
            None
        };
        tasks_repo::update_status(conn, id, status, completed_at.as_deref(), &now)?;
        reload(conn, id)
    })
}

pub fn delete_task(db: &AppDatabase, id: &str) -> Result<(), AppError> {
    let deleted = db.with_conn(|conn| tasks_repo::delete_task(conn, id))?;
    if !deleted {
        return Err(task_not_found());
    }
    Ok(())
}

pub fn count_project_tasks(db: &AppDatabase, project_id: &str) -> Result<i64, AppError> {
    db.with_conn(|conn| tasks_repo::count_by_project(conn, project_id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::projects_repo::ProjectDto;
    use crate::services::project_service::{self, CreateProjectInput};
    use tempfile::{tempdir, TempDir};

    fn project(db: &AppDatabase, name: &str) -> (ProjectDto, TempDir) {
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
        (p, dir)
    }

    fn input(project_id: &str, title: &str) -> CreateTaskInput {
        CreateTaskInput {
            project_id: project_id.to_string(),
            title: title.to_string(),
            ticket: None,
            notes: None,
            status: None,
            priority: None,
            scheduled_date: None,
            start_time: None,
            end_time: None,
        }
    }

    fn s(v: &str) -> Option<String> {
        Some(v.to_string())
    }

    fn assert_validation(err: AppError, expected: &str) {
        match err {
            AppError::Validation(msg) => assert_eq!(msg, expected),
            other => panic!("se esperaba Validation, llegó {other:?}"),
        }
    }

    #[test]
    fn create_defaults_and_crud_cycle() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (p, _d) = project(&db, "Proyecto A");

        let created = create_task(&db, input(&p.id, "  Hacer algo  ")).unwrap();
        assert_eq!(created.title, "Hacer algo");
        assert_eq!(created.status, TaskStatus::Todo);
        assert_eq!(created.priority, TaskPriority::Medium);
        assert!(created.completed_at.is_none());
        assert!(created.external_source.is_none() && created.external_id.is_none());
        assert_eq!(created.project_name, "Proyecto A");
        assert_eq!(created.project_color, p.color);
        assert_eq!(created.project_status, ProjectStatus::Active);
        assert_eq!(created.project_folder_path, p.folder_path);

        assert_eq!(get_task(&db, &created.id).unwrap().id, created.id);

        let updated = update_task(
            &db,
            UpdateTaskInput {
                id: created.id.clone(),
                project_id: p.id.clone(),
                title: "Nuevo".to_string(),
                ticket: s(" TCK-1 "),
                notes: s("  nota "),
                status: TaskStatus::InProgress,
                priority: TaskPriority::High,
                scheduled_date: s("2026-03-05"),
                start_time: s("09:00"),
                end_time: s("10:30"),
            },
        )
        .unwrap();
        assert_eq!(updated.title, "Nuevo");
        assert_eq!(updated.ticket.as_deref(), Some("TCK-1"));
        assert_eq!(updated.notes.as_deref(), Some("nota"));
        assert_eq!(updated.status, TaskStatus::InProgress);
        assert_eq!(updated.priority, TaskPriority::High);
        assert_eq!(updated.scheduled_date.as_deref(), Some("2026-03-05"));
        assert_eq!(updated.start_time.as_deref(), Some("09:00"));
        assert_eq!(updated.end_time.as_deref(), Some("10:30"));
        assert_eq!(updated.created_at, created.created_at);

        delete_task(&db, &created.id).unwrap();
        assert!(matches!(
            get_task(&db, &created.id),
            Err(AppError::TaskNotFound(_))
        ));
        assert!(matches!(
            delete_task(&db, &created.id),
            Err(AppError::TaskNotFound(_))
        ));
        assert!(matches!(
            update_task(
                &db,
                UpdateTaskInput {
                    id: created.id.clone(),
                    project_id: p.id.clone(),
                    title: "x".to_string(),
                    ticket: None,
                    notes: None,
                    status: TaskStatus::Todo,
                    priority: TaskPriority::Low,
                    scheduled_date: None,
                    start_time: None,
                    end_time: None,
                }
            ),
            Err(AppError::TaskNotFound(_))
        ));
    }

    #[test]
    fn create_in_missing_project_fails() {
        let db = AppDatabase::open_in_memory().unwrap();
        let err = create_task(&db, input("no-existe", "T")).unwrap_err();
        assert!(matches!(err, AppError::ProjectNotFound(_)));
    }

    #[test]
    fn validation_rules() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (p, _d) = project(&db, "P");

        let e = create_task(&db, input(&p.id, "   ")).unwrap_err();
        assert_validation(e, "El título de la tarea es obligatorio.");

        let e = create_task(&db, input(&p.id, &"a".repeat(161))).unwrap_err();
        assert_validation(
            e,
            "El título de la tarea no puede superar los 160 caracteres.",
        );
        assert!(create_task(&db, input(&p.id, &"ñ".repeat(160))).is_ok());

        let mut i = input(&p.id, "T");
        i.ticket = Some("t".repeat(41));
        assert_validation(
            create_task(&db, i).unwrap_err(),
            "El ticket no puede superar los 40 caracteres.",
        );

        let mut i = input(&p.id, "T");
        i.notes = Some("n".repeat(4001));
        assert_validation(
            create_task(&db, i).unwrap_err(),
            "Las notas no pueden superar los 4000 caracteres.",
        );

        // Ticket/notas vacíos -> None
        let mut i = input(&p.id, "T");
        i.ticket = s("   ");
        i.notes = s("");
        let ok = create_task(&db, i).unwrap();
        assert!(ok.ticket.is_none() && ok.notes.is_none());

        for bad in ["2026-13-01", "2026-02-30", "05/03/2026", "abc"] {
            let mut i = input(&p.id, "T");
            i.scheduled_date = s(bad);
            assert_validation(
                create_task(&db, i).unwrap_err(),
                "La fecha programada debe tener formato YYYY-MM-DD.",
            );
        }

        for bad in ["25:00", "9", "09:60", "9am"] {
            let mut i = input(&p.id, "T");
            i.scheduled_date = s("2026-03-05");
            i.start_time = s(bad);
            i.end_time = s("23:00");
            assert_validation(
                create_task(&db, i).unwrap_err(),
                "La hora debe tener formato HH:MM en 24 horas.",
            );
        }

        // Solo una hora
        let mut i = input(&p.id, "T");
        i.scheduled_date = s("2026-03-05");
        i.start_time = s("09:00");
        assert_validation(
            create_task(&db, i).unwrap_err(),
            "Debes indicar hora de inicio y hora de fin.",
        );

        // Horas sin fecha
        let mut i = input(&p.id, "T");
        i.start_time = s("09:00");
        i.end_time = s("10:00");
        assert_validation(
            create_task(&db, i).unwrap_err(),
            "Las tareas sin fecha no pueden tener horario.",
        );

        // fin <= inicio
        for (a, b) in [("10:00", "10:00"), ("10:00", "09:00")] {
            let mut i = input(&p.id, "T");
            i.scheduled_date = s("2026-03-05");
            i.start_time = s(a);
            i.end_time = s(b);
            assert_validation(
                create_task(&db, i).unwrap_err(),
                "La hora de fin debe ser posterior a la hora de inicio.",
            );
        }

        // Día completo con fecha y sin fecha es válido
        let mut i = input(&p.id, "T");
        i.scheduled_date = s(" 2026-03-05 ");
        let full = create_task(&db, i).unwrap();
        assert_eq!(full.scheduled_date.as_deref(), Some("2026-03-05"));
        assert!(full.start_time.is_none() && full.end_time.is_none());
    }

    #[test]
    fn list_filters_and_order() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (pa, _da) = project(&db, "Alfa");
        let (pb, _db2) = project(&db, "Beta");

        let mk = |pid: &str,
                  title: &str,
                  st: TaskStatus,
                  pr: TaskPriority,
                  date: Option<&str>,
                  t: Option<(&str, &str)>| {
            let mut i = input(pid, title);
            i.status = Some(st);
            i.priority = Some(pr);
            i.scheduled_date = date.map(String::from);
            if let Some((a, b)) = t {
                i.start_time = s(a);
                i.end_time = s(b);
            }
            create_task(&db, i).unwrap()
        };

        let t_unsched = mk(
            &pa.id,
            "Sin fecha",
            TaskStatus::Todo,
            TaskPriority::Low,
            None,
            None,
        );
        let t_late = mk(
            &pa.id,
            "Tarde",
            TaskStatus::Todo,
            TaskPriority::Medium,
            Some("2026-03-06"),
            None,
        );
        let t_full_low = mk(
            &pa.id,
            "Dia completo",
            TaskStatus::InProgress,
            TaskPriority::Low,
            Some("2026-03-05"),
            None,
        );
        let t_full_crit = mk(
            &pa.id,
            "Dia critico",
            TaskStatus::Blocked,
            TaskPriority::Critical,
            Some("2026-03-05"),
            None,
        );
        let t_timed = mk(
            &pa.id,
            "Con hora",
            TaskStatus::Todo,
            TaskPriority::High,
            Some("2026-03-05"),
            Some(("09:00", "10:00")),
        );
        let t_done = mk(
            &pb.id,
            "Hecha",
            TaskStatus::Done,
            TaskPriority::High,
            Some("2026-03-07"),
            None,
        );
        let t_canc = mk(
            &pb.id,
            "Cancelada",
            TaskStatus::Cancelled,
            TaskPriority::Low,
            None,
            None,
        );

        // Orden: fecha asc (NULL al final), hora (NULL primero), prioridad
        let all = list_tasks(&db, None).unwrap();
        let ids: Vec<&str> = all.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(
            ids,
            vec![
                t_full_crit.id.as_str(),
                t_full_low.id.as_str(),
                t_timed.id.as_str(),
                t_late.id.as_str(),
                t_done.id.as_str(),
                // sin fecha: prioridad asc (low, low) -> orden por updated_at, comprobado aparte
            ]
            .into_iter()
            .chain(ids[5..].iter().copied())
            .collect::<Vec<_>>()
        );
        assert_eq!(all.len(), 7);
        let tail: Vec<&str> = ids[5..].to_vec();
        assert!(tail.contains(&t_unsched.id.as_str()) && tail.contains(&t_canc.id.as_str()));

        let f = |f: ListTasksFilter| list_tasks(&db, Some(f)).unwrap();

        let r = f(ListTasksFilter {
            project_ids: Some(vec![pb.id.clone()]),
            ..Default::default()
        });
        assert_eq!(r.len(), 2);
        assert!(r.iter().all(|t| t.project_id == pb.id));

        let r = f(ListTasksFilter {
            statuses: Some(vec![TaskStatus::Blocked, TaskStatus::Done]),
            ..Default::default()
        });
        assert_eq!(r.len(), 2);

        let r = f(ListTasksFilter {
            priorities: Some(vec![TaskPriority::Critical]),
            ..Default::default()
        });
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].id, t_full_crit.id);

        let r = f(ListTasksFilter {
            hide_completed: Some(true),
            ..Default::default()
        });
        assert_eq!(r.len(), 5);
        assert!(r
            .iter()
            .all(|t| t.status != TaskStatus::Done && t.status != TaskStatus::Cancelled));

        let r = f(ListTasksFilter {
            only_unscheduled: Some(true),
            ..Default::default()
        });
        assert_eq!(r.len(), 2);

        let r = f(ListTasksFilter {
            date_from: s("2026-03-06"),
            date_to: s("2026-03-06"),
            ..Default::default()
        });
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].id, t_late.id);

        let r = f(ListTasksFilter {
            date_from: s("2026-03-06"),
            ..Default::default()
        });
        assert_eq!(r.len(), 2);
        let r = f(ListTasksFilter {
            date_to: s("2026-03-05"),
            ..Default::default()
        });
        assert_eq!(r.len(), 3);

        let r = f(ListTasksFilter {
            query: s("  con HORA "),
            ..Default::default()
        });
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].id, t_timed.id);

        // query sobre ticket y notas
        let mut i = input(&pa.id, "Otra");
        i.ticket = s("ABC-123");
        i.notes = s("revisar banner");
        let with_meta = create_task(&db, i).unwrap();
        let r = f(ListTasksFilter {
            query: s("abc-1"),
            ..Default::default()
        });
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].id, with_meta.id);
        let r = f(ListTasksFilter {
            query: s("BANNER"),
            ..Default::default()
        });
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].id, with_meta.id);
        // comodines literales
        assert!(f(ListTasksFilter {
            query: s("%"),
            ..Default::default()
        })
        .is_empty());

        // Proyectos archivados
        project_service::set_project_status(&db, &pb.id, ProjectStatus::Archived).unwrap();
        let r = list_tasks(&db, None).unwrap();
        assert!(r.iter().all(|t| t.project_id == pa.id));
        assert_eq!(r.len(), 6);
        let r = f(ListTasksFilter {
            include_archived_projects: Some(true),
            ..Default::default()
        });
        assert_eq!(r.len(), 8);
        let r = f(ListTasksFilter {
            include_archived_projects: Some(false),
            ..Default::default()
        });
        assert_eq!(r.len(), 6);
    }

    #[test]
    fn archived_project_rules() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (pa, _da) = project(&db, "Activo");
        let (pb, _db2) = project(&db, "Archivable");

        let in_b = create_task(&db, input(&pb.id, "En B")).unwrap();
        let in_a = create_task(&db, input(&pa.id, "En A")).unwrap();
        project_service::set_project_status(&db, &pb.id, ProjectStatus::Archived).unwrap();

        assert!(matches!(
            create_task(&db, input(&pb.id, "Nueva")),
            Err(AppError::ProjectArchived)
        ));

        let upd = |id: &str, project_id: &str, title: &str| UpdateTaskInput {
            id: id.to_string(),
            project_id: project_id.to_string(),
            title: title.to_string(),
            ticket: None,
            notes: None,
            status: TaskStatus::Todo,
            priority: TaskPriority::Medium,
            scheduled_date: None,
            start_time: None,
            end_time: None,
        };

        // Mover hacia archivado falla
        assert!(matches!(
            update_task(&db, upd(&in_a.id, &pb.id, "En A")),
            Err(AppError::ProjectArchived)
        ));
        // Permanecer en el mismo proyecto archivado permite editar
        let edited = update_task(&db, upd(&in_b.id, &pb.id, "Editada")).unwrap();
        assert_eq!(edited.title, "Editada");
        assert_eq!(edited.project_status, ProjectStatus::Archived);
        // Proyecto destino inexistente
        assert!(matches!(
            update_task(&db, upd(&in_a.id, "nada", "x")),
            Err(AppError::ProjectNotFound(_))
        ));
    }

    #[test]
    fn schedule_and_status_flows() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (p, _d) = project(&db, "P");
        let t = create_task(&db, input(&p.id, "T")).unwrap();

        let sched = |date: Option<&str>, a: Option<&str>, b: Option<&str>| ScheduleTaskInput {
            id: t.id.clone(),
            scheduled_date: date.map(String::from),
            start_time: a.map(String::from),
            end_time: b.map(String::from),
        };

        let r = schedule_task(&db, sched(Some("2026-04-10"), None, None)).unwrap();
        assert_eq!(r.scheduled_date.as_deref(), Some("2026-04-10"));
        assert!(r.start_time.is_none() && r.end_time.is_none());

        let r =
            schedule_task(&db, sched(Some("2026-04-10"), Some("08:00"), Some("09:15"))).unwrap();
        assert_eq!(r.start_time.as_deref(), Some("08:00"));
        assert_eq!(r.end_time.as_deref(), Some("09:15"));

        let r =
            schedule_task(&db, sched(Some("2026-04-11"), Some("14:00"), Some("15:00"))).unwrap();
        assert_eq!(r.scheduled_date.as_deref(), Some("2026-04-11"));
        assert_eq!(r.start_time.as_deref(), Some("14:00"));

        assert!(
            schedule_task(&db, sched(Some("2026-04-11"), Some("15:00"), Some("14:00"))).is_err()
        );
        assert!(schedule_task(&db, sched(Some("2026-04-11"), Some("15:00"), None)).is_err());

        // Desprogramar ignora horas recibidas
        let r = schedule_task(&db, sched(None, Some("10:00"), Some("11:00"))).unwrap();
        assert!(r.scheduled_date.is_none() && r.start_time.is_none() && r.end_time.is_none());
        let r = schedule_task(&db, sched(Some("  "), None, None)).unwrap();
        assert!(r.scheduled_date.is_none());

        assert!(matches!(
            schedule_task(
                &db,
                ScheduleTaskInput {
                    id: "x".into(),
                    scheduled_date: None,
                    start_time: None,
                    end_time: None
                }
            ),
            Err(AppError::TaskNotFound(_))
        ));

        // Estados y completed_at
        let done = set_task_status(&db, &t.id, TaskStatus::Done).unwrap();
        assert_eq!(done.status, TaskStatus::Done);
        let first = done.completed_at.clone();
        assert!(first.is_some());
        let again = set_task_status(&db, &t.id, TaskStatus::Done).unwrap();
        assert_eq!(again.completed_at, first);
        let back = set_task_status(&db, &t.id, TaskStatus::InReview).unwrap();
        assert_eq!(back.status, TaskStatus::InReview);
        assert!(back.completed_at.is_none());
        assert!(matches!(
            set_task_status(&db, "x", TaskStatus::Done),
            Err(AppError::TaskNotFound(_))
        ));

        // update_task conserva/limpia completed_at
        let upd = |status: TaskStatus| UpdateTaskInput {
            id: t.id.clone(),
            project_id: p.id.clone(),
            title: "T".into(),
            ticket: None,
            notes: None,
            status,
            priority: TaskPriority::Medium,
            scheduled_date: None,
            start_time: None,
            end_time: None,
        };
        let d1 = update_task(&db, upd(TaskStatus::Done)).unwrap();
        assert!(d1.completed_at.is_some());
        let d2 = update_task(&db, upd(TaskStatus::Done)).unwrap();
        assert_eq!(d2.completed_at, d1.completed_at);
        let d3 = update_task(&db, upd(TaskStatus::Todo)).unwrap();
        assert!(d3.completed_at.is_none());

        // Creación como Done fija completed_at
        let mut i = input(&p.id, "Hecha");
        i.status = Some(TaskStatus::Done);
        assert!(create_task(&db, i).unwrap().completed_at.is_some());
    }

    #[test]
    fn count_and_cascade_on_project_delete() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (pa, _da) = project(&db, "A");
        let (pb, _db2) = project(&db, "B");

        assert_eq!(count_project_tasks(&db, &pa.id).unwrap(), 0);
        let a1 = create_task(&db, input(&pa.id, "a1")).unwrap();
        create_task(&db, input(&pa.id, "a2")).unwrap();
        create_task(&db, input(&pb.id, "b1")).unwrap();
        assert_eq!(count_project_tasks(&db, &pa.id).unwrap(), 2);
        assert_eq!(count_project_tasks(&db, &pb.id).unwrap(), 1);

        project_service::delete_project(&db, &pa.id).unwrap();
        assert_eq!(count_project_tasks(&db, &pa.id).unwrap(), 0);
        assert_eq!(count_project_tasks(&db, &pb.id).unwrap(), 1);
        assert!(matches!(
            get_task(&db, &a1.id),
            Err(AppError::TaskNotFound(_))
        ));
    }
}
