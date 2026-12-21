//! Servicio de sincronización MCP ↔ Teable: servidores, vínculos por proyecto,
//! ejecución de corridas (`pull` / `push` / `both`) y su historial.

use std::collections::HashMap;

use chrono::Utc;
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::db::projects_repo;
use crate::db::sync_repo::{self, ProjectSyncBindingRecord, SyncRunRecord};
use crate::db::tasks_repo::{self, ListTasksFilter, TaskDto, TaskRecord, TaskStatus};
use crate::db::AppDatabase;
use crate::error::AppError;
use crate::mcp::client::McpClient;
use crate::mcp::config::{load_mcp_config, servers_summary, McpServerSummaryDto, SecretRedactor};
use crate::mcp::protocol::{parse_initialize_result, McpServerCheckDto};
use crate::services::folder_inspector::ProjectStatus;
use crate::services::teable_mapper::{
    parse_created_record_id, parse_records_response, parse_tables_response, record_fields_to_task,
    task_to_teable_fields,
};

pub use crate::db::sync_repo::{ProjectSyncBindingDto, SyncRunSummaryDto};

const PROVIDER_TEABLE: &str = "teable";
const MAX_SERVER_NAME: usize = 80;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveSyncBindingInput {
    pub project_id: String,
    pub provider: String,
    pub server_name: String,
    pub remote_base_id: Option<String>,
    pub remote_table_id: Option<String>,
    pub remote_view_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncProjectInput {
    pub project_id: String,
    pub direction: String,
}

pub fn now_utc_iso() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

fn normalize_optional(value: Option<String>) -> Option<String> {
    value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

// ------------------------------------------------------------------ MCP

pub fn list_mcp_servers() -> Result<Vec<McpServerSummaryDto>, AppError> {
    let cfg = load_mcp_config()?;
    Ok(servers_summary(&cfg))
}

pub fn check_mcp_server(server_name: &str) -> Result<McpServerCheckDto, AppError> {
    let cfg = load_mcp_config()?;
    let name = server_name.trim();
    let server = cfg.servers.iter().find(|s| s.name == name).ok_or_else(|| {
        AppError::mcp_config(format!(
            "No se encontró el servidor MCP \"{}\".",
            server_name
        ))
    })?;

    let attempt = (|| -> Result<McpServerCheckDto, AppError> {
        let mut client = McpClient::from_server(server, cfg.redactor.clone())?;
        let init = client.initialize()?;
        let tools = client.list_tools()?;
        let (protocol_version, server_info_name) = parse_initialize_result(&init);
        Ok(McpServerCheckDto {
            server_name: server.name.clone(),
            connected: true,
            protocol_version,
            server_info_name,
            tool_count: tools.len(),
            tools,
            message: None,
        })
    })();

    Ok(match attempt {
        Ok(dto) => dto,
        Err(err) => McpServerCheckDto {
            server_name: server.name.clone(),
            connected: false,
            protocol_version: None,
            server_info_name: None,
            tool_count: 0,
            tools: vec![],
            message: Some(cfg.redactor.redact(&err.to_string())),
        },
    })
}

// ------------------------------------------------------------- vínculos

pub fn list_project_bindings(db: &AppDatabase) -> Result<Vec<ProjectSyncBindingDto>, AppError> {
    db.with_conn(|conn| sync_repo::list_bindings(conn))
}

pub fn save_project_binding(
    db: &AppDatabase,
    input: SaveSyncBindingInput,
) -> Result<ProjectSyncBindingDto, AppError> {
    if input.provider != PROVIDER_TEABLE {
        return Err(AppError::validation(
            "Proveedor de sincronización no soportado.",
        ));
    }
    let server_name = input.server_name.trim().to_string();
    if server_name.is_empty() {
        return Err(AppError::validation("El servidor MCP es obligatorio."));
    }
    if server_name.chars().count() > MAX_SERVER_NAME {
        return Err(AppError::validation(
            "El nombre del servidor MCP no puede superar 80 caracteres.",
        ));
    }
    let remote_base_id = normalize_optional(input.remote_base_id);
    let remote_table_id = normalize_optional(input.remote_table_id);
    let remote_view_id = normalize_optional(input.remote_view_id);
    let project_id = input.project_id;

    db.with_conn(|conn| {
        if projects_repo::find_by_id(conn, &project_id)?.is_none() {
            return Err(AppError::project_not_found("No se encontró el proyecto."));
        }
        let now = now_utc_iso();
        let created_at = sync_repo::find_binding(conn, &project_id)?
            .map(|b| b.created_at)
            .unwrap_or_else(|| now.clone());
        let record = ProjectSyncBindingRecord {
            project_id: project_id.clone(),
            provider: PROVIDER_TEABLE.to_string(),
            server_name,
            remote_base_id,
            remote_table_id,
            remote_view_id,
            created_at,
            updated_at: now,
        };
        sync_repo::save_binding(conn, &record)
    })
}

pub fn delete_project_binding(db: &AppDatabase, project_id: &str) -> Result<(), AppError> {
    let deleted = db.with_conn(|conn| sync_repo::delete_binding(conn, project_id))?;
    if deleted {
        Ok(())
    } else {
        Err(AppError::sync_binding_not_found(
            "No se encontró el vínculo de sincronización del proyecto.",
        ))
    }
}

pub fn list_sync_runs(
    db: &AppDatabase,
    project_id: Option<&str>,
) -> Result<Vec<SyncRunSummaryDto>, AppError> {
    let runs = db.with_conn(|conn| sync_repo::list_runs(conn, project_id))?;
    Ok(runs.into_iter().map(SyncRunSummaryDto::from).collect())
}

// ------------------------------------------------------------ sincronizar

pub fn sync_project_tasks(
    db: &AppDatabase,
    input: SyncProjectInput,
) -> Result<SyncRunSummaryDto, AppError> {
    let direction = input.direction.as_str();
    if !matches!(direction, "pull" | "push" | "both") {
        return Err(AppError::validation(
            "Dirección de sincronización inválida.",
        ));
    }

    let binding = db.with_conn(|conn| {
        let binding = sync_repo::find_binding(conn, &input.project_id)?.ok_or_else(|| {
            AppError::sync_binding_not_found(
                "No se encontró el vínculo de sincronización del proyecto.",
            )
        })?;
        let project = projects_repo::find_by_id(conn, &input.project_id)?
            .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))?;
        if project.status != ProjectStatus::Active {
            return Err(AppError::ProjectArchived);
        }
        Ok(binding)
    })?;

    let cfg = load_mcp_config()?;
    let server = cfg
        .servers
        .iter()
        .find(|s| s.name == binding.server_name)
        .ok_or_else(|| {
            AppError::mcp_config(format!(
                "No se encontró el servidor MCP \"{}\".",
                binding.server_name
            ))
        })?;
    let mut client = McpClient::from_server(server, cfg.redactor.clone())?;
    client.initialize()?;

    execute_sync(db, &binding, direction, &mut client, &cfg.redactor)
}

/// `tasks_repo::update_task` no escribe `external_*`; se vincula con un UPDATE puntual.
fn link_external(
    conn: &rusqlite::Connection,
    task_id: &str,
    remote_id: &str,
    remote_table_id: Option<&str>,
    now: &str,
) -> Result<(), AppError> {
    let affected = conn.execute(
        "UPDATE tasks
         SET external_source = ?1, external_id = ?2, external_table_id = ?3, updated_at = ?4
         WHERE id = ?5",
        rusqlite::params![PROVIDER_TEABLE, remote_id, remote_table_id, now, task_id],
    )?;
    if affected == 0 {
        return Err(AppError::task_not_found(
            "No se encontró la tarea a actualizar.",
        ));
    }
    Ok(())
}

#[derive(Default)]
struct Counters {
    pulled: i64,
    pushed: i64,
    created_remote: i64,
    updated_remote: i64,
    created_local: i64,
    updated_local: i64,
    skipped: i64,
    errors: Vec<String>,
}

fn project_task_filter(project_id: &str) -> ListTasksFilter {
    ListTasksFilter {
        project_ids: Some(vec![project_id.to_string()]),
        include_archived_projects: Some(true),
        ..Default::default()
    }
}

fn remote_args(table_id: Option<&str>, mut args: Value) -> Value {
    if let (Some(table), Some(obj)) = (
        table_id.map(str::trim).filter(|t| !t.is_empty()),
        args.as_object_mut(),
    ) {
        obj.insert("tableId".to_string(), json!(table));
    }
    args
}

pub(crate) fn execute_sync(
    db: &AppDatabase,
    binding: &ProjectSyncBindingDto,
    direction: &str,
    client: &mut McpClient,
    redactor: &SecretRedactor,
) -> Result<SyncRunSummaryDto, AppError> {
    let run_id = Uuid::new_v4().to_string();
    let started_at = now_utc_iso();
    let mut c = Counters::default();

    if matches!(direction, "push" | "both") {
        run_push(db, binding, client, redactor, &mut c)?;
    }
    if matches!(direction, "pull" | "both") {
        run_pull(db, binding, client, redactor, &mut c)?;
    }

    let status = if c.errors.is_empty() {
        "success"
    } else if c.pulled - c.skipped > 0 || c.pushed > 0 {
        "partial"
    } else {
        "error"
    };
    let record = SyncRunRecord {
        id: run_id,
        project_id: binding.project_id.clone(),
        provider: binding.provider.clone(),
        direction: direction.to_string(),
        status: status.to_string(),
        pulled: c.pulled,
        pushed: c.pushed,
        created_remote: c.created_remote,
        updated_remote: c.updated_remote,
        created_local: c.created_local,
        updated_local: c.updated_local,
        skipped: c.skipped,
        error_count: c.errors.len() as i64,
        error_summary: if c.errors.is_empty() {
            None
        } else {
            Some(c.errors.join("\n"))
        },
        started_at,
        finished_at: Some(now_utc_iso()),
    };
    db.with_conn(|conn| sync_repo::insert_run(conn, &record))?;
    let mut dto = SyncRunSummaryDto::from(record);
    dto.errors = c.errors;
    Ok(dto)
}

fn run_push(
    db: &AppDatabase,
    binding: &ProjectSyncBindingDto,
    client: &mut McpClient,
    redactor: &SecretRedactor,
    c: &mut Counters,
) -> Result<(), AppError> {
    let tasks = db.with_conn(|conn| {
        tasks_repo::list_tasks(conn, &project_task_filter(&binding.project_id))
    })?;

    for task in tasks {
        let fields = task_to_teable_fields(&task);
        let remote_id = match (task.external_source.as_deref(), task.external_id.as_deref()) {
            (Some(PROVIDER_TEABLE), Some(id)) if !id.trim().is_empty() => Some(id.to_string()),
            _ => None,
        };

        if let Some(id) = remote_id {
            let target_table = task
                .external_table_id
                .as_deref()
                .or(binding.remote_table_id.as_deref());
            let args = remote_args(
                target_table,
                json!({ "records": [{ "id": id, "fields": fields }] }),
            );
            match client.call_tool("teable_update_records", args) {
                Ok(_) => {
                    c.updated_remote += 1;
                    c.pushed += 1;
                }
                Err(e) => c.errors.push(redactor.redact(&e.to_string())),
            }
            continue;
        }

        let target_table = binding.remote_table_id.as_deref();
        let args = remote_args(target_table, json!({ "records": [{ "fields": fields }] }));
        let value = match client.call_tool("teable_create_records", args) {
            Ok(v) => v,
            Err(e) => {
                c.errors.push(redactor.redact(&e.to_string()));
                continue;
            }
        };
        let Some(new_id) = parse_created_record_id(&value) else {
            c.errors.push(redactor.redact(&format!(
                "La creación remota de \"{}\" no devolvió un identificador.",
                task.title
            )));
            continue;
        };
        c.created_remote += 1;
        c.pushed += 1;

        let now = now_utc_iso();
        if let Err(e) =
            db.with_conn(|conn| link_external(conn, &task.id, &new_id, target_table, &now))
        {
            c.errors.push(redactor.redact(&format!(
                "No se pudo guardar el vínculo remoto de \"{}\": {}",
                task.title, e
            )));
        }
    }
    Ok(())
}

fn run_pull(
    db: &AppDatabase,
    binding: &ProjectSyncBindingDto,
    client: &mut McpClient,
    redactor: &SecretRedactor,
    c: &mut Counters,
) -> Result<(), AppError> {
    let table_ids: Vec<Option<String>> = if let Some(table) = binding.remote_table_id.clone() {
        vec![Some(table)]
    } else {
        let args = match binding.remote_base_id.as_deref() {
            Some(base) => json!({ "baseId": base }),
            None => json!({}),
        };
        match client.call_tool("teable_list_tables", args) {
            Ok(value) => {
                let tables = parse_tables_response(&value);
                if tables.is_empty() {
                    c.errors
                        .push(redactor.redact("No se encontraron tablas en la base de Teable."));
                    return Ok(());
                }
                tables.into_iter().map(|t| Some(t.id)).collect()
            }
            Err(e) => {
                c.errors.push(redactor.redact(&e.to_string()));
                return Ok(());
            }
        }
    };

    let mut batches: Vec<(
        Option<String>,
        Vec<crate::services::teable_mapper::TeableRecord>,
    )> = Vec::new();
    for table_id in table_ids {
        let mut args = json!({ "take": 200, "fieldKeyType": "name", "cellFormat": "json" });
        if let Some(obj) = args.as_object_mut() {
            if let Some(table) = table_id.as_deref() {
                obj.insert("tableId".to_string(), json!(table));
            }
            if binding.remote_table_id.is_some() {
                if let Some(view) = &binding.remote_view_id {
                    obj.insert("viewId".to_string(), json!(view));
                }
            }
        }
        match client.call_tool("teable_get_records", args) {
            Ok(value) => {
                let records = parse_records_response(&value);
                batches.push((table_id, records));
            }
            Err(e) => c.errors.push(redactor.redact(&e.to_string())),
        }
    }

    db.with_conn(|conn| {
        let existing = tasks_repo::list_tasks(conn, &project_task_filter(&binding.project_id))?;
        let mut by_external: HashMap<String, TaskDto> = existing
            .into_iter()
            .filter(|t| t.external_source.as_deref() == Some(PROVIDER_TEABLE))
            .filter_map(|t| t.external_id.clone().map(|id| (id, t)))
            .collect();

        for (table_id, records) in batches {
            for record in records {
                c.pulled += 1;
                let mapped = match record_fields_to_task(&record.fields) {
                    Ok(m) => m,
                    Err(msg) => {
                        c.skipped += 1;
                        c.errors.push(
                            redactor.redact(&format!("Registro remoto {}: {}", record.id, msg)),
                        );
                        continue;
                    }
                };
                let now = now_utc_iso();
                let done = mapped.status == TaskStatus::Done;

                if let Some(prev) = by_external.get(&record.id) {
                    let keep_times = mapped.scheduled_date.is_some()
                        && prev.scheduled_date == mapped.scheduled_date;
                    let updated = TaskRecord {
                        id: prev.id.clone(),
                        project_id: prev.project_id.clone(),
                        title: mapped.title,
                        ticket: mapped.ticket,
                        notes: mapped.notes,
                        status: mapped.status,
                        priority: mapped.priority,
                        scheduled_date: mapped.scheduled_date,
                        start_time: if keep_times {
                            prev.start_time.clone()
                        } else {
                            None
                        },
                        end_time: if keep_times {
                            prev.end_time.clone()
                        } else {
                            None
                        },
                        external_source: Some(PROVIDER_TEABLE.to_string()),
                        external_id: Some(record.id.clone()),
                        external_table_id: table_id.clone(),
                        completed_at: if done {
                            prev.completed_at.clone().or_else(|| Some(now.clone()))
                        } else {
                            None
                        },
                        created_at: prev.created_at.clone(),
                        updated_at: now.clone(),
                    };
                    match tasks_repo::update_task(conn, &updated) {
                        Ok(()) => {
                            if let Err(e) = link_external(
                                conn,
                                &updated.id,
                                &record.id,
                                table_id.as_deref(),
                                &now,
                            ) {
                                c.errors.push(
                                    redactor
                                        .redact(&format!("Registro remoto {}: {}", record.id, e)),
                                );
                            } else {
                                c.updated_local += 1;
                            }
                            if let Ok(Some(fresh)) = tasks_repo::find_by_id(conn, &updated.id) {
                                by_external.insert(record.id.clone(), fresh);
                            }
                        }
                        Err(e) => c.errors.push(
                            redactor.redact(&format!("Registro remoto {}: {}", record.id, e)),
                        ),
                    }
                } else {
                    let new_task = TaskRecord {
                        id: Uuid::new_v4().to_string(),
                        project_id: binding.project_id.clone(),
                        title: mapped.title,
                        ticket: mapped.ticket,
                        notes: mapped.notes,
                        status: mapped.status,
                        priority: mapped.priority,
                        scheduled_date: mapped.scheduled_date,
                        start_time: None,
                        end_time: None,
                        external_source: Some(PROVIDER_TEABLE.to_string()),
                        external_id: Some(record.id.clone()),
                        external_table_id: table_id.clone(),
                        completed_at: if done { Some(now.clone()) } else { None },
                        created_at: now.clone(),
                        updated_at: now,
                    };
                    match tasks_repo::insert_task(conn, &new_task) {
                        Ok(()) => {
                            c.created_local += 1;
                            if let Ok(Some(fresh)) = tasks_repo::find_by_id(conn, &new_task.id) {
                                by_external.insert(record.id.clone(), fresh);
                            }
                        }
                        Err(e) => c.errors.push(
                            redactor.redact(&format!("Registro remoto {}: {}", record.id, e)),
                        ),
                    }
                }
            }
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp::config::{McpServerConfig, McpTransportConfig};
    use crate::mcp::transport::McpTransport;
    use crate::services::project_service::{self, CreateProjectInput};
    use std::cell::RefCell;
    use std::collections::{BTreeMap, VecDeque};
    use std::rc::Rc;
    use tempfile::tempdir;

    type Calls = Rc<RefCell<Vec<(String, Value)>>>;

    /// Cola de respuestas para `tools/call`; registra (herramienta, argumentos).
    struct ScriptedTransport {
        responses: HashMap<String, VecDeque<Result<Value, AppError>>>,
        calls: Calls,
    }

    impl McpTransport for ScriptedTransport {
        fn request(&mut self, method: &str, params: Value) -> Result<Value, AppError> {
            let tool = params
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or(method)
                .to_string();
            let args = params.get("arguments").cloned().unwrap_or(Value::Null);
            self.calls.borrow_mut().push((tool.clone(), args));
            let next = self.responses.get_mut(&tool).and_then(VecDeque::pop_front);
            next.unwrap_or_else(|| Err(AppError::mcp_protocol("sin respuesta en cola")))
        }
    }

    const SECRET: &str = "secret-test-token-123";

    fn redactor() -> SecretRedactor {
        let mut env = BTreeMap::new();
        env.insert("API_TOKEN".to_string(), SECRET.to_string());
        SecretRedactor::from_servers(&[McpServerConfig {
            name: "s".into(),
            transport: McpTransportConfig::Stdio {
                command: "x".into(),
                args: vec![],
                env,
            },
            env_keys: vec![],
            configured: true,
        }])
    }

    fn tool_ok(value: Value) -> Result<Value, AppError> {
        Ok(json!({ "content": [{ "type": "text", "text": value.to_string() }] }))
    }

    fn client(script: Vec<(&str, Result<Value, AppError>)>) -> (McpClient, Calls) {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        let mut responses: HashMap<String, VecDeque<Result<Value, AppError>>> = HashMap::new();
        for (tool, resp) in script {
            responses
                .entry(tool.to_string())
                .or_default()
                .push_back(resp);
        }
        let transport = ScriptedTransport {
            responses,
            calls: calls.clone(),
        };
        (McpClient::new(Box::new(transport), redactor()), calls)
    }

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

    fn bind(db: &AppDatabase, pid: &str) -> ProjectSyncBindingDto {
        save_project_binding(
            db,
            SaveSyncBindingInput {
                project_id: pid.to_string(),
                provider: "teable".into(),
                server_name: "teable-srv".into(),
                remote_base_id: Some(" bse1 ".into()),
                remote_table_id: Some("tbl1".into()),
                remote_view_id: Some("  ".into()),
            },
        )
        .unwrap()
    }

    fn insert_local(
        db: &AppDatabase,
        pid: &str,
        title: &str,
        external_id: Option<&str>,
        date: Option<&str>,
        times: Option<(&str, &str)>,
    ) -> String {
        let id = Uuid::new_v4().to_string();
        let record = TaskRecord {
            id: id.clone(),
            project_id: pid.to_string(),
            title: title.to_string(),
            ticket: None,
            notes: None,
            status: TaskStatus::Todo,
            priority: crate::db::tasks_repo::TaskPriority::Medium,
            scheduled_date: date.map(str::to_string),
            start_time: times.map(|t| t.0.to_string()),
            end_time: times.map(|t| t.1.to_string()),
            external_source: external_id.map(|_| "teable".to_string()),
            external_id: external_id.map(str::to_string),
            external_table_id: None,
            completed_at: None,
            created_at: "2026-01-01T00:00:00Z".into(),
            updated_at: "2026-01-01T00:00:00Z".into(),
        };
        db.with_conn(|conn| tasks_repo::insert_task(conn, &record))
            .unwrap();
        id
    }

    fn get(db: &AppDatabase, id: &str) -> TaskDto {
        db.with_conn(|conn| tasks_repo::find_by_id(conn, id))
            .unwrap()
            .unwrap()
    }

    fn all_tasks(db: &AppDatabase, pid: &str) -> Vec<TaskDto> {
        db.with_conn(|conn| tasks_repo::list_tasks(conn, &project_task_filter(pid)))
            .unwrap()
    }

    #[test]
    fn pull_creates_and_updates_preserving_times_when_date_equal() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (pid, _d) = make_project(&db, "P");
        let binding = bind(&db, &pid);
        assert_eq!(binding.remote_base_id.as_deref(), Some("bse1"));
        assert_eq!(binding.remote_view_id, None);
        let existing = insert_local(
            &db,
            &pid,
            "Viejo",
            Some("rec_old"),
            Some("2026-03-10"),
            Some(("09:00", "10:00")),
        );
        let (mut cl, calls) = client(vec![(
            "teable_get_records",
            tool_ok(json!({ "records": [
                { "id": "rec_new", "fields": { "Elemento": "Nueva", "Estadoo": "Hecho",
                  "Prioridad": "Alta", "fecha de entrega": "2026-04-01" } },
                { "id": "rec_old", "fields": { "Elemento": "Renombrada", "Estadoo": "En proceso",
                  "fecha de entrega": "2026-03-10T00:00:00.000Z" } }
            ]})),
        )]);
        let run = execute_sync(&db, &binding, "pull", &mut cl, &redactor()).unwrap();
        assert_eq!(run.status, "success");
        assert_eq!(
            (run.pulled, run.created_local, run.updated_local),
            (2, 1, 1)
        );
        assert_eq!(run.skipped, 0);

        let args = calls.borrow()[0].1.clone();
        assert_eq!(calls.borrow()[0].0, "teable_get_records");
        assert_eq!(args["tableId"], "tbl1");
        assert!(args.get("viewId").is_none() && args.get("baseId").is_none());
        assert_eq!(args["take"], 200);

        let old = get(&db, &existing);
        assert_eq!(old.title, "Renombrada");
        assert_eq!(old.status, TaskStatus::InProgress);
        assert_eq!(old.start_time.as_deref(), Some("09:00"));
        assert_eq!(old.end_time.as_deref(), Some("10:00"));
        let tasks = all_tasks(&db, &pid);
        assert_eq!(tasks.len(), 2);
        let new = tasks.iter().find(|t| t.title == "Nueva").unwrap();
        assert_eq!(new.status, TaskStatus::Done);
        assert!(new.completed_at.is_some());
        assert_eq!(new.scheduled_date.as_deref(), Some("2026-04-01"));
        assert_eq!(new.external_id.as_deref(), Some("rec_new"));
        assert_eq!(new.external_source.as_deref(), Some("teable"));

        let runs = list_sync_runs(&db, Some(&pid)).unwrap();
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].created_local, 1);
        assert_eq!(runs[0].updated_local, 1);
        assert_eq!(runs[0].pulled, 2);
    }

    #[test]
    fn pull_without_table_id_reads_all_tables_in_base_and_stores_table() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (pid, _d) = make_project(&db, "P");
        let binding = save_project_binding(
            &db,
            SaveSyncBindingInput {
                project_id: pid.clone(),
                provider: "teable".into(),
                server_name: "teable-srv".into(),
                remote_base_id: Some("bse1".into()),
                remote_table_id: None,
                remote_view_id: None,
            },
        )
        .unwrap();
        let (mut cl, calls) = client(vec![
            (
                "teable_list_tables",
                tool_ok(json!([
                    { "id": "tblA", "name": "Tabla A" },
                    { "id": "tblB", "name": "Tabla B" }
                ])),
            ),
            (
                "teable_get_records",
                tool_ok(json!({ "records": [
                    { "id": "recA", "fields": {
                        "Elemento": "Tarea A", "Estadoo": "Hecho",
                        "fecha de entrega": "2026-12-23"
                    } }
                ]})),
            ),
            (
                "teable_get_records",
                tool_ok(json!({ "records": [
                    { "id": "recB", "fields": {
                        "Elemento": "Tarea B", "Prioridad": "Alta"
                    } }
                ]})),
            ),
        ]);
        let run = execute_sync(&db, &binding, "pull", &mut cl, &redactor()).unwrap();
        assert_eq!(run.status, "success");
        assert_eq!((run.pulled, run.created_local, run.error_count), (2, 2, 0));
        let calls = calls.borrow();
        assert_eq!(calls[0].0, "teable_list_tables");
        assert_eq!(calls[0].1["baseId"], "bse1");
        assert_eq!(calls[1].1["tableId"], "tblA");
        assert_eq!(calls[2].1["tableId"], "tblB");
        drop(calls);

        let tasks = all_tasks(&db, &pid);
        assert_eq!(tasks.len(), 2);
        let a = tasks.iter().find(|t| t.title == "Tarea A").unwrap();
        let b = tasks.iter().find(|t| t.title == "Tarea B").unwrap();
        assert_eq!(a.external_id.as_deref(), Some("recA"));
        assert_eq!(a.external_table_id.as_deref(), Some("tblA"));
        assert_eq!(b.external_id.as_deref(), Some("recB"));
        assert_eq!(b.external_table_id.as_deref(), Some("tblB"));
    }

    #[test]
    fn push_updates_each_task_in_its_origin_table() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (pid, _d) = make_project(&db, "P");
        let binding = save_project_binding(
            &db,
            SaveSyncBindingInput {
                project_id: pid.clone(),
                provider: "teable".into(),
                server_name: "teable-srv".into(),
                remote_base_id: Some("bse1".into()),
                remote_table_id: None,
                remote_view_id: None,
            },
        )
        .unwrap();
        let id = insert_local(&db, &pid, "Tarea B", Some("recB"), None, None);
        db.with_conn(|conn| {
            conn.execute(
                "UPDATE tasks SET external_table_id = 'tblB' WHERE id = ?1",
                rusqlite::params![id],
            )?;
            Ok(())
        })
        .unwrap();
        let (mut cl, calls) = client(vec![(
            "teable_update_records",
            tool_ok(json!({ "ok": true })),
        )]);
        let run = execute_sync(&db, &binding, "push", &mut cl, &redactor()).unwrap();
        assert_eq!(run.status, "success");
        assert_eq!(run.updated_remote, 1);
        let calls = calls.borrow();
        assert_eq!(calls[0].0, "teable_update_records");
        assert_eq!(calls[0].1["tableId"], "tblB");
        assert_eq!(calls[0].1["records"][0]["id"], "recB");
    }

    #[test]
    fn pull_clears_times_when_date_changes() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (pid, _d) = make_project(&db, "P");
        let binding = bind(&db, &pid);
        let id = insert_local(
            &db,
            &pid,
            "T",
            Some("rec1"),
            Some("2026-03-10"),
            Some(("09:00", "10:00")),
        );
        let (mut cl, _) = client(vec![(
            "teable_get_records",
            tool_ok(json!([
                { "id": "rec1", "fields": { "Elemento": "T", "fecha de entrega": "2026-03-11" } }
            ])),
        )]);
        let run = execute_sync(&db, &binding, "pull", &mut cl, &redactor()).unwrap();
        assert_eq!(run.updated_local, 1);
        let t = get(&db, &id);
        assert_eq!(t.scheduled_date.as_deref(), Some("2026-03-11"));
        assert_eq!((t.start_time, t.end_time), (None, None));
    }

    #[test]
    fn pull_skips_invalid_records_and_marks_partial() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (pid, _d) = make_project(&db, "P");
        let binding = bind(&db, &pid);
        let (mut cl, _) = client(vec![(
            "teable_get_records",
            tool_ok(json!({ "records": [
                { "id": "rec_bad", "fields": { "Estadoo": "Hecho", "fecha de entrega": "no-es-fecha" } },
                { "id": "rec_ok", "fields": { "Elemento": "Válida", "fecha de entrega": "xx" } }
            ]})),
        )]);
        let run = execute_sync(&db, &binding, "pull", &mut cl, &redactor()).unwrap();
        assert_eq!((run.pulled, run.skipped, run.created_local), (2, 1, 1));
        assert!(run.error_count >= 1);
        assert_eq!(run.status, "partial");
        assert!(run.errors[0].contains("rec_bad"));
        let tasks = all_tasks(&db, &pid);
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].scheduled_date, None);
    }

    #[test]
    fn push_creates_and_updates_remote() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (pid, _d) = make_project(&db, "P");
        let binding = bind(&db, &pid);
        let new_id = insert_local(&db, &pid, "Local nueva", None, None, None);
        let linked = insert_local(&db, &pid, "Ya vinculada", Some("rec9"), None, None);
        let (mut cl, calls) = client(vec![
            (
                "teable_create_records",
                tool_ok(json!({ "records": [{ "id": "rec_created" }] })),
            ),
            ("teable_update_records", tool_ok(json!({}))),
        ]);
        let run = execute_sync(&db, &binding, "push", &mut cl, &redactor()).unwrap();
        assert_eq!(run.status, "success");
        assert_eq!(
            (run.pushed, run.created_remote, run.updated_remote),
            (2, 1, 1)
        );
        let calls = calls.borrow();
        let create = calls
            .iter()
            .find(|c| c.0 == "teable_create_records")
            .unwrap();
        assert_eq!(create.1["tableId"], "tbl1");
        assert_eq!(create.1["records"][0]["fields"]["Elemento"], "Local nueva");
        let update = calls
            .iter()
            .find(|c| c.0 == "teable_update_records")
            .unwrap();
        assert_eq!(update.1["records"][0]["id"], "rec9");
        assert_eq!(update.1["records"][0]["fields"]["Elemento"], "Ya vinculada");
        assert_eq!(
            get(&db, &new_id).external_id.as_deref(),
            Some("rec_created")
        );
        assert_eq!(get(&db, &new_id).external_source.as_deref(), Some("teable"));
        assert_eq!(get(&db, &linked).external_id.as_deref(), Some("rec9"));
    }

    #[test]
    fn push_partial_failure_keeps_local_intact_and_redacts() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (pid, _d) = make_project(&db, "P");
        let binding = bind(&db, &pid);
        let a = insert_local(&db, &pid, "A", None, None, None);
        let b = insert_local(&db, &pid, "B", None, None, None);
        let (mut cl, _) = client(vec![
            (
                "teable_create_records",
                Err(AppError::mcp_connection(format!("fallo con {SECRET}"))),
            ),
            (
                "teable_create_records",
                tool_ok(json!({ "records": [{ "id": "rec_b" }] })),
            ),
        ]);
        let run = execute_sync(&db, &binding, "push", &mut cl, &redactor()).unwrap();
        assert_eq!(run.status, "partial");
        assert_eq!((run.pushed, run.created_remote), (1, 1));
        assert!(run.error_count >= 1);
        // El orden de list_tasks no está garantizado: una falla y un éxito.
        let linked = [&a, &b]
            .into_iter()
            .filter(|id| get(&db, id).external_id.is_some())
            .count();
        assert_eq!(linked, 1);
        let failed = [&a, &b]
            .into_iter()
            .find(|id| get(&db, id).external_id.is_none())
            .unwrap();
        assert_eq!(get(&db, failed).external_source, None);
        assert!(run.errors.iter().all(|e| !e.contains(SECRET)));
        assert!(run.errors[0].contains("<REDACTED>"));
    }

    #[test]
    fn push_without_created_id_reports_error() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (pid, _d) = make_project(&db, "P");
        let binding = bind(&db, &pid);
        let id = insert_local(&db, &pid, "A", None, None, None);
        let (mut cl, _) = client(vec![(
            "teable_create_records",
            tool_ok(json!({ "ok": true })),
        )]);
        let run = execute_sync(&db, &binding, "push", &mut cl, &redactor()).unwrap();
        assert_eq!((run.pushed, run.created_remote, run.error_count), (0, 0, 1));
        assert_eq!(run.status, "error");
        assert_eq!(get(&db, &id).external_id, None);
    }

    #[test]
    fn both_runs_push_before_pull() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (pid, _d) = make_project(&db, "P");
        let binding = bind(&db, &pid);
        insert_local(&db, &pid, "Local", None, None, None);
        let (mut cl, calls) = client(vec![
            (
                "teable_create_records",
                tool_ok(json!({ "records": [{ "id": "rec_l" }] })),
            ),
            (
                "teable_get_records",
                tool_ok(json!({ "records": [
                    { "id": "rec_l", "fields": { "Elemento": "Local" } },
                    { "id": "rec_r", "fields": { "Elemento": "Remota" } }
                ]})),
            ),
        ]);
        let run = execute_sync(&db, &binding, "both", &mut cl, &redactor()).unwrap();
        let order: Vec<String> = calls.borrow().iter().map(|c| c.0.clone()).collect();
        assert_eq!(order, ["teable_create_records", "teable_get_records"]);
        assert_eq!(run.status, "success");
        assert_eq!((run.pushed, run.created_remote), (1, 1));
        assert_eq!(
            (run.pulled, run.updated_local, run.created_local),
            (2, 1, 1)
        );
        assert_eq!(run.direction, "both");
    }

    #[test]
    fn binding_crud_and_run_listing() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (pid, _d) = make_project(&db, "P");
        let (pid2, _d2) = make_project(&db, "Q");
        let input = |project_id: &str, provider: &str, server: &str| SaveSyncBindingInput {
            project_id: project_id.to_string(),
            provider: provider.to_string(),
            server_name: server.to_string(),
            remote_base_id: None,
            remote_table_id: None,
            remote_view_id: None,
        };
        assert!(matches!(
            save_project_binding(&db, input("nope", "teable", "s")),
            Err(AppError::ProjectNotFound(_))
        ));
        assert!(matches!(
            save_project_binding(&db, input(&pid, "otro", "s")),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            save_project_binding(&db, input(&pid, "teable", "  ")),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            save_project_binding(&db, input(&pid, "teable", &"x".repeat(81))),
            Err(AppError::Validation(_))
        ));
        let first = save_project_binding(&db, input(&pid, "teable", " s1 ")).unwrap();
        assert_eq!(first.server_name, "s1");
        let second = save_project_binding(&db, input(&pid, "teable", "s2")).unwrap();
        assert_eq!(second.created_at, first.created_at);
        assert_eq!(list_project_bindings(&db).unwrap().len(), 1);
        delete_project_binding(&db, &pid).unwrap();
        assert!(matches!(
            delete_project_binding(&db, &pid),
            Err(AppError::SyncBindingNotFound(_))
        ));
        assert!(list_project_bindings(&db).unwrap().is_empty());

        let b1 = bind(&db, &pid);
        let b2 = bind(&db, &pid2);
        let (mut c1, _) = client(vec![("teable_get_records", tool_ok(json!([])))]);
        execute_sync(&db, &b1, "pull", &mut c1, &redactor()).unwrap();
        let (mut c2, _) = client(vec![("teable_get_records", tool_ok(json!([])))]);
        execute_sync(&db, &b2, "pull", &mut c2, &redactor()).unwrap();
        assert_eq!(list_sync_runs(&db, None).unwrap().len(), 2);
        let only = list_sync_runs(&db, Some(&pid)).unwrap();
        assert_eq!(only.len(), 1);
        assert_eq!(only[0].project_id, pid);
    }

    #[test]
    fn sync_project_tasks_validates_before_mcp() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (pid, _d) = make_project(&db, "P");
        let run = |direction: &str| {
            sync_project_tasks(
                &db,
                SyncProjectInput {
                    project_id: pid.clone(),
                    direction: direction.to_string(),
                },
            )
        };
        assert!(matches!(run("sideways"), Err(AppError::Validation(_))));
        assert!(matches!(run("pull"), Err(AppError::SyncBindingNotFound(_))));
    }

    #[test]
    fn errors_are_redacted_in_summary_and_persisted_run() {
        let db = AppDatabase::open_in_memory().unwrap();
        let (pid, _d) = make_project(&db, "P");
        let binding = bind(&db, &pid);
        let (mut cl, _) = client(vec![(
            "teable_get_records",
            Err(AppError::mcp_protocol(format!("token {SECRET} rechazado"))),
        )]);
        let run = execute_sync(&db, &binding, "pull", &mut cl, &redactor()).unwrap();
        assert_eq!(run.status, "error");
        assert!(run.errors.iter().all(|e| !e.contains(SECRET)));
        assert!(run.errors[0].contains("<REDACTED>"));
        let persisted = list_sync_runs(&db, Some(&pid)).unwrap();
        assert!(persisted[0].errors.iter().all(|e| !e.contains(SECRET)));
        assert!(persisted[0].errors[0].contains("<REDACTED>"));
        let raw: Option<String> = db
            .with_conn(|conn| {
                Ok(conn
                    .query_row("SELECT error_summary FROM sync_runs", [], |r| r.get(0))
                    .unwrap())
            })
            .unwrap();
        assert!(!raw.unwrap().contains(SECRET));
    }
}
