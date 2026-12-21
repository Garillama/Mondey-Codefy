//! Orquestación Orca: registro de carpetas, worktrees por tarea, lanzamiento de agentes
//! y refresco de estado. Nunca se mantiene el lock de `AppDatabase` mientras corre el CLI.

use chrono::{SecondsFormat, Utc};
use serde::{Deserialize, Serialize};

pub use crate::db::orca_repo::TaskOrcaLinkDto;
use crate::db::orca_repo::{self, TaskOrcaLinkRecord};
use crate::db::projects_repo::{self, ProjectDto};
use crate::db::tasks_repo::{self, TaskDto, TaskPriority, TaskStatus};
use crate::db::AppDatabase;
use crate::error::AppError;
use crate::services::folder_inspector::{FolderHealth, FolderKind, ProjectStatus};
use crate::services::orca_cli::{
    collect_status_signals, created_worktree_from_entry, extract_entry_branch, extract_entry_id,
    extract_entry_path, find_existing_task_worktree, find_repo_registration, find_worktree_entry,
    map_orca_agent_status, map_orca_agent_status_or_idle, parse_repo_id, parse_terminal_handle,
    parse_worktree_created, resolve_orca_binary, CreatedWorktree, OrcaAgentStatus, OrcaCli,
};

const SUPPORTED_AGENTS: [&str; 3] = ["claude", "codex", "opencode"];
const PROMPT_MAX_CHARS: usize = 4000;
const SLUG_MAX_CHARS: usize = 32;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrcaProjectLinkDto {
    pub project_id: String,
    pub project_name: String,
    pub canonical_path: String,
    pub folder_kind: FolderKind,
    pub registered: bool,
    pub repo_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTaskWorktreeInput {
    pub task_id: String,
    pub reference_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchTaskAgentInput {
    pub task_id: String,
    pub agent: String,
    pub prompt: Option<String>,
}

fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

// ---------------------------------------------------------------------------
// Helpers de carga y validación
// ---------------------------------------------------------------------------

fn load_project(db: &AppDatabase, project_id: &str) -> Result<ProjectDto, AppError> {
    db.with_conn(|conn| {
        projects_repo::find_by_id(conn, project_id)?
            .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))
    })
}

fn check_folder_health(project: &ProjectDto) -> Result<(), AppError> {
    match project.folder_health {
        FolderHealth::Available => Ok(()),
        FolderHealth::NotFound => Err(AppError::folder_not_found(
            "La carpeta vinculada ya no existe en esa ubicación.",
        )),
        FolderHealth::AccessDenied => Err(AppError::folder_access_denied(
            "No hay permisos de acceso a la carpeta vinculada.",
        )),
    }
}

fn check_project_usable(project: &ProjectDto) -> Result<(), AppError> {
    if project.status == ProjectStatus::Archived {
        return Err(AppError::ProjectArchived);
    }
    check_folder_health(project)
}

/// Carga tarea y proyecto en una sola sección de DB y valida el proyecto.
fn load_task_and_project(
    db: &AppDatabase,
    task_id: &str,
) -> Result<(TaskDto, ProjectDto), AppError> {
    let (task, project) = db.with_conn(|conn| {
        let task = tasks_repo::find_by_id(conn, task_id)?
            .ok_or_else(|| AppError::task_not_found("No se encontró la tarea."))?;
        let project = projects_repo::find_by_id(conn, &task.project_id)?
            .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))?;
        Ok((task, project))
    })?;
    check_project_usable(&project)?;
    Ok((task, project))
}

// ---------------------------------------------------------------------------
// register_project_folder
// ---------------------------------------------------------------------------

/// Registra (si falta) la carpeta del proyecto en Orca. No toca la DB.
fn ensure_repo_registered(
    project: &ProjectDto,
    cli: &OrcaCli,
) -> Result<OrcaProjectLinkDto, AppError> {
    check_folder_health(project)?;
    let list = cli.run_json(&["repo", "list", "--json"])?;
    let repo_id = match find_repo_registration(&list, &project.canonical_path) {
        Some(id) => Some(id),
        None => {
            let kind = match project.folder_kind {
                FolderKind::StandardFolder => "folder",
                FolderKind::GitRepo => "git",
            };
            let added = cli.run_json(&[
                "repo",
                "add",
                "--path",
                &project.canonical_path,
                "--kind",
                kind,
                "--json",
            ])?;
            parse_repo_id(&added)
        }
    };
    Ok(OrcaProjectLinkDto {
        project_id: project.id.clone(),
        project_name: project.name.clone(),
        canonical_path: project.canonical_path.clone(),
        folder_kind: project.folder_kind,
        registered: true,
        repo_id,
    })
}

pub fn register_project_folder(
    db: &AppDatabase,
    project_id: &str,
) -> Result<OrcaProjectLinkDto, AppError> {
    let cli = resolve_orca_binary()?;
    register_project_folder_with_cli(db, project_id, &cli)
}

pub(crate) fn register_project_folder_with_cli(
    db: &AppDatabase,
    project_id: &str,
    cli: &OrcaCli,
) -> Result<OrcaProjectLinkDto, AppError> {
    let project = load_project(db, project_id)?;
    ensure_repo_registered(&project, cli)
}

// ---------------------------------------------------------------------------
// create_task_worktree
// ---------------------------------------------------------------------------

/// Slug del worktree: ticket o título normalizado + sufijo del id de la tarea.
pub fn build_worktree_name(task: &TaskDto) -> String {
    let base = task
        .ticket
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .unwrap_or(task.title.as_str());
    let mut slug = String::new();
    for c in base.chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug: String = slug
        .trim_matches('-')
        .chars()
        .take(SLUG_MAX_CHARS)
        .collect();
    let slug = slug.trim_matches('-');
    let slug = if slug.is_empty() { "tarea" } else { slug };
    let suffix: String = task
        .id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .take(6)
        .collect();
    if suffix.is_empty() {
        slug.to_string()
    } else {
        format!("{slug}-{suffix}")
    }
}

fn normalize_reference_url(url: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(url) = url.map(str::trim).filter(|u| !u.is_empty()) else {
        return Ok(None);
    };
    if url.starts_with("http://") || url.starts_with("https://") {
        Ok(Some(url.to_string()))
    } else {
        Err(AppError::validation(
            "La URL de referencia debe iniciar con http:// o https://.",
        ))
    }
}

fn worktree_selector(id: Option<&str>, path: Option<&str>) -> Option<String> {
    let id = id.map(str::trim).filter(|s| !s.is_empty());
    let path = path.map(str::trim).filter(|s| !s.is_empty());
    match (id, path) {
        (Some(id), _) => Some(format!("id:{id}")),
        (None, Some(p)) => Some(format!("path:{p}")),
        _ => None,
    }
}

pub fn create_task_worktree(
    db: &AppDatabase,
    input: CreateTaskWorktreeInput,
) -> Result<TaskOrcaLinkDto, AppError> {
    // Validar antes de resolver el CLI para fallar rápido ante entrada inválida.
    normalize_reference_url(input.reference_url.as_deref())?;
    let cli = resolve_orca_binary()?;
    create_task_worktree_with_cli(db, &input.task_id, input.reference_url.as_deref(), &cli)
}

fn open_orca_runtime(cli: &OrcaCli) -> Result<(), AppError> {
    cli.run_json(&["open", "--json"])?;
    Ok(())
}

fn save_worktree_link(
    db: &AppDatabase,
    task: &TaskDto,
    project: &ProjectDto,
    created: &CreatedWorktree,
    existing: Option<&TaskOrcaLinkDto>,
) -> Result<TaskOrcaLinkDto, AppError> {
    let now = now_iso();
    db.with_conn(|conn| {
        let current = match existing {
            Some(link) => Some(link.clone()),
            None => orca_repo::find_by_task(conn, &task.id)?,
        };
        let record = TaskOrcaLinkRecord {
            id: current
                .as_ref()
                .map(|l| l.id.clone())
                .unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
            task_id: task.id.clone(),
            project_id: project.id.clone(),
            worktree_id: created
                .worktree_id
                .clone()
                .or_else(|| current.as_ref().and_then(|l| l.worktree_id.clone())),
            worktree_path: created
                .path
                .clone()
                .or_else(|| current.as_ref().and_then(|l| l.worktree_path.clone())),
            branch: created
                .branch
                .clone()
                .or_else(|| current.as_ref().and_then(|l| l.branch.clone())),
            agent_name: current.as_ref().and_then(|l| l.agent_name.clone()),
            agent_status: current
                .as_ref()
                .map(|l| l.agent_status.clone())
                .unwrap_or_else(|| "idle".to_string()),
            terminal_handle: current.as_ref().and_then(|l| l.terminal_handle.clone()),
            last_activity_at: current.as_ref().and_then(|l| l.last_activity_at.clone()),
            created_at: current
                .as_ref()
                .map(|l| l.created_at.clone())
                .unwrap_or_else(|| now.clone()),
            updated_at: now.clone(),
        };
        orca_repo::upsert_link(conn, &record)
    })
}

/// Asegura que Orca esté abierto, el repo registrado y que exista un worktree
/// para la tarea: reutiliza el vínculo o cualquier worktree ya presente en Orca
/// con el nombre/rama de la tarea; solo lo crea si no existe.
fn ensure_task_worktree_with_cli(
    db: &AppDatabase,
    task_id: &str,
    reference_url: Option<&str>,
    cli: &OrcaCli,
) -> Result<(TaskDto, ProjectDto, TaskOrcaLinkDto), AppError> {
    let reference_url = normalize_reference_url(reference_url)?;
    let (task, project) = load_task_and_project(db, task_id)?;
    open_orca_runtime(cli)?;
    let repo_link = ensure_repo_registered(&project, cli)?;

    let existing = db.with_conn(|conn| orca_repo::find_by_task(conn, task_id))?;
    let slug = build_worktree_name(&task);
    let ps = cli.run_json(&["worktree", "ps", "--json"])?;

    let linked_in_orca = existing.as_ref().and_then(|link| {
        find_worktree_entry(
            &ps,
            link.worktree_id.as_deref(),
            link.worktree_path.as_deref(),
        )
        .and_then(created_worktree_from_entry)
    });
    let existing_in_orca = linked_in_orca.or_else(|| {
        find_existing_task_worktree(
            &ps,
            repo_link.repo_id.as_deref(),
            &project.canonical_path,
            &slug,
        )
    });

    let created = match existing_in_orca {
        Some(worktree) => worktree,
        None => {
            let repo_selector = format!("path:{}", project.canonical_path);
            let value = cli.run_json(&[
                "worktree",
                "create",
                "--name",
                &slug,
                "--no-parent",
                "--repo",
                &repo_selector,
                "--json",
            ])?;
            parse_worktree_created(&value).ok_or_else(|| {
                AppError::orca_invalid_output("El CLI de Orca no devolvió los datos del worktree.")
            })?
        }
    };

    if let Some(url) = reference_url.as_deref() {
        let selector = worktree_selector(created.worktree_id.as_deref(), created.path.as_deref())
            .ok_or_else(|| {
            AppError::orca_invalid_output("El CLI de Orca no devolvió los datos del worktree.")
        })?;
        cli.run_json(&["reference", "add", url, "--worktree", &selector, "--json"])?;
    }

    let link = save_worktree_link(db, &task, &project, &created, existing.as_ref())?;
    Ok((task, project, link))
}

pub(crate) fn create_task_worktree_with_cli(
    db: &AppDatabase,
    task_id: &str,
    reference_url: Option<&str>,
    cli: &OrcaCli,
) -> Result<TaskOrcaLinkDto, AppError> {
    let (_, _, link) = ensure_task_worktree_with_cli(db, task_id, reference_url, cli)?;
    Ok(link)
}

// ---------------------------------------------------------------------------
// launch_task_agent
// ---------------------------------------------------------------------------

fn status_label(status: TaskStatus) -> &'static str {
    match status {
        TaskStatus::Todo => "Sin iniciar",
        TaskStatus::InProgress => "En proceso",
        TaskStatus::InReview => "En revisión",
        TaskStatus::Done => "Terminada",
        TaskStatus::Blocked => "Bloqueada",
        TaskStatus::MissingMaterial => "Falta material",
        TaskStatus::Cancelled => "Cancelada",
    }
}

fn priority_label(priority: TaskPriority) -> &'static str {
    match priority {
        TaskPriority::Critical => "Crítica",
        TaskPriority::High => "Alta",
        TaskPriority::Medium => "Media",
        TaskPriority::Low => "Baja",
    }
}

fn truncate_chars(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

/// Prompt por defecto con el contexto de la tarea (sin variables de entorno ni tokens).
pub fn build_task_prompt(task: &TaskDto, project: &ProjectDto) -> String {
    let ticket = task
        .ticket
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .unwrap_or("Sin ticket");
    let date = task.scheduled_date.as_deref().unwrap_or("Sin programar");
    let schedule = match (task.start_time.as_deref(), task.end_time.as_deref()) {
        (Some(s), Some(e)) => format!("{date} ({s}-{e})"),
        (Some(s), None) => format!("{date} (desde {s})"),
        _ => date.to_string(),
    };
    let notes = task
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .unwrap_or("(sin notas)");
    let prompt = format!(
        "Proyecto: {} ({})\nTarea: {}\nTicket: {}\nEstado: {}\nPrioridad: {}\nFecha: {}\nNotas: {}\n\nContinúa con esta tarea trabajando en este worktree.",
        project.name,
        project.canonical_path,
        task.title,
        ticket,
        status_label(task.status),
        priority_label(task.priority),
        schedule,
        notes
    );
    truncate_chars(&prompt, PROMPT_MAX_CHARS)
}

pub fn launch_task_agent(
    db: &AppDatabase,
    input: LaunchTaskAgentInput,
) -> Result<TaskOrcaLinkDto, AppError> {
    validate_agent(&input.agent)?;
    let cli = resolve_orca_binary()?;
    launch_task_agent_with_cli(
        db,
        &input.task_id,
        &input.agent,
        input.prompt.as_deref(),
        &cli,
    )
}

fn validate_agent(agent: &str) -> Result<(), AppError> {
    if SUPPORTED_AGENTS.contains(&agent) {
        Ok(())
    } else {
        Err(AppError::validation(
            "Agente de Orca no soportado. Use claude, codex u opencode.",
        ))
    }
}

pub(crate) fn launch_task_agent_with_cli(
    db: &AppDatabase,
    task_id: &str,
    agent: &str,
    prompt: Option<&str>,
    cli: &OrcaCli,
) -> Result<TaskOrcaLinkDto, AppError> {
    validate_agent(agent)?;
    let (task, project, link) = ensure_task_worktree_with_cli(db, task_id, None, cli)?;
    let selector = worktree_selector(link.worktree_id.as_deref(), link.worktree_path.as_deref())
        .ok_or_else(|| {
            AppError::orca_invalid_output("El vínculo de Orca no tiene un worktree utilizable.")
        })?;

    let prompt = prompt
        .map(|p| truncate_chars(p.trim(), PROMPT_MAX_CHARS))
        .filter(|p| !p.is_empty())
        .unwrap_or_else(|| build_task_prompt(&task, &project));

    let value = cli.run_json(&[
        "agent",
        "launch",
        "--agent",
        agent,
        "--worktree",
        &selector,
        "--prompt",
        &prompt,
        "--json",
        "--focus",
    ])?;
    let terminal_handle = parse_terminal_handle(&value);

    let now = now_iso();
    db.with_conn(|conn| {
        let record = TaskOrcaLinkRecord {
            id: link.id.clone(),
            task_id: link.task_id.clone(),
            project_id: link.project_id.clone(),
            worktree_id: link.worktree_id.clone(),
            worktree_path: link.worktree_path.clone(),
            branch: link.branch.clone(),
            agent_name: Some(agent.to_string()),
            agent_status: "running".to_string(),
            terminal_handle,
            last_activity_at: Some(now.clone()),
            created_at: link.created_at.clone(),
            updated_at: now.clone(),
        };
        orca_repo::upsert_link(conn, &record)
    })
}

// ---------------------------------------------------------------------------
// refresh_task_links
// ---------------------------------------------------------------------------

pub fn refresh_task_links(
    db: &AppDatabase,
    task_id: Option<&str>,
) -> Result<Vec<TaskOrcaLinkDto>, AppError> {
    // Sin vínculos no hace falta resolver ni invocar el CLI.
    if db
        .with_conn(|conn| orca_repo::list_links(conn, task_id))?
        .is_empty()
    {
        return Ok(vec![]);
    }
    let cli = resolve_orca_binary()?;
    refresh_task_links_with_cli(db, task_id, &cli)
}

pub(crate) fn refresh_task_links_with_cli(
    db: &AppDatabase,
    task_id: Option<&str>,
    cli: &OrcaCli,
) -> Result<Vec<TaskOrcaLinkDto>, AppError> {
    let links = db.with_conn(|conn| orca_repo::list_links(conn, task_id))?;
    if links.is_empty() {
        return Ok(vec![]);
    }
    let ps = cli.run_json(&["worktree", "ps", "--json"])?;
    let now = now_iso();

    let records: Vec<TaskOrcaLinkRecord> = links
        .into_iter()
        .map(|link| {
            let mut record = TaskOrcaLinkRecord {
                id: link.id,
                task_id: link.task_id,
                project_id: link.project_id,
                worktree_id: link.worktree_id,
                worktree_path: link.worktree_path,
                branch: link.branch,
                agent_name: link.agent_name,
                agent_status: String::new(),
                terminal_handle: link.terminal_handle,
                last_activity_at: Some(now.clone()),
                created_at: link.created_at,
                updated_at: now.clone(),
            };
            match find_worktree_entry(
                &ps,
                record.worktree_id.as_deref(),
                record.worktree_path.as_deref(),
            ) {
                Some(entry) => {
                    let signals = collect_status_signals(entry);
                    let refs: Vec<&str> = signals.iter().map(String::as_str).collect();
                    let status = if refs.is_empty() {
                        map_orca_agent_status_or_idle(&[])
                    } else {
                        map_orca_agent_status(&refs)
                    };
                    if let Some(id) = extract_entry_id(entry) {
                        record.worktree_id = Some(id);
                    }
                    if let Some(p) = extract_entry_path(entry) {
                        record.worktree_path = Some(p);
                    }
                    if let Some(b) = extract_entry_branch(entry) {
                        record.branch = Some(b);
                    }
                    record.agent_status = status.as_str().to_string();
                }
                None => record.agent_status = OrcaAgentStatus::Unknown.as_str().to_string(),
            }
            record
        })
        .collect();

    db.with_conn(|conn| {
        records
            .iter()
            .map(|r| orca_repo::upsert_link(conn, r))
            .collect::<Result<Vec<_>, _>>()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::project_service::{self, CreateProjectInput};
    use crate::services::task_service::{self, CreateTaskInput};
    use std::path::{Path, PathBuf};

    struct Env {
        db: AppDatabase,
        _dir: tempfile::TempDir,
        root: PathBuf,
    }

    fn setup() -> Env {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        Env {
            db: AppDatabase::open_in_memory().unwrap(),
            _dir: dir,
            root,
        }
    }

    fn make_project(env: &Env, name: &str, git: bool) -> ProjectDto {
        let folder = env.root.join(name);
        std::fs::create_dir_all(&folder).unwrap();
        if git {
            std::fs::create_dir_all(folder.join(".git")).unwrap();
            std::fs::write(folder.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        }
        project_service::create_project(
            &env.db,
            CreateProjectInput {
                name: name.to_string(),
                description: None,
                color: None,
                folder_path: folder.to_string_lossy().to_string(),
            },
        )
        .unwrap()
    }

    fn make_task(env: &Env, project: &ProjectDto, title: &str, ticket: Option<&str>) -> TaskDto {
        task_service::create_task(
            &env.db,
            CreateTaskInput {
                project_id: project.id.clone(),
                title: title.to_string(),
                ticket: ticket.map(str::to_string),
                notes: Some("Notas importantes".to_string()),
                status: None,
                priority: None,
                scheduled_date: None,
                start_time: None,
                end_time: None,
            },
        )
        .unwrap()
    }

    /// Script falso: registra cada invocación en `calls.log` y responde por subcomando.
    #[cfg(unix)]
    fn fake_cli(env: &Env, repo_list: &str, ps: &str, fail_agent: bool) -> (OrcaCli, PathBuf) {
        use std::os::unix::fs::PermissionsExt;
        let log = env.root.join("calls.log");
        let script = env.root.join("fake-orca.sh");
        let agent = if fail_agent {
            "echo 'boom Bearer abc123 end' >&2; exit 3"
        } else {
            r#"echo '{"terminalHandle":"term_42"}'"#
        };
        let body = format!(
            r#"#!/bin/sh
printf '%s\n' "$*" >> '{log}'
case "$1 $2" in
  "repo list") echo '{repo_list}' ;;
  "repo add") echo '{{"id":"repo_new"}}' ;;
  "worktree create") echo '{{"worktree":{{"id":"wt_1","path":"/tmp/wt_1","branch":"feat/x"}}}}' ;;
  "reference add") echo '{{"ok":true}}' ;;
  "agent launch") {agent} ;;
  "worktree ps") echo '{ps}' ;;
  *) echo '{{}}' ;;
esac
"#,
            log = log.display(),
        );
        std::fs::write(&script, body).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        (OrcaCli::with_binary(script), log)
    }

    fn calls(log: &Path) -> Vec<String> {
        std::fs::read_to_string(log)
            .unwrap_or_default()
            .lines()
            .map(str::to_string)
            .collect()
    }

    fn count(log: &Path, prefix: &str) -> usize {
        calls(log).iter().filter(|l| l.starts_with(prefix)).count()
    }

    #[test]
    #[cfg(unix)]
    fn register_git_project_calls_repo_add() {
        let env = setup();
        let p = make_project(&env, "gitproj", true);
        let (cli, log) = fake_cli(&env, "[]", "[]", false);
        let dto = register_project_folder_with_cli(&env.db, &p.id, &cli).unwrap();
        assert!(dto.registered);
        assert_eq!(dto.repo_id.as_deref(), Some("repo_new"));
        let add = calls(&log)
            .into_iter()
            .find(|l| l.starts_with("repo add"))
            .unwrap();
        assert!(add.contains("--kind git"), "{add}");
        assert!(
            add.contains(&format!("--path {}", p.canonical_path)),
            "{add}"
        );
        assert!(add.ends_with("--json"));
    }

    #[test]
    #[cfg(unix)]
    fn register_standard_folder_uses_folder_kind() {
        let env = setup();
        let p = make_project(&env, "plain", false);
        let (cli, log) = fake_cli(&env, "[]", "[]", false);
        register_project_folder_with_cli(&env.db, &p.id, &cli).unwrap();
        let add = calls(&log)
            .into_iter()
            .find(|l| l.starts_with("repo add"))
            .unwrap();
        assert!(add.contains("--kind folder"), "{add}");
    }

    #[test]
    #[cfg(unix)]
    fn register_existing_repo_skips_add() {
        let env = setup();
        let p = make_project(&env, "known", false);
        let list = format!(r#"[{{"id":"repo_9","path":"{}"}}]"#, p.canonical_path);
        let (cli, log) = fake_cli(&env, &list, "[]", false);
        let dto = register_project_folder_with_cli(&env.db, &p.id, &cli).unwrap();
        assert_eq!(dto.repo_id.as_deref(), Some("repo_9"));
        assert!(dto.registered);
        assert_eq!(count(&log, "repo add"), 0);
    }

    #[test]
    #[cfg(unix)]
    fn register_missing_folder_and_project_errors() {
        let env = setup();
        let p = make_project(&env, "gone", false);
        env.db
            .with_conn(|c| {
                projects_repo::update_health_check(
                    c,
                    &p.id,
                    &p.canonical_path,
                    p.folder_kind,
                    None,
                    false,
                    FolderHealth::NotFound,
                    "2026-01-01T00:00:00Z",
                )
            })
            .unwrap();
        let (cli, log) = fake_cli(&env, "[]", "[]", false);
        let err = register_project_folder_with_cli(&env.db, &p.id, &cli).unwrap_err();
        assert!(matches!(err, AppError::FolderNotFound(_)));
        let err = register_project_folder_with_cli(&env.db, "nope", &cli).unwrap_err();
        assert!(matches!(err, AppError::ProjectNotFound(_)));
        assert!(calls(&log).is_empty());
    }

    #[test]
    #[cfg(unix)]
    fn create_worktree_persists_link_and_is_idempotent() {
        let env = setup();
        let p = make_project(&env, "wtproj", true);
        let t = make_task(&env, &p, "Arreglar Menú Ñandú!", None);
        let (cli, log) = fake_cli(&env, "[]", "[]", false);
        let first = create_task_worktree_with_cli(&env.db, &t.id, None, &cli).unwrap();
        assert_eq!(first.worktree_id.as_deref(), Some("wt_1"));
        assert_eq!(first.worktree_path.as_deref(), Some("/tmp/wt_1"));
        assert_eq!(first.branch.as_deref(), Some("feat/x"));
        assert_eq!(first.agent_status, "idle");
        assert!(calls(&log).iter().any(|l| l == "open --json"));
        let create = calls(&log)
            .into_iter()
            .find(|l| l.starts_with("worktree create"))
            .unwrap();
        assert!(create.contains("--no-parent"));
        assert!(create.contains(&format!("--repo path:{}", p.canonical_path)));

        let ps = r#"{"worktrees":[{"worktreeId":"wt_1","path":"/tmp/wt_1","branch":"feat/x"}]}"#;
        let (cli2, log2) = fake_cli(&env, "[]", ps, false);
        let creates_before = count(&log2, "worktree create");
        let second = create_task_worktree_with_cli(&env.db, &t.id, None, &cli2).unwrap();
        assert_eq!(second.id, first.id);
        assert_eq!(second.created_at, first.created_at);
        assert_eq!(second.worktree_id.as_deref(), Some("wt_1"));
        assert_eq!(count(&log2, "worktree create"), creates_before);
        let n = env
            .db
            .with_conn(|c| orca_repo::list_links(c, None))
            .unwrap()
            .len();
        assert_eq!(n, 1);
    }

    #[test]
    #[cfg(unix)]
    fn create_worktree_reference_url() {
        let env = setup();
        let p = make_project(&env, "refproj", false);
        let t = make_task(&env, &p, "Con referencia", Some("ABC-1"));
        let (cli, log) = fake_cli(&env, "[]", "[]", false);
        create_task_worktree_with_cli(&env.db, &t.id, Some("  https://ex.com/a "), &cli).unwrap();
        let r = calls(&log)
            .into_iter()
            .find(|l| l.starts_with("reference add"))
            .unwrap();
        assert!(r.contains("https://ex.com/a"));
        assert!(r.contains("--worktree id:wt_1"));

        let t2 = make_task(&env, &p, "Otra", None);
        let before = calls(&log).len();
        let err =
            create_task_worktree_with_cli(&env.db, &t2.id, Some("ftp://x"), &cli).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
        assert_eq!(calls(&log).len(), before);
        let link = env
            .db
            .with_conn(|c| orca_repo::find_by_task(c, &t2.id))
            .unwrap();
        assert!(link.is_none());
    }

    #[test]
    fn worktree_name_slug() {
        let env = setup();
        let p = make_project(&env, "slugproj", false);
        let t = make_task(&env, &p, "  Ñandú -- Menú/Principal!! ", None);
        let name = build_worktree_name(&t);
        let suffix: String =
            t.id.chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .map(|c| c.to_ascii_lowercase())
                .take(6)
                .collect();
        assert!(name.ends_with(&format!("-{suffix}")), "{name}");
        assert!(name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'));
        assert!(!name.contains("--"));
        assert!(!name.starts_with('-'));

        let t2 = make_task(&env, &p, "!!!", None);
        assert!(build_worktree_name(&t2).starts_with("tarea-"));
        let long = make_task(&env, &p, &"a".repeat(80), None);
        assert_eq!(build_worktree_name(&long).len(), 32 + 1 + suffix.len());
    }

    #[test]
    #[cfg(unix)]
    fn launch_without_link_creates_worktree_then_agent() {
        let env = setup();
        let p = make_project(&env, "launchproj", true);
        let t = make_task(&env, &p, "Implementar login", Some("TCK-77"));
        let (cli, log) = fake_cli(&env, "[]", "[]", false);
        let link = launch_task_agent_with_cli(&env.db, &t.id, "claude", None, &cli).unwrap();
        assert_eq!(link.agent_name.as_deref(), Some("claude"));
        assert_eq!(link.agent_status, "running");
        assert_eq!(link.terminal_handle.as_deref(), Some("term_42"));
        assert!(link.last_activity_at.is_some());
        assert_eq!(count(&log, "worktree create"), 1);
        let launch = std::fs::read_to_string(&log).unwrap(); // el prompt es multilínea
        assert!(launch.contains("agent launch --agent claude"));
        assert!(launch.contains("--worktree id:wt_1"));
        assert!(launch.contains("--prompt"));
        assert!(launch.contains("Implementar login"));
        assert!(launch.contains("TCK-77"));
        assert!(launch.contains("Notas importantes"));
    }

    #[test]
    #[cfg(unix)]
    fn launch_reuses_existing_link_and_rejects_bad_agent() {
        let env = setup();
        let p = make_project(&env, "reuse", false);
        let t = make_task(&env, &p, "Reusar", None);
        let ps = r#"{"worktrees":[{"worktreeId":"wt_1","path":"/tmp/wt_1","branch":"feat/x"}]}"#;
        let (cli, log) = fake_cli(&env, "[]", ps, false);
        create_task_worktree_with_cli(&env.db, &t.id, None, &cli).unwrap();
        let before = calls(&log).len();
        let err = launch_task_agent_with_cli(&env.db, &t.id, "gemini", None, &cli).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
        assert_eq!(calls(&log).len(), before);
        launch_task_agent_with_cli(&env.db, &t.id, "codex", Some("  hola  "), &cli).unwrap();
        assert_eq!(count(&log, "worktree create"), 1);
        let launch = calls(&log)
            .into_iter()
            .find(|l| l.starts_with("agent launch"))
            .unwrap();
        assert!(launch.contains("--prompt hola --json --focus"), "{launch}");
    }

    #[test]
    #[cfg(unix)]
    fn launch_reuses_worktree_already_in_orca_when_local_link_is_missing() {
        let env = setup();
        let p = make_project(&env, "orcareuse", true);
        let t = make_task(&env, &p, "Reutilizar rama", Some("ABC-9"));
        let slug = build_worktree_name(&t);
        let ps = format!(
            r#"{{"worktrees":[{{"worktreeId":"wt_existing","path":"/tmp/wt_existing","branch":"refs/heads/Garillama/{slug}","displayName":"{slug}"}}]}}"#
        );
        let (cli, log) = fake_cli(&env, "[]", &ps, false);
        let link = launch_task_agent_with_cli(&env.db, &t.id, "claude", None, &cli).unwrap();
        assert_eq!(link.worktree_id.as_deref(), Some("wt_existing"));
        assert_eq!(link.worktree_path.as_deref(), Some("/tmp/wt_existing"));
        assert_eq!(
            link.branch.as_deref(),
            Some(format!("refs/heads/Garillama/{slug}")).as_deref()
        );
        assert_eq!(count(&log, "worktree create"), 0);
        let launch = calls(&log)
            .into_iter()
            .find(|l| l.starts_with("agent launch"))
            .unwrap();
        assert!(launch.contains("--worktree id:wt_existing"), "{launch}");
        let log_text = std::fs::read_to_string(&log).unwrap();
        assert!(log_text.contains("--focus"), "{log_text}");
        assert!(calls(&log).iter().any(|l| l == "open --json"));
    }

    #[test]
    #[cfg(unix)]
    fn launch_recreates_worktree_when_linked_one_disappeared_from_orca() {
        let env = setup();
        let p = make_project(&env, "orcamissing", true);
        let t = make_task(&env, &p, "Rama perdida", None);
        let (cli, _log) = fake_cli(&env, "[]", "[]", false);
        let first = create_task_worktree_with_cli(&env.db, &t.id, None, &cli).unwrap();
        assert_eq!(first.worktree_id.as_deref(), Some("wt_1"));

        let ps = r#"{"worktrees":[{"worktreeId":"wt_1","path":"/tmp/wt_1","branch":"feat/x"}]}"#;
        let (cli2, _log2) = fake_cli(&env, "[]", ps, false);
        let second = launch_task_agent_with_cli(&env.db, &t.id, "claude", None, &cli2).unwrap();
        assert_eq!(second.worktree_id.as_deref(), Some("wt_1"));
        assert_eq!(second.agent_name.as_deref(), Some("claude"));
    }

    #[test]
    #[cfg(unix)]
    fn launch_failure_redacts_and_keeps_link_idle() {
        let env = setup();
        let p = make_project(&env, "failproj", false);
        let t = make_task(&env, &p, "Falla", None);
        let (cli, _log) = fake_cli(&env, "[]", "[]", true);
        let err = launch_task_agent_with_cli(&env.db, &t.id, "claude", None, &cli).unwrap_err();
        match err {
            AppError::OrcaCommandError(m) => {
                assert!(m.contains("<REDACTED>"), "{m}");
                assert!(!m.contains("abc123"), "{m}");
            }
            other => panic!("inesperado: {other:?}"),
        }
        let link = env
            .db
            .with_conn(|c| orca_repo::find_by_task(c, &t.id))
            .unwrap()
            .unwrap();
        assert_eq!(link.agent_status, "idle");
        assert!(link.agent_name.is_none());
    }

    #[test]
    #[cfg(unix)]
    fn launch_archived_project_is_rejected() {
        let env = setup();
        let p = make_project(&env, "arch", false);
        let t = make_task(&env, &p, "Archivada", None);
        project_service::set_project_status(&env.db, &p.id, ProjectStatus::Archived).unwrap();
        let (cli, log) = fake_cli(&env, "[]", "[]", false);
        let err = launch_task_agent_with_cli(&env.db, &t.id, "claude", None, &cli).unwrap_err();
        assert!(matches!(err, AppError::ProjectArchived));
        assert!(calls(&log).is_empty());
    }

    #[test]
    #[cfg(unix)]
    fn refresh_maps_states_and_missing() {
        let env = setup();
        let p = make_project(&env, "refresh", false);
        let t1 = make_task(&env, &p, "Uno", None);
        let (cli0, _) = fake_cli(&env, "[]", "[]", false);
        create_task_worktree_with_cli(&env.db, &t1.id, None, &cli0).unwrap();

        let ps = r#"{"worktrees":[{"id":"wt_1","path":"/tmp/wt_1","branch":"main2","agents":[{"status":"running"},{"status":"waiting"}]}]}"#;
        let (cli, _) = fake_cli(&env, "[]", ps, false);
        let out = refresh_task_links_with_cli(&env.db, Some(&t1.id), &cli).unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].agent_status, "waiting"); // waiting > running
        assert_eq!(out[0].branch.as_deref(), Some("main2"));
        assert!(out[0].last_activity_at.is_some());

        let ps = r#"[{"id":"wt_1","status":"working"}]"#;
        let (cli, _) = fake_cli(&env, "[]", ps, false);
        assert_eq!(
            refresh_task_links_with_cli(&env.db, None, &cli).unwrap()[0].agent_status,
            "running"
        );

        let ps = r#"[{"id":"wt_1"}]"#;
        let (cli, _) = fake_cli(&env, "[]", ps, false);
        let out = refresh_task_links_with_cli(&env.db, None, &cli).unwrap();
        assert_eq!(out[0].agent_status, "idle");
        assert_eq!(out[0].branch.as_deref(), Some("main2"));

        let ps = r#"[{"id":"wt_1","status":"failed"}]"#;
        let (cli, _) = fake_cli(&env, "[]", ps, false);
        assert_eq!(
            refresh_task_links_with_cli(&env.db, None, &cli).unwrap()[0].agent_status,
            "failed"
        );

        let (cli, _) = fake_cli(&env, "[]", "[]", false);
        let out = refresh_task_links_with_cli(&env.db, None, &cli).unwrap();
        assert_eq!(out[0].agent_status, "unknown");
        assert_eq!(out[0].worktree_id.as_deref(), Some("wt_1"));
        assert_eq!(out[0].branch.as_deref(), Some("main2"));
    }

    #[test]
    #[cfg(unix)]
    fn refresh_without_links_does_not_call_cli() {
        let env = setup();
        let (cli, log) = fake_cli(&env, "[]", "[]", false);
        let out = refresh_task_links_with_cli(&env.db, None, &cli).unwrap();
        assert!(out.is_empty());
        assert!(calls(&log).is_empty());
    }
}
