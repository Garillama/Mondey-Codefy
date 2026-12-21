//! Envoltorio del CLI de Orca (contrato `specs/004-orca-integration/contracts/orca-cli.md`).
//!
//! Regla crítica: `/usr/bin/orca` es el lector de pantalla de GNOME y jamás se
//! resuelve ni se ejecuta.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;
use serde_json::Value;

use crate::error::AppError;
use crate::mcp::config::SecretRedactor;

const FORBIDDEN_BINARY: &str = "/usr/bin/orca";
const FORBIDDEN_MSG: &str = "El binario /usr/bin/orca corresponde al lector de pantalla del sistema y no al CLI de Orca. Configure ORCA_CLI_COMMAND u orca-ide.";
const NOT_FOUND_MSG: &str =
    "No se encontró el CLI de Orca. Defina ORCA_CLI_COMMAND o instale orca-ide.";
const STDERR_MAX_CHARS: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OrcaAgentStatus {
    Idle,
    Running,
    Waiting,
    Done,
    Failed,
    Unknown,
}

impl OrcaAgentStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Running => "running",
            Self::Waiting => "waiting",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Unknown => "unknown",
        }
    }

    pub fn from_db(s: &str) -> Option<Self> {
        Some(match s {
            "idle" => Self::Idle,
            "running" => Self::Running,
            "waiting" => Self::Waiting,
            "done" => Self::Done,
            "failed" => Self::Failed,
            "unknown" => Self::Unknown,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone)]
pub struct OrcaCli {
    binary: PathBuf,
}

fn is_forbidden(path: &Path) -> bool {
    if path == Path::new(FORBIDDEN_BINARY) {
        return true;
    }
    std::fs::canonicalize(path)
        .map(|p| p == Path::new(FORBIDDEN_BINARY))
        .unwrap_or(false)
}

fn forbidden_err() -> AppError {
    AppError::orca_cli_not_found(FORBIDDEN_MSG)
}

fn find_in_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|c| c.is_file() && !is_forbidden(c))
}

fn home_shim() -> Option<PathBuf> {
    let home = std::env::var("HOME")
        .ok()
        .filter(|h| !h.is_empty())
        .or_else(|| std::env::var("USERPROFILE").ok().filter(|h| !h.is_empty()))?;
    Some(
        PathBuf::from(home)
            .join(".config")
            .join("orca")
            .join("linux-orca-cli-shim")
            .join("orca"),
    )
}

/// Resuelve el binario de Orca en producción (env real, PATH real y shim en HOME).
pub fn resolve_orca_binary() -> Result<OrcaCli, AppError> {
    let env = std::env::var("ORCA_CLI_COMMAND").ok();
    let shim = home_shim();
    OrcaCli::resolve_from_with_shim(env.as_deref(), find_in_path, shim.as_deref())
}

impl OrcaCli {
    /// Resolución sin shim (sin leer env global); útil para tests.
    pub fn resolve_from(
        env_value: Option<&str>,
        find_on_path: impl Fn(&str) -> Option<PathBuf>,
    ) -> Result<Self, AppError> {
        Self::resolve_from_with_shim(env_value, find_on_path, None)
    }

    pub fn resolve_from_with_shim(
        env_value: Option<&str>,
        find_on_path: impl Fn(&str) -> Option<PathBuf>,
        shim_path: Option<&Path>,
    ) -> Result<Self, AppError> {
        if let Some(raw) = env_value.map(str::trim).filter(|v| !v.is_empty()) {
            let p = Path::new(raw);
            let has_sep = raw.contains('/') || raw.contains(std::path::MAIN_SEPARATOR);
            let candidate = if has_sep || p.is_file() {
                p.to_path_buf()
            } else {
                find_on_path(raw).ok_or_else(|| {
                    AppError::orca_cli_not_found(format!(
                        "No se encontró el comando '{raw}' definido en ORCA_CLI_COMMAND."
                    ))
                })?
            };
            if is_forbidden(&candidate) {
                return Err(forbidden_err());
            }
            return Ok(Self { binary: candidate });
        }
        if let Some(found) = find_on_path("orca-ide") {
            if !is_forbidden(&found) {
                return Ok(Self { binary: found });
            }
        }
        if let Some(shim) = shim_path {
            if shim.is_file() && !is_forbidden(shim) {
                return Ok(Self {
                    binary: shim.to_path_buf(),
                });
            }
        }
        Err(AppError::orca_cli_not_found(NOT_FOUND_MSG))
    }

    /// Para tests con scripts falsos. `run_json` rechaza `/usr/bin/orca`.
    pub fn with_binary(path: impl Into<PathBuf>) -> Self {
        Self {
            binary: path.into(),
        }
    }

    pub fn binary(&self) -> &Path {
        &self.binary
    }

    /// Ejecuta el CLI (sin shell) y devuelve el JSON de stdout.
    pub fn run_json(&self, args: &[&str]) -> Result<Value, AppError> {
        if is_forbidden(&self.binary) {
            return Err(forbidden_err());
        }
        let output = Command::new(&self.binary)
            .args(args)
            .output()
            .map_err(|e| {
                if e.kind() == std::io::ErrorKind::NotFound {
                    AppError::orca_cli_not_found(format!(
                        "No se pudo ejecutar el CLI de Orca: {}",
                        self.binary.display()
                    ))
                } else {
                    AppError::orca_command_error(format!("No se pudo ejecutar el CLI de Orca: {e}"))
                }
            })?;
        let redactor = SecretRedactor::default();
        if !output.status.success() {
            let code = output
                .status
                .code()
                .map(|c| c.to_string())
                .unwrap_or_else(|| "señal".to_string());
            let stderr = truncate_chars(&String::from_utf8_lossy(&output.stderr), STDERR_MAX_CHARS);
            return Err(AppError::orca_command_error(format!(
                "El CLI de Orca terminó con código {code}: {}",
                redactor.redact(stderr.trim())
            )));
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        serde_json::from_str::<Value>(stdout.trim())
            .map_err(|_| AppError::orca_invalid_output("El CLI de Orca no devolvió JSON válido."))
    }
}

fn truncate_chars(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

// ---------------------------------------------------------------------------
// Parsers tolerantes
// ---------------------------------------------------------------------------

fn str_at(v: &Value, path: &str) -> Option<String> {
    let mut cur = v;
    for part in path.split('.') {
        cur = cur.get(part)?;
    }
    cur.as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn first_str(v: &Value, paths: &[&str]) -> Option<String> {
    paths.iter().find_map(|p| str_at(v, p))
}

fn norm_path(p: &str) -> &str {
    let t = p.trim();
    if t.len() > 1 {
        t.trim_end_matches('/')
    } else {
        t
    }
}

/// Elementos candidatos: array directo o bajo `keys` (recursivo en `result`/`data`).
fn collect_entries<'a>(value: &'a Value, keys: &[&str], out: &mut Vec<&'a Value>) {
    match value {
        Value::Array(arr) => out.extend(arr.iter()),
        Value::Object(map) => {
            for k in keys {
                if let Some(inner) = map.get(*k) {
                    collect_entries(inner, keys, out);
                }
            }
        }
        _ => {}
    }
}

const REPO_PATH_KEYS: [&str; 5] = [
    "path",
    "canonicalPath",
    "rootPath",
    "workspacePath",
    "repoPath",
];

/// Busca un repo registrado cuya ruta coincida con `canonical_path` y devuelve su id.
pub fn find_repo_registration(value: &Value, canonical_path: &str) -> Option<String> {
    let target = norm_path(canonical_path);
    let mut entries = Vec::new();
    collect_entries(value, &["repos", "result", "data"], &mut entries);
    entries.into_iter().find_map(|e| {
        let matches = REPO_PATH_KEYS
            .iter()
            .filter_map(|k| str_at(e, k))
            .any(|p| norm_path(&p) == target);
        if matches {
            first_str(e, &["id", "repoId", "repo.id"])
        } else {
            None
        }
    })
}

/// Extrae el id de repo de la respuesta de `repo add`.
pub fn parse_repo_id(value: &Value) -> Option<String> {
    first_str(
        value,
        &[
            "id",
            "repoId",
            "repo.id",
            "result.id",
            "result.repo.id",
            "result.repoId",
        ],
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatedWorktree {
    pub worktree_id: Option<String>,
    pub path: Option<String>,
    pub branch: Option<String>,
}

/// Extrae id/path/branch de `worktree create`; `Some` solo si hay id o path.
pub fn parse_worktree_created(value: &Value) -> Option<CreatedWorktree> {
    let worktree_id = first_str(
        value,
        &[
            "worktreeId",
            "id",
            "worktree.id",
            "result.worktreeId",
            "result.worktree.id",
            "result.id",
        ],
    );
    let path = first_str(
        value,
        &[
            "worktreePath",
            "path",
            "worktree.path",
            "result.worktreePath",
            "result.worktree.path",
            "result.path",
        ],
    );
    let branch = first_str(
        value,
        &[
            "branch",
            "branchName",
            "worktree.branch",
            "result.branch",
            "result.worktree.branch",
        ],
    );
    if worktree_id.is_none() && path.is_none() {
        return None;
    }
    Some(CreatedWorktree {
        worktree_id,
        path,
        branch,
    })
}

/// Extrae el handle de terminal/sesión de `agent launch`.
pub fn parse_terminal_handle(value: &Value) -> Option<String> {
    first_str(
        value,
        &[
            "terminalHandle",
            "agentTerminalHandle",
            "outcome.handle",
            "launch.outcome.handle",
            "result.launch.outcome.handle",
            "result.terminalHandle",
            "sessionId",
            "orcaSessionId",
        ],
    )
}

/// Busca en la salida de `worktree ps` la entrada por id o por path.
pub fn find_worktree_entry<'a>(
    value: &'a Value,
    worktree_id: Option<&str>,
    path: Option<&str>,
) -> Option<&'a Value> {
    let mut entries = Vec::new();
    collect_entries(
        value,
        &["worktrees", "rows", "workspaces", "result", "data"],
        &mut entries,
    );
    let wid = worktree_id.map(str::trim).filter(|s| !s.is_empty());
    let wpath = path.map(norm_path).filter(|s| !s.is_empty());
    entries.into_iter().find(|e| {
        let id_ok = wid.is_some_and(|w| {
            ["worktreeId", "id", "worktree.id"]
                .iter()
                .filter_map(|k| str_at(e, k))
                .any(|x| x == w)
        });
        let path_ok = wpath.is_some_and(|w| {
            ["worktreePath", "path", "worktree.path"]
                .iter()
                .filter_map(|k| str_at(e, k))
                .any(|x| norm_path(&x) == w)
        });
        id_ok || path_ok
    })
}

pub fn extract_entry_branch(entry: &Value) -> Option<String> {
    first_str(entry, &["branch", "branchName", "worktree.branch"])
}

pub fn extract_entry_path(entry: &Value) -> Option<String> {
    first_str(entry, &["worktreePath", "path", "worktree.path"])
}

pub fn extract_entry_id(entry: &Value) -> Option<String> {
    first_str(entry, &["worktreeId", "id", "worktree.id"])
}

fn worktree_from_entry(entry: &Value) -> Option<CreatedWorktree> {
    let created = CreatedWorktree {
        worktree_id: extract_entry_id(entry),
        path: extract_entry_path(entry),
        branch: extract_entry_branch(entry),
    };
    if created.worktree_id.is_none() && created.path.is_none() {
        return None;
    }
    Some(created)
}

/// Convierte una entrada de `worktree ps` ya localizada en los datos del worktree.
pub fn created_worktree_from_entry(entry: &Value) -> Option<CreatedWorktree> {
    worktree_from_entry(entry)
}

fn entry_matches_task_name(entry: &Value, slug: &str) -> bool {
    let wanted = slug.trim();
    if wanted.is_empty() {
        return false;
    }
    let mut candidates: Vec<String> = Vec::new();
    for path in [
        "displayName",
        "name",
        "worktree.displayName",
        "worktree.name",
        "branch",
        "branchName",
        "worktree.branch",
    ] {
        if let Some(value) = str_at(entry, path) {
            candidates.push(value);
        }
    }
    if let Some(worktree_path) = extract_entry_path(entry) {
        if let Some(name) = Path::new(&worktree_path)
            .file_name()
            .and_then(|n| n.to_str())
        {
            candidates.push(name.to_string());
        }
    }
    candidates.iter().any(|candidate| {
        let value = candidate.trim();
        if value.eq_ignore_ascii_case(wanted) {
            return true;
        }
        let short_branch = value.rsplit('/').next().unwrap_or(value);
        short_branch.eq_ignore_ascii_case(wanted)
    })
}

/// Busca en `worktree ps --json` un worktree ya existente para la tarea.
/// Coincide por nombre visible, rama (último segmento) o nombre de carpeta y,
/// cuando hay datos del repo, exige que pertenezca al proyecto indicado.
pub fn find_existing_task_worktree(
    value: &Value,
    repo_id: Option<&str>,
    canonical_path: &str,
    slug: &str,
) -> Option<CreatedWorktree> {
    let mut entries = Vec::new();
    collect_entries(
        value,
        &["worktrees", "rows", "workspaces", "result", "data"],
        &mut entries,
    );
    let target_repo = repo_id.map(str::trim).filter(|s| !s.is_empty());
    let target_path = norm_path(canonical_path);
    entries.into_iter().find_map(|entry| {
        let entry_repo = first_str(entry, &["repoId", "repo.id"]);
        let entry_path = extract_entry_path(entry);
        let repo_matches = match (target_repo, entry_repo.as_deref()) {
            (Some(expected), Some(actual)) => expected == actual,
            _ => {
                let same_root = entry_path
                    .as_deref()
                    .map(|p| norm_path(p) == target_path)
                    .unwrap_or(false);
                same_root || target_repo.is_none() || entry_repo.is_none()
            }
        };
        if !repo_matches || !entry_matches_task_name(entry, slug) {
            return None;
        }
        worktree_from_entry(entry)
    })
}

/// Recopila señales de estado de la entrada y de sus agentes/terminales/sesiones.
pub fn collect_status_signals(entry: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for k in ["status", "state", "agentStatus", "agent_state"] {
        if let Some(s) = str_at(entry, k) {
            out.push(s);
        }
    }
    for list in ["agents", "terminals", "sessions"] {
        let Some(Value::Array(items)) = entry.get(list) else {
            continue;
        };
        for item in items {
            match item {
                Value::String(s) if !s.trim().is_empty() => out.push(s.trim().to_string()),
                Value::Object(_) => {
                    for k in ["status", "state", "agentState", "activity"] {
                        if let Some(s) = str_at(item, k) {
                            out.push(s);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    out
}

fn classify(signal: &str) -> Option<OrcaAgentStatus> {
    let s = signal.trim().to_lowercase().replace('_', "-");
    Some(match s.as_str() {
        "failed" | "error" | "crashed" => OrcaAgentStatus::Failed,
        "waiting" | "needs-input" | "waiting-for-input" | "blocked" => OrcaAgentStatus::Waiting,
        "working" | "running" | "busy" | "active" | "in-progress" => OrcaAgentStatus::Running,
        "done" | "completed" | "finished" | "success" | "succeeded" | "exited" => {
            OrcaAgentStatus::Done
        }
        "idle" | "ready" | "sleeping" | "asleep" | "stopped" => OrcaAgentStatus::Idle,
        _ => return None,
    })
}

/// Prioridad: failed > waiting > running > done > idle. Sin señales reconocidas
/// (incluida la lista vacía) devuelve `Unknown`; ver `map_orca_agent_status_or_idle`.
pub fn map_orca_agent_status(signals: &[&str]) -> OrcaAgentStatus {
    use OrcaAgentStatus::*;
    let found: Vec<_> = signals.iter().filter_map(|s| classify(s)).collect();
    [Failed, Waiting, Running, Done, Idle]
        .into_iter()
        .find(|p| found.contains(p))
        .unwrap_or(Unknown)
}

/// Como `map_orca_agent_status`, pero un worktree existente sin ninguna señal es `Idle`.
pub fn map_orca_agent_status_or_idle(signals: &[&str]) -> OrcaAgentStatus {
    if signals.is_empty() {
        OrcaAgentStatus::Idle
    } else {
        map_orca_agent_status(signals)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::io::Write;

    fn none(_: &str) -> Option<PathBuf> {
        None
    }

    #[test]
    fn rejects_system_orca_in_env() {
        let r = OrcaCli::resolve_from(Some("/usr/bin/orca"), none);
        assert!(matches!(r, Err(AppError::OrcaCliNotFound(_))));
    }

    #[test]
    fn env_path_is_used() {
        let cli = OrcaCli::resolve_from(Some("/tmp/fake"), none).unwrap();
        assert_eq!(cli.binary(), Path::new("/tmp/fake"));
    }

    #[test]
    fn env_name_uses_path_callback() {
        let cli = OrcaCli::resolve_from(Some("orca-ide"), |n| {
            assert_eq!(n, "orca-ide");
            Some(PathBuf::from("/opt/bin/orca-ide"))
        })
        .unwrap();
        assert_eq!(cli.binary(), Path::new("/opt/bin/orca-ide"));
        assert!(OrcaCli::resolve_from(Some("nope"), none).is_err());
    }

    #[test]
    fn env_name_resolving_to_system_orca_is_rejected() {
        let r = OrcaCli::resolve_from(Some("orca"), |_| Some(PathBuf::from("/usr/bin/orca")));
        assert!(matches!(r, Err(AppError::OrcaCliNotFound(_))));
    }

    #[test]
    fn no_env_nothing_found() {
        assert!(matches!(
            OrcaCli::resolve_from_with_shim(None, none, None),
            Err(AppError::OrcaCliNotFound(_))
        ));
        assert!(OrcaCli::resolve_from(Some("   "), none).is_err());
    }

    #[test]
    fn no_env_finds_orca_ide() {
        let cli = OrcaCli::resolve_from(None, |n| {
            (n == "orca-ide").then(|| PathBuf::from("/opt/orca-ide"))
        })
        .unwrap();
        assert_eq!(cli.binary(), Path::new("/opt/orca-ide"));
    }

    #[test]
    fn orca_ide_resolving_to_system_orca_is_rejected() {
        let r = OrcaCli::resolve_from(None, |_| Some(PathBuf::from("/usr/bin/orca")));
        assert!(r.is_err());
    }

    #[test]
    fn shim_is_used_when_file_exists() {
        let dir = tempfile::tempdir().unwrap();
        let shim = dir.path().join("orca");
        std::fs::write(&shim, "#!/bin/sh\n").unwrap();
        let cli = OrcaCli::resolve_from_with_shim(None, none, Some(&shim)).unwrap();
        assert_eq!(cli.binary(), shim.as_path());
        let missing = dir.path().join("missing");
        assert!(OrcaCli::resolve_from_with_shim(None, none, Some(&missing)).is_err());
    }

    #[test]
    fn run_json_rejects_system_orca_without_executing() {
        let r = OrcaCli::with_binary("/usr/bin/orca").run_json(&["repo", "list"]);
        assert!(matches!(r, Err(AppError::OrcaCliNotFound(_))));
    }

    #[cfg(unix)]
    fn script(dir: &Path, name: &str, body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let p = dir.join(name);
        let mut f = std::fs::File::create(&p).unwrap();
        writeln!(f, "#!/bin/sh\n{body}").unwrap();
        f.sync_all().unwrap();
        drop(f);
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        p
    }

    #[cfg(unix)]
    #[test]
    fn run_json_success_and_failures() {
        let dir = tempfile::tempdir().unwrap();
        let ok = script(dir.path(), "ok.sh", r#"echo '{"args":"'"$*"'"}'"#);
        let v = OrcaCli::with_binary(ok)
            .run_json(&["repo", "list", "--json"])
            .unwrap();
        assert_eq!(v["args"], "repo list --json");

        let long = "x".repeat(900);
        let fail = script(
            dir.path(),
            "fail.sh",
            &format!("echo '{long}' >&2\necho 'Bearer abc123' >&2\nexit 3"),
        );
        match OrcaCli::with_binary(fail).run_json(&[]) {
            Err(AppError::OrcaCommandError(m)) => {
                assert!(m.contains('3'));
                assert!(m.chars().count() < 600, "len {}", m.chars().count());
            }
            other => panic!("inesperado: {other:?}"),
        }

        let secret = script(dir.path(), "secret.sh", "echo 'Bearer abc123' >&2\nexit 1");
        match OrcaCli::with_binary(secret).run_json(&[]) {
            Err(AppError::OrcaCommandError(m)) => assert!(!m.contains("abc123")),
            other => panic!("inesperado: {other:?}"),
        }

        let bad = script(dir.path(), "bad.sh", "echo 'no es json'");
        assert!(matches!(
            OrcaCli::with_binary(bad).run_json(&[]),
            Err(AppError::OrcaInvalidOutput(_))
        ));

        let missing = dir.path().join("inexistente");
        assert!(matches!(
            OrcaCli::with_binary(missing).run_json(&[]),
            Err(AppError::OrcaCliNotFound(_))
        ));
    }

    #[test]
    fn repo_parsers() {
        let list = json!({"result": {"repos": [
            {"id": "r1", "path": "/a/b/"}, {"repoId": "r2", "rootPath": "/c"}
        ]}});
        assert_eq!(find_repo_registration(&list, "/a/b").as_deref(), Some("r1"));
        assert_eq!(find_repo_registration(&list, "/c/").as_deref(), Some("r2"));
        assert_eq!(find_repo_registration(&list, "/zzz"), None);
        let direct = json!([{"canonicalPath": "/x", "id": "r9"}]);
        assert_eq!(find_repo_registration(&direct, "/x").as_deref(), Some("r9"));

        assert_eq!(parse_repo_id(&json!({"id": "a"})).as_deref(), Some("a"));
        assert_eq!(
            parse_repo_id(&json!({"repo": {"id": "b"}})).as_deref(),
            Some("b")
        );
        assert_eq!(
            parse_repo_id(&json!({"result": {"repo": {"id": "c"}}})).as_deref(),
            Some("c")
        );
        assert_eq!(
            parse_repo_id(&json!({"result": {"repoId": "d"}})).as_deref(),
            Some("d")
        );
        assert_eq!(parse_repo_id(&json!({"id": "  "})), None);
    }

    #[test]
    fn worktree_created_shapes() {
        let a = parse_worktree_created(
            &json!({"worktreeId": "w1", "worktreePath": "/p", "branch": "b"}),
        )
        .unwrap();
        assert_eq!(a.worktree_id.as_deref(), Some("w1"));
        assert_eq!(a.path.as_deref(), Some("/p"));
        assert_eq!(a.branch.as_deref(), Some("b"));
        let b = parse_worktree_created(
            &json!({"result": {"worktree": {"id": "w2", "path": "/q", "branch": "x"}}}),
        )
        .unwrap();
        assert_eq!(b.worktree_id.as_deref(), Some("w2"));
        assert_eq!(b.branch.as_deref(), Some("x"));
        let c = parse_worktree_created(&json!({"path": "/only"})).unwrap();
        assert_eq!(c.worktree_id, None);
        assert!(parse_worktree_created(&json!({"branch": "b"})).is_none());
    }

    #[test]
    fn terminal_handle_shapes() {
        assert_eq!(
            parse_terminal_handle(&json!({"terminalHandle": "t"})).as_deref(),
            Some("t")
        );
        assert_eq!(
            parse_terminal_handle(&json!({"result": {"launch": {"outcome": {"handle": "h"}}}}))
                .as_deref(),
            Some("h")
        );
        assert_eq!(
            parse_terminal_handle(&json!({"sessionId": "s"})).as_deref(),
            Some("s")
        );
        assert_eq!(parse_terminal_handle(&json!({"ok": true})), None);
    }

    #[test]
    fn worktree_entry_lookup_and_extraction() {
        let ps = json!({"worktrees": [
            {"worktreeId": "w1", "path": "/a", "branch": "main"},
            {"id": "w2", "worktreePath": "/b/", "branchName": "feat", "agents": [{"state": "working"}]}
        ]});
        let e = find_worktree_entry(&ps, Some("w1"), None).unwrap();
        assert_eq!(extract_entry_branch(e).as_deref(), Some("main"));
        assert_eq!(extract_entry_path(e).as_deref(), Some("/a"));
        assert_eq!(extract_entry_id(e).as_deref(), Some("w1"));
        let e2 = find_worktree_entry(&ps, None, Some("/b")).unwrap();
        assert_eq!(extract_entry_id(e2).as_deref(), Some("w2"));
        assert_eq!(extract_entry_branch(e2).as_deref(), Some("feat"));
        assert!(find_worktree_entry(&ps, Some("zz"), Some("/zz")).is_none());
        let arr = json!([{"id": "w3"}]);
        assert!(find_worktree_entry(&arr, Some("w3"), None).is_some());
        let nested = json!({"result": {"rows": [{"id": "w4"}]}});
        assert!(find_worktree_entry(&nested, Some("w4"), None).is_some());
    }

    #[test]
    fn status_signals_collected() {
        let e = json!({"status": "ready", "agents": [{"state": "working"}, "waiting"],
            "terminals": [{"activity": "busy"}], "sessions": [{"agentState": "done"}]});
        let s = collect_status_signals(&e);
        assert_eq!(s, vec!["ready", "working", "waiting", "busy", "done"]);
    }

    #[test]
    fn status_mapping_and_priority() {
        use OrcaAgentStatus::*;
        assert_eq!(map_orca_agent_status(&["Crashed"]), Failed);
        assert_eq!(map_orca_agent_status(&["needs_input"]), Waiting);
        assert_eq!(map_orca_agent_status(&[" Working "]), Running);
        assert_eq!(map_orca_agent_status(&["completed"]), Done);
        assert_eq!(map_orca_agent_status(&["sleeping"]), Idle);
        assert_eq!(map_orca_agent_status(&["???"]), Unknown);
        assert_eq!(map_orca_agent_status(&[]), Unknown);
        assert_eq!(
            map_orca_agent_status(&["idle", "done", "running", "waiting", "failed"]),
            Failed
        );
        assert_eq!(
            map_orca_agent_status(&["idle", "done", "running", "blocked"]),
            Waiting
        );
        assert_eq!(map_orca_agent_status(&["idle", "done", "busy"]), Running);
        assert_eq!(map_orca_agent_status(&["idle", "finished"]), Done);
        assert_eq!(map_orca_agent_status_or_idle(&[]), Idle);
        assert_eq!(map_orca_agent_status_or_idle(&["???"]), Unknown);
    }

    #[test]
    fn status_str_roundtrip() {
        use OrcaAgentStatus::*;
        for s in [Idle, Running, Waiting, Done, Failed, Unknown] {
            assert_eq!(OrcaAgentStatus::from_db(s.as_str()), Some(s));
        }
        assert_eq!(OrcaAgentStatus::from_db("x"), None);
    }
}
