# Feature Specification: Integración con Orca para Worktrees y Agentes

**Feature Branch**: `004-orca-integration`

**Created**: 2026-12-21

**Status**: Draft

**Input**: User description: "Integrar Mondey-Codefy con el CLI oficial de Orca para registrar/abrir la carpeta de un proyecto, crear o retomar un worktree desde una tarea del calendario, lanzar un agente con el contexto de la tarea y reflejar el estado de Orca en vivo en el calendario y el detalle de la tarea."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Registrar la carpeta local de un proyecto en Orca de forma segura (Priority: P1)

Como usuario que vincula proyectos a carpetas locales, quiero registrar o verificar esa carpeta en Orca desde el detalle de una tarea, usando siempre el CLI oficial con `--json` y sin invocar jamás el binario de lector de pantalla `/usr/bin/orca` en Linux.

**Why this priority**: Sin registrar el proyecto en Orca no se pueden crear worktrees ni lanzar agentes; además la resolución segura del binario es una regla NON-NEGOTIABLE del Principio II.

**Independent Test**: Con un CLI de Orca simulado (`ORCA_CLI_COMMAND`), pulsar "Registrar en Orca" en el detalle de una tarea y comprobar que `repo list --json` y `repo add --path <carpeta> --kind <git|folder> --json` se ejecutan correctamente, se devuelve el estado del repo y que un `ORCA_CLI_COMMAND=/usr/bin/orca` es rechazado.

**Acceptance Scenarios**:

1. **Given** un proyecto con carpeta disponible y un CLI Orca configurado en `ORCA_CLI_COMMAND`, **When** el usuario registra el proyecto, **Then** el backend ejecuta `repo list --json` y, si la ruta no está registrada, `repo add --path <canonicalPath> --kind git|folder --json`, devolviendo `registered: true` y `repoId` si está presente.
2. **Given** `ORCA_CLI_COMMAND=/usr/bin/orca` o ausencia de CLI, **When** se intenta cualquier comando Orca, **Then** el backend responde `ORCA_CLI_NOT_FOUND` con mensaje en español y no ejecuta ningún proceso.
3. **Given** un proyecto con carpeta `not_found` o `access_denied`, **When** se intenta registrar o crear worktree, **Then** se devuelve error controlado sin invocar Orca.

---

### User Story 2 - Crear o retomar un worktree desde una tarea del calendario (Priority: P2)

Como usuario que convierte tareas en trabajo real, quiero crear un worktree de Orca para una tarea (nombrándolo desde su ticket/título y adjuntando una referencia opcional) y persistir el vínculo tarea↔worktree/branch para retomarlo después.

**Why this priority**: Es el puente entre planificación (calendario) y ejecución (código aislado en worktree), y deja trazabilidad persistente en SQLite.

**Independent Test**: Con un CLI Orca simulado que responde JSON a `worktree create --name ... --no-parent --repo ... --json`, solicitar "Crear worktree" desde una tarea y verificar que se guarda `task_orca_links` con `worktreeId`, `worktreePath`, `branch` y que una segunda apertura muestra el vínculo existente para retomarlo.

**Acceptance Scenarios**:

1. **Given** una tarea de un proyecto activo con carpeta disponible, **When** se solicita crear worktree, **Then** el backend registra el repo si hace falta, ejecuta `worktree create --name <slug> --no-parent --repo path:<carpeta> --json` y persiste `task_orca_links` con estado `idle`.
2. **Given** un input con `referenceUrl` http(s) válida, **When** se crea el worktree, **Then** se ejecuta `reference add <url> --worktree <id|path> --json` antes de responder; una URL inválida devuelve `VALIDATION_ERROR` sin crear worktree.
3. **Given** una tarea que ya tiene vínculo, **When** se vuelve a solicitar worktree, **Then** se actualiza el vínculo existente (o se reemplaza su worktree) sin duplicar filas por `task_id` (restricción UNIQUE).

---

### User Story 3 - Lanzar un agente con contexto y ver el estado de Orca en vivo (Priority: P3)

Como usuario que ejecuta tareas con agentes de IA, quiero lanzar `claude`, `codex` u `opencode` en el worktree de la tarea con un prompt que incluya su contexto, y ver en la tarjeta del calendario y en el detalle el estado del worktree/agente actualizado desde Orca.

**Why this priority**: Cierra el ciclo planificación→ejecución→seguimiento en vivo sin salir del calendario y cumple el objetivo de la Fase 4.

**Independent Test**: Con un CLI Orca simulado, pulsar "Trabajar en Orca" en el detalle de una tarea, verificar que se llama `agent launch --agent <id> --worktree <selector> --prompt <contexto> --json`, que la tarea muestra la insignia de estado Orca en el calendario, y que "Actualizar estado" ejecuta `worktree ps --json` y actualiza `agentStatus`/`lastActivityAt`.

**Acceptance Scenarios**:

1. **Given** una tarea sin vínculo Orca, **When** el usuario elige agente y pulsa "Trabajar en Orca", **Then** el backend crea el worktree (historia 2) y luego ejecuta `agent launch --agent <claude|codex|opencode> --worktree <selector> --prompt <brief> --json`, guardando `agentName`, `agentStatus = running` y `terminalHandle` si el CLI lo devuelve.
2. **Given** una tarea ya vinculada, **When** se lanza un agente o se actualiza estado, **Then** se reutiliza el worktree existente y se actualiza el vínculo sin perder el `worktreeId`.
3. **Given** `orca worktree ps --json` reporta agentes trabajando/esperando/terminados/fallidos, **When** se ejecuta la actualización de estado (manual o periódica desde `CalendarWorkspace`), **Then** `task_orca_links.agent_status` se mapea a `running`/`waiting`/`done`/`failed`/`idle`/`unknown`, `TaskDto.orcaLink` se refresca y la tarjeta del calendario muestra la insignia correspondiente.
4. **Given** el CLI Orca falla o devuelve JSON inválido, **When** se ejecuta una acción Orca, **Then** el backend devuelve `ORCA_COMMAND_ERROR` u `ORCA_INVALID_OUTPUT` redactado y el frontend lo muestra en el panel sin perder la tarea local.

### Edge Cases

- `ORCA_CLI_COMMAND` apunta a `/usr/bin/orca`: debe rechazarse explícitamente; en Linux sin variable se busca `orca-ide` en `PATH` o el shim local, nunca `/usr/bin/orca`.
- El proceso Orca devuelve exit code distinto de 0, stdout vacío o JSON no parseable: error controlado con stderr truncado/redactado.
- `worktree ps --json` no incluye el worktree vinculado (p. ej. fue eliminado en Orca): el vínculo pasa a `unknown` conservando la referencia local.
- La tarea o proyecto se elimina: `task_orca_links` se elimina en cascada.
- `referenceUrl` con esquemas no http(s) o intento de inyección por argumentos: se valida y se pasan argumentos como array, nunca por shell.
- Un agente distinto de la lista soportada o prompt con secretos: se valida el whitelist de agentes; el prompt se construye con datos de la tarea, nunca con variables de entorno/secretos.
- Zonas horarias: `last_activity_at`, `created_at` y `updated_at` se guardan en UTC ISO-8601.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: El backend Rust DEBE resolver el binario Orca en este orden: `ORCA_CLI_COMMAND` si está definido y no es `/usr/bin/orca`; si no, `orca-ide` en `PATH`; si no, el shim local de Orca si existe. DEBE rechazar cualquier resolución a `/usr/bin/orca` y devolver `ORCA_CLI_NOT_FOUND` cuando no haya binario válido.
- **FR-002**: Toda invocación al CLI Orca DEBE ejecutarse mediante `std::process::Command` con argumentos en array (sin shell), bandera `--json`, captura de stdout/stderr, validación de exit code y parseo JSON tolerante; cualquier error debe truncarse/redactarse.
- **FR-003**: El backend DEBE exponer `orca_register_project_folder(projectId)`: valida proyecto y carpeta disponible, ejecuta `repo list --json` y si hace falta `repo add --path <canonicalPath> --kind <git|folder> --json`, devolviendo `OrcaProjectLinkDto`.
- **FR-004**: El backend DEBE exponer `orca_create_task_worktree({ taskId, referenceUrl? })`: valida tarea/proyecto/carpeta, registra repo si falta, ejecuta `worktree create --name <slug> --no-parent --repo path:<carpeta> --json`, opcionalmente `reference add <url> --worktree <selector> --json`, y persiste/actualiza `task_orca_links` (1 fila por tarea) con `worktreeId`, `worktreePath`, `branch`, timestamps UTC.
- **FR-005**: El backend DEBE exponer `orca_launch_task_agent({ taskId, agent, prompt? })`, validando `agent ∈ {claude, codex, opencode}`, asegurando el worktree (creándolo si no existe), construyendo un prompt por defecto con el contexto de la tarea (título, ticket, estado, prioridad, fecha/hora, notas, proyecto y carpeta, máx. 4000 caracteres) y ejecutando `agent launch --agent <agent> --worktree <selector> --prompt <prompt> --json`; persiste `agentName`, `agentStatus = running`, `terminalHandle` si existe.
- **FR-006**: El backend DEBE exponer `orca_refresh_task_links({ taskId? })`: ejecuta `worktree ps --json`, empareja worktrees por id o path, mapea el estado de agentes a `idle|running|waiting|done|failed|unknown`, actualiza `branch`/`worktreePath`/`lastActivityAt` y devuelve los vínculos actualizados.
- **FR-007**: `TaskDto` y la UI DEBEN reflejar el vínculo Orca opcional (`orcaLink`) en las lecturas de tareas (`list_tasks`/`get_task` con LEFT JOIN a `task_orca_links`), mostrando en `TaskChip` una insignia de estado Orca y en `TaskDetailDrawer` una sección Orca con estado, worktree/branch/agente, selector de agente y acciones `Registrar en Orca`, `Crear worktree`, `Trabajar en Orca` y `Actualizar estado`.
- **FR-008**: `CalendarWorkspace` DEBE conectar las acciones Orca del drawer, recargar tareas tras cambios de vínculo y refrescar periódicamente el estado (p. ej. cada 15 s) y al montar, sin bloquear la UI ni mostrar errores como banners globales si la actualización pasiva falla.
- **FR-009**: El sistema DEBE mantener `capabilities/default.json` intacto (sin permisos nuevos), `strict: true` sin `any` y mensajes en español; la persistencia Orca reside en SQLite v4 (`task_orca_links` con `ON DELETE CASCADE`).

### Key Entities

- **TaskOrcaLink**: vínculo 1:1 entre una tarea y un worktree/agente de Orca (`id`, `task_id UNIQUE`, `project_id`, `worktree_id`, `worktree_path`, `branch`, `agent_name`, `agent_status`, `terminal_handle`, `last_activity_at`, `created_at`, `updated_at`).
- **OrcaProjectLinkDto**: resultado de registrar/consultar la carpeta de un proyecto en Orca (`projectId`, `projectName`, `canonicalPath`, `folderKind`, `registered`, `repoId`).
- **OrcaCli invocation**: ejecución segura del binario resuelto con comandos `repo list/add`, `worktree create/ps`, `reference add`, `agent launch`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: El 100% de las invocaciones de prueba usan `--json` y pasan argumentos sin shell; una configuración con `/usr/bin/orca` o sin CLI produce `ORCA_CLI_NOT_FOUND` en el 100% de los casos.
- **SC-002**: Crear un worktree desde una tarea con CLI simulado persiste exactamente 1 fila en `task_orca_links` y responde en menos de 2 segundos; lanzar un agente actualiza `agentName`/`agentStatus` en la misma fila.
- **SC-003**: Refrescar estado con `worktree ps --json` mapea correctamente los 6 estados (`idle`, `running`, `waiting`, `done`, `failed`, `unknown`) y se refleja en `TaskDto.orcaLink` y en la insignia de `TaskChip` en el 100% de los casos probados.
- **SC-004**: Ante fallo de CLI/JSON inválido, la UI muestra el error en el panel Orca y la tarea local permanece intacta; 0 secretos en mensajes.
- **SC-005**: Un usuario puede pasar de una tarea programada a un agente lanzado en su worktree en 3 clics o menos desde el calendario (abrir tarea → elegir agente → Trabajar en Orca).

## Assumptions

- Orca está instalado y disponible localmente como CLI (`orca`/`orca-ide`/shim). Para pruebas automatizadas se inyecta un script falso mediante `OrcaCli::with_binary` o `ORCA_CLI_COMMAND`; no se requiere la app Orca real en CI.
- Las respuestas JSON de Orca pueden variar entre versiones; el parser debe aceptar estructuras razonables (claves directas o anidadas como `result.worktree`, `result.repos`, etc.) y documentarse en `contracts/orca-cli.md`.
- La tabla `tasks` y el calendario de la Fase 2 permanecen como fuente local; el vínculo Orca es opcional y nunca bloquea el uso offline.
- Las pruebas UI simulan `orca-ipc.ts` y `tauri.ts`; las pruebas Rust usan scripts falsos ejecutables en directorios temporales.
