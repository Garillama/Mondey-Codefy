# Contract: Orca CLI Wrapper (`src-tauri/src/services/orca_cli.rs`)

## 1. Resolución del binario

Orden obligatorio:

1. `ORCA_CLI_COMMAND` si existe y no está vacío. Si su valor o su ruta resuelta corresponde a `/usr/bin/orca` (o el binario final es ese path), **rechazar** con `AppError::OrcaCliNotFound` (`ORCA_CLI_NOT_FOUND`) y mensaje: `"El binario /usr/bin/orca corresponde al lector de pantalla del sistema y no al CLI de Orca. Configure ORCA_CLI_COMMAND u orca-ide."`.
2. Si no hay variable: buscar `orca-ide` en las entradas de `PATH` (en Linux primero), ignorando cualquier entrada que resuelva a `/usr/bin/orca`.
3. Si no se encuentra: comprobar shim local `~/.config/orca/linux-orca-cli-shim/orca` (si existe y es ejecutable), sin usar `/usr/bin/orca`.
4. Si nada es válido: `AppError::OrcaCliNotFound`.

API para pruebas: `OrcaCli::resolve_from(env_value: Option<&str>, find_on_path: impl Fn(&str) -> Option<PathBuf>)` y `OrcaCli::with_binary(path)`; producción usa `OrcaCli::resolve()`.

## 2. Ejecución

`OrcaCli::run_json(&self, args: &[&str]) -> Result<serde_json::Value, AppError>`:

- Ejecuta `std::process::Command::new(binary).args(args).output()` (sin shells ni concatenación).
- Todo comando incluye `--json` (responsabilidad del servicio; el runner puede no añadirlo si el arg ya está).
- Si `!output.status.success()` → `ORCA_COMMAND_ERROR` con stderr truncado a 500 caracteres y redactado de secretos (usar `SecretRedactor` de 003 si está disponible).
- Si stdout no parsea JSON → `ORCA_INVALID_OUTPUT`.
- Devuelve `serde_json::Value` completo.

## 3. Comandos y parseo esperado

| Operación | Invocación (args exactos) | Extracción tolerante del JSON |
| :--- | :--- | :--- |
| Listar repos | `repo list --json` | Array directo o `{ repos: [...] }` o `{ result: { repos: [...] } }`; path en `path`/`canonicalPath`/`rootPath`/`workspacePath`; id en `id`/`repoId`. |
| Registrar repo | `repo add --path <canonicalPath> --kind git\|folder --json` | id en `id`/`repoId`/`repo.id`/`result.id`/`result.repo.id`; `registered: true` si exit 0. |
| Crear worktree | `worktree create --name <slug> --no-parent --repo path:<canonicalPath> --json` | id en `worktreeId`/`id`/`worktree.id`/`result.worktreeId`/`result.worktree.id`; path en `worktreePath`/`path`/`worktree.path`/`result.worktreePath`/`result.worktree.path`; branch en `branch`/`branchName`/`worktree.branch`/`result.branch`. Al menos id o path debe existir. |
| Adjuntar referencia | `reference add <referenceUrl> --worktree <id:ID\|path:PATH> --json` | Solo si `referenceUrl` empieza con `http://` o `https://`; error de CLI se propaga. |
| Lanzar agente | `agent launch --agent <claude\|codex\|opencode> --worktree <id:ID\|path:PATH> --prompt <prompt> --json` | terminal/sesión en `terminalHandle`/`agentTerminalHandle`/`outcome.handle`/`launch.outcome.handle`/`result.launch.outcome.handle`/`sessionId`; si no existe, `terminalHandle = null` pero éxito. |
| Estado en vivo | `worktree ps --json` | Array o `{ worktrees: [...] }`/`{ rows: [...] }`/`{ workspaces: [...] }`/`{ result: { worktrees: [...] } }`; match por `worktreeId`/`id`/`worktreeId` interno o `worktreePath`/`path`; branch en `branch`/`branchName`; agentes en `agents`/`terminals`/`sessions` (cada uno con `state`/`status`/`agentState`); estado global puede venir en `status`/`state`. |

## 4. Mapeo de estados

Ver `data-model.md` §3. La función pura `map_orca_agent_status(values: &[&str]) -> OrcaAgentStatus` debe:
- Si hay cualquier señal `failed`/`error` → `failed`.
- Si hay `waiting`/`needs-input`/`blocked` → `waiting`.
- Si hay `working`/`running`/`busy`/`active` → `running`.
- Si hay `done`/`completed`/`finished`/`success` → `done`.
- Si hay `idle`/`ready`/`sleeping`/`stopped` → `idle`.
- Sin señales reconocidas → `unknown` (o `idle` si el worktree existe sin agentes).
