# Phase 0 Research: Integración Orca

**Feature**: `004-orca-integration`
**Date**: 2026-12-21

## 1. Resolución segura del binario Orca

- **Decision**: `OrcaCli::resolve()` implementa:
  1. Si `ORCA_CLI_COMMAND` está definido y no vacío: usarlo (si es una ruta o nombre, resolver/u obtenerlo); si el valor o el binario resuelto corresponde a `/usr/bin/orca`, rechazar con `ORCA_CLI_NOT_FOUND` y mensaje explícito (en Linux `/usr/bin/orca` es el lector de pantalla GNOME, nunca la CLI de desarrollo).
  2. Si no está definido: buscar `orca-ide` en las entradas de `PATH`; si no existe, comprobar el shim local `~/.config/orca/linux-orca-cli-shim/orca` (si es ejecutable).
  3. Si no se encuentra ninguno: `ORCA_CLI_NOT_FOUND`.
  Se añade `OrcaCli::resolve_from(env_value, path_lookup)` puro/inyectable y `OrcaCli::with_binary(path)` para pruebas con scripts falsos sin mutar variables de entorno globales.
- **Rationale**: Cumple el Principio II y evita secuestro/confusión con el lector de pantalla del sistema; las pruebas son herméticas.
- **Alternatives considered**: `Command::new("orca")` directo (puede resolver `/usr/bin/orca`), ejecutar vía `sh -c` (inyección y no portable).

## 2. Ejecución y parseo robusto del CLI

- **Decision**: `OrcaCli::run_json(args)` ejecuta `Command::new(binary).args(args).output()` (args array, sin shell), exige exit code 0, parsea `stdout` como `serde_json::Value` y devuelve `ORCA_COMMAND_ERROR` (con stderr truncado a ~500 chars y redactado) o `ORCA_INVALID_OUTPUT`. Los comandos siempre incluyen `--json`.
- **Rationale**: El CLI oficial documenta `--json` en `repo`, `worktree`, `reference` y `agent`; los formatos pueden variar entre versiones, por lo que el parser busca claves directas y anidadas razonables.
- **Alternatives considered**: parseo de salida de texto humano (frágil), llamar a la API interna de Orca (no oficial).

## 3. Persistencia 1:1 tarea↔worktree

- **Decision**: Migración 004 crea `task_orca_links` con `task_id TEXT NOT NULL UNIQUE REFERENCES tasks(id) ON DELETE CASCADE` y `project_id REFERENCES projects(id) ON DELETE CASCADE`. Se expone `TaskDto.orcaLink: Option<TaskOrcaLinkDto>` mediante `LEFT JOIN task_orca_links l ON l.task_id = t.id` en `tasks_repo.rs`. Los estados de agente se normalizan a `idle|running|waiting|done|failed|unknown`.
- **Rationale**: Permite reflejar estado en todas las vistas existentes sin N+1 ni cambios de contrato incompatibles (campo opcional JSON `orcaLink`).
- **Alternatives considered**: tabla N:M (complejidad innecesaria en esta fase), duplicar estado en `tasks` (rompe separación de dominios).

## 4. Comandos Orca y flujo de dominio

- **Decision**:
  - `repo list --json`; si la carpeta no está registrada → `repo add --path <canonicalPath> --kind <git|folder> --json` (`folder` para `standard_folder`, `git` para `git_repo`).
  - `worktree create --name <slug> --no-parent --repo path:<canonicalPath> --json` (slug desde ticket/título, ASCII, único con sufijo corto del id de tarea).
  - `reference add <referenceUrl> --worktree <id:<worktreeId>|path:<worktreePath>> --json` solo si `referenceUrl` http(s) válida.
  - `agent launch --agent <agent> --worktree <id:...|path:...> --prompt <brief> --json`; agentes permitidos `claude`, `codex`, `opencode`.
  - `worktree ps --json` para refrescar estado; matching por `worktreeId` o `path`; mapeo de estados de agentes case-insensitive.
- **Rationale**: Usa exactamente las capacidades oficiales documentadas en `orca --help` y permite que un agente retome un worktree existente.
- **Alternatives considered**: `worktree create --agent --prompt` en un solo paso (dificulta separar creación y lanzamiento y persistir el vínculo antes de lanzar), `terminal send` directo (no soportado por contrato).

## 5. Prompt de contexto y seguridad

- **Decision**: `build_task_prompt(task, project, override)` usa solo datos de la tarea/proyecto (título, ticket, estado legible, prioridad legible, fecha/horario local, notas truncadas, proyecto y carpeta) con instrucciones claras de trabajo; límite ~4000 caracteres. Se pasa como argumento único array a `--prompt` (sin shell). No se incluyen variables de entorno ni tokens.
- **Rationale**: Da contexto útil al agente y respeta el Principio V; evita exponer secretos a procesos/historial.

## 6. UI y pruebas herméticas

- **Decision**: `TaskChip` muestra una insignia compacta `Orca · <estado>` (con `data-orca-status`) cuando `task.orcaLink` existe. `TaskDetailDrawer` añade sección `Orca` con estado/worktree/branch/agente, selector de agente, y botones `Registrar en Orca`, `Crear worktree`, `Trabajar en Orca`, `Actualizar estado`. `CalendarWorkspace` conecta `orca-ipc.ts`, recarga `listTasks(filtroActivo)` tras mutaciones Orca y refresca en montaje + intervalo de 15 s capturando fallos pasivos sin banner. Pruebas Rust ejecutan scripts falsos con `OrcaCli::with_binary`; pruebas UI mockean `../lib/orca-ipc` y `../lib/tauri`.
- **Rationale**: Verificación determinista sin depender de la app Orca real; el polling ligero mantiene el estado “en vivo” sin bloquear.
