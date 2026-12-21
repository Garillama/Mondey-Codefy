//! Mapeo canónico entre tareas locales y registros de la mesa Teable.

use serde_json::{json, Value};

use crate::db::tasks_repo::{TaskDto, TaskPriority, TaskStatus};

pub const TEABLE_FIELD_TITLE: &str = "Elemento";
pub const TEABLE_FIELD_TICKET: &str = "Ticket";
pub const TEABLE_FIELD_NOTES: &str = "Notas";
pub const TEABLE_FIELD_STATUS: &str = "Estadoo";
pub const TEABLE_FIELD_PRIORITY: &str = "Prioridad";
pub const TEABLE_FIELD_DATE: &str = "fecha de entrega";

const MAX_TITLE: usize = 160;
const MAX_TICKET: usize = 40;
const MAX_NOTES: usize = 4000;

pub fn status_to_teable(status: TaskStatus) -> &'static str {
    match status {
        TaskStatus::Todo => "Sin iniciar",
        TaskStatus::InProgress => "En proceso",
        TaskStatus::InReview => "En revisión",
        TaskStatus::Done => "Hecho",
        TaskStatus::Blocked => "Bloqueada",
        TaskStatus::MissingMaterial => "Falta material",
        TaskStatus::Cancelled => "Cancelada",
    }
}

/// Normaliza: trim, espacios colapsados, minúsculas y sin acentos comunes.
fn normalize_label(label: &str) -> String {
    label
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' => 'u',
            other => other,
        })
        .collect()
}

pub fn status_from_teable(label: &str) -> Option<TaskStatus> {
    match normalize_label(label).as_str() {
        "sin iniciar" => Some(TaskStatus::Todo),
        "en proceso" => Some(TaskStatus::InProgress),
        "en revision" => Some(TaskStatus::InReview),
        "hecho" => Some(TaskStatus::Done),
        "bloqueada" => Some(TaskStatus::Blocked),
        "falta material" => Some(TaskStatus::MissingMaterial),
        "cancelada" => Some(TaskStatus::Cancelled),
        _ => None,
    }
}

pub fn priority_to_teable(priority: TaskPriority) -> &'static str {
    match priority {
        TaskPriority::Critical => "Critica",
        TaskPriority::High => "Alta",
        TaskPriority::Medium => "Media",
        TaskPriority::Low => "Baja",
    }
}

pub fn priority_from_teable(label: &str) -> Option<TaskPriority> {
    match normalize_label(label).as_str() {
        "critica" => Some(TaskPriority::Critical),
        "alta" => Some(TaskPriority::High),
        "media" => Some(TaskPriority::Medium),
        "baja" => Some(TaskPriority::Low),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeableTable {
    pub id: String,
    pub name: Option<String>,
}

/// Parsea la respuesta de `teable_list_tables` (array directo o `{ tables/data }`).
pub fn parse_tables_response(value: &Value) -> Vec<TeableTable> {
    let items: &[Value] = match value {
        Value::Array(arr) => arr,
        Value::Object(map) => {
            if let Some(Value::Array(arr)) = map.get("tables") {
                arr
            } else if let Some(Value::Array(arr)) = map.get("data") {
                arr
            } else if let Some(Value::Array(arr)) = map.get("result") {
                arr
            } else {
                &[]
            }
        }
        _ => &[],
    };
    items
        .iter()
        .filter_map(|item| {
            let id = item
                .get("id")
                .or_else(|| item.get("tableId"))
                .and_then(Value::as_str)?
                .trim();
            if id.is_empty() {
                return None;
            }
            let name = item
                .get("name")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            Some(TeableTable {
                id: id.to_string(),
                name,
            })
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct TeableRecord {
    pub id: String,
    pub fields: Value,
}

pub fn parse_records_response(value: &Value) -> Vec<TeableRecord> {
    let items: &[Value] = match value {
        Value::Array(arr) => arr,
        Value::Object(map) => {
            if let Some(Value::Array(arr)) = map.get("records") {
                arr
            } else if let Some(Value::Array(arr)) = map.get("data").and_then(|d| d.get("records")) {
                arr
            } else {
                &[]
            }
        }
        _ => &[],
    };

    items
        .iter()
        .filter_map(|item| {
            let id = item.get("id")?.as_str()?.trim();
            if id.is_empty() {
                return None;
            }
            let fields = match item.get("fields") {
                Some(f) if f.is_object() => f.clone(),
                _ => json!({}),
            };
            Some(TeableRecord {
                id: id.to_string(),
                fields,
            })
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeableTaskFields {
    pub title: String,
    pub ticket: Option<String>,
    pub notes: Option<String>,
    pub status: TaskStatus,
    pub priority: TaskPriority,
    pub scheduled_date: Option<String>,
}

fn optional_text(fields: &Value, key: &str, max: usize) -> Option<String> {
    let text = fields.get(key)?.as_str()?.trim();
    if text.is_empty() {
        return None;
    }
    Some(text.chars().take(max).collect())
}

pub fn record_fields_to_task(fields: &Value) -> Result<TeableTaskFields, String> {
    let title = fields
        .get(TEABLE_FIELD_TITLE)
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    let title_len = title.chars().count();
    if title_len == 0 || title_len > MAX_TITLE {
        return Err("El registro no tiene un título válido (Elemento).".to_string());
    }

    let status = fields
        .get(TEABLE_FIELD_STATUS)
        .and_then(Value::as_str)
        .and_then(status_from_teable)
        .unwrap_or(TaskStatus::Todo);
    let priority = fields
        .get(TEABLE_FIELD_PRIORITY)
        .and_then(Value::as_str)
        .and_then(priority_from_teable)
        .unwrap_or(TaskPriority::Medium);

    let scheduled_date = fields
        .get(TEABLE_FIELD_DATE)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .and_then(|s| {
            let prefix: String = s.chars().take(10).collect();
            chrono::NaiveDate::parse_from_str(&prefix, "%Y-%m-%d").ok()
        })
        .map(|d| d.format("%Y-%m-%d").to_string());

    Ok(TeableTaskFields {
        title: title.to_string(),
        ticket: optional_text(fields, TEABLE_FIELD_TICKET, MAX_TICKET),
        notes: optional_text(fields, TEABLE_FIELD_NOTES, MAX_NOTES),
        status,
        priority,
        scheduled_date,
    })
}

pub fn task_to_teable_fields(task: &TaskDto) -> Value {
    json!({
        "Elemento": task.title,
        "Ticket": task.ticket,
        "Notas": task.notes,
        "Estadoo": status_to_teable(task.status),
        "Prioridad": priority_to_teable(task.priority),
        "fecha de entrega": task.scheduled_date,
    })
}

pub fn parse_created_record_id(value: &Value) -> Option<String> {
    let candidate = value
        .get("records")
        .and_then(|r| r.get(0))
        .or_else(|| value.get(0))
        .or_else(|| value.get("record"))
        .and_then(|r| r.get("id"))
        .or_else(|| value.get("id"))?;
    let id = candidate.as_str()?.trim();
    if id.is_empty() {
        None
    } else {
        Some(id.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::folder_inspector::{FolderHealth, ProjectStatus};

    const ALL_STATUS: [TaskStatus; 7] = [
        TaskStatus::Todo,
        TaskStatus::InProgress,
        TaskStatus::InReview,
        TaskStatus::Done,
        TaskStatus::Blocked,
        TaskStatus::MissingMaterial,
        TaskStatus::Cancelled,
    ];

    #[test]
    fn status_roundtrip_and_labels() {
        for s in ALL_STATUS {
            assert_eq!(status_from_teable(status_to_teable(s)), Some(s));
        }
        assert_eq!(status_to_teable(TaskStatus::InReview), "En revisión");
        assert_eq!(
            status_from_teable("  en   REVISION "),
            Some(TaskStatus::InReview)
        );
        assert_eq!(status_from_teable("nada"), None);
    }

    #[test]
    fn priority_roundtrip_and_accents() {
        for p in [
            TaskPriority::Critical,
            TaskPriority::High,
            TaskPriority::Medium,
            TaskPriority::Low,
        ] {
            assert_eq!(priority_from_teable(priority_to_teable(p)), Some(p));
        }
        assert_eq!(priority_to_teable(TaskPriority::Critical), "Critica");
        assert_eq!(
            priority_from_teable("Crítica"),
            Some(TaskPriority::Critical)
        );
        assert_eq!(priority_from_teable(" alta "), Some(TaskPriority::High));
        assert_eq!(priority_from_teable("x"), None);
    }

    #[test]
    fn title_validation() {
        assert!(record_fields_to_task(&json!({})).is_err());
        assert!(record_fields_to_task(&json!({"Elemento": "   "})).is_err());
        assert!(record_fields_to_task(&json!({"Elemento": 5})).is_err());
        let long = "a".repeat(161);
        let err = record_fields_to_task(&json!({"Elemento": long})).unwrap_err();
        assert_eq!(err, "El registro no tiene un título válido (Elemento).");
        let ok = record_fields_to_task(&json!({"Elemento": "á".repeat(160)})).unwrap();
        assert_eq!(ok.title.chars().count(), 160);
    }

    #[test]
    fn defaults_and_truncation() {
        let t = record_fields_to_task(&json!({
            "Elemento": " Hola ",
            "Ticket": "  ",
            "Notas": ""
        }))
        .unwrap();
        assert_eq!(t.title, "Hola");
        assert_eq!(t.ticket, None);
        assert_eq!(t.notes, None);
        assert_eq!(t.status, TaskStatus::Todo);
        assert_eq!(t.priority, TaskPriority::Medium);
        assert_eq!(t.scheduled_date, None);

        let t = record_fields_to_task(&json!({
            "Elemento": "x",
            "Ticket": "t".repeat(50),
            "Notas": "n".repeat(5000),
            "Estadoo": "Hecho",
            "Prioridad": "Baja"
        }))
        .unwrap();
        assert_eq!(t.ticket.unwrap().chars().count(), 40);
        assert_eq!(t.notes.unwrap().chars().count(), 4000);
        assert_eq!(t.status, TaskStatus::Done);
        assert_eq!(t.priority, TaskPriority::Low);
    }

    #[test]
    fn date_handling() {
        let t = record_fields_to_task(
            &json!({"Elemento": "x", "fecha de entrega": "2026-12-23T00:00:00.000Z"}),
        )
        .unwrap();
        assert_eq!(t.scheduled_date.as_deref(), Some("2026-12-23"));
        for bad in [
            json!("2026-13-45"),
            json!("hola"),
            json!(""),
            json!(20261223),
        ] {
            let t =
                record_fields_to_task(&json!({"Elemento": "x", "fecha de entrega": bad})).unwrap();
            assert_eq!(t.scheduled_date, None);
        }
    }

    #[test]
    fn parse_records_shapes() {
        let a = json!({"records": [{"id": "rec1", "fields": {"Elemento": "A"}}, {"fields": {}}]});
        let r = parse_records_response(&a);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].id, "rec1");
        let b = json!([{"id": "rec2", "fields": null}, {"id": "", "fields": {}}]);
        let r = parse_records_response(&b);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].fields, json!({}));
        let c = json!({"data": {"records": [{"id": "rec3", "fields": {"a": 1}}]}});
        assert_eq!(parse_records_response(&c)[0].id, "rec3");
        assert!(parse_records_response(&json!("x")).is_empty());
    }

    fn sample_task() -> TaskDto {
        TaskDto {
            id: "t1".into(),
            project_id: "p1".into(),
            project_name: "P".into(),
            project_color: "#fff".into(),
            project_status: ProjectStatus::Active,
            project_folder_path: "/tmp".into(),
            project_folder_health: FolderHealth::Available,
            title: "Título".into(),
            ticket: None,
            notes: Some("nota".into()),
            status: TaskStatus::Blocked,
            priority: TaskPriority::Critical,
            scheduled_date: Some("2026-12-23".into()),
            start_time: None,
            end_time: None,
            external_source: None,
            external_id: None,
            external_table_id: None,
            completed_at: None,
            created_at: "x".into(),
            updated_at: "x".into(),
            orca_link: None,
        }
    }

    #[test]
    fn task_to_fields_exact_keys() {
        let v = task_to_teable_fields(&sample_task());
        let obj = v.as_object().unwrap();
        let mut keys: Vec<&str> = obj.keys().map(String::as_str).collect();
        keys.sort();
        let mut expected = vec![
            TEABLE_FIELD_TITLE,
            TEABLE_FIELD_TICKET,
            TEABLE_FIELD_NOTES,
            TEABLE_FIELD_STATUS,
            TEABLE_FIELD_PRIORITY,
            TEABLE_FIELD_DATE,
        ];
        expected.sort();
        assert_eq!(keys, expected);
        assert_eq!(v["Ticket"], Value::Null);
        assert_eq!(v["Estadoo"], "Bloqueada");
        assert_eq!(v["Prioridad"], "Critica");
        assert_eq!(v["fecha de entrega"], "2026-12-23");
    }

    #[test]
    fn created_record_id_shapes() {
        assert_eq!(
            parse_created_record_id(&json!({"records":[{"id":" r1 "}]})),
            Some("r1".into())
        );
        assert_eq!(
            parse_created_record_id(&json!([{"id":"r2"}])),
            Some("r2".into())
        );
        assert_eq!(
            parse_created_record_id(&json!({"id":"r3"})),
            Some("r3".into())
        );
        assert_eq!(
            parse_created_record_id(&json!({"record":{"id":"r4"}})),
            Some("r4".into())
        );
        assert_eq!(parse_created_record_id(&json!({"id":"  "})), None);
        assert_eq!(parse_created_record_id(&json!({})), None);
    }
}
