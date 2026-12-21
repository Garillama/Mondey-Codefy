# Tasks: Integración con Orca para Worktrees y Agentes

**Input**: Design documents from `/specs/004-orca-integration/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/tauri-ipc.md, contracts/orca-cli.md, quickstart.md

**Tests**: Incluidas pruebas Rust (`cargo test`) y frontend (`vitest`) conforme al Principio VI.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Ejecutable en paralelo (archivos disjuntos)
- **[Story]**: `[US1]`, `[US2]`, `[US3]`
- Agente y rutas exactas indicadas por tarea.

---

## Phase 1: Setup & Schemas cerrados

- [X] T001 [P] [US1] (OpenCode) Create SQLite migration v4 defining `task_orca_links` with CHECKs, UNIQUE task_id, cascades and index per `data-model.md` in `src-tauri/src/db/migrations/004_create_orca_links.sql`.
- [X] T002 [P] [US1] (OpenCode) Add `ORCA_CLI_NOT_FOUND`, `ORCA_COMMAND_ERROR`, `ORCA_INVALID_OUTPUT`, `ORCA_TASK_LINK_NOT_FOUND` to `CommandErrorCode` in `src/types/project.ts`; add optional `orcaLink?: TaskOrcaLinkDto | null` to `TaskDto` in `src/types/task.ts`; create `src/types/orca.ts` matching `contracts/tauri-ipc.md`; implement 4 wrappers (`registerProjectFolderInOrca`, `createTaskWorktree`, `launchTaskAgent`, `refreshTaskOrcaLinks`) in `src/lib/orca-ipc.ts`.
- [X] T003 [P] [US1] (Claude Sonnet) Add ORCA error variants/codes and mapping in `src-tauri/src/error.rs`; wire `MIGRATION_004` (`PRAGMA user_version = 4`) and `pub mod orca_repo;` in `src-tauri/src/db/mod.rs` with migration test verifying v4 table; update prior migration test expectation to 4.

## Phase 2: Foundational Rust (repo, CLI seguro, join TaskDto, servicio)

- [X] T004 [P] [US2] (Claude Sonnet) Implement `src-tauri/src/db/orca_repo.rs`: `TaskOrcaLinkDto`/`TaskOrcaLinkRecord`, `upsert_link`, `find_by_task`, `list_links(task_id: Option<&str>)`, `update_refresh(...)` and tests in-memory (CRUD, unique task, cascade on task/project delete). Depends on T003.
- [X] T005 [P] [US1] (Claude Sonnet) Implement `src-tauri/src/services/orca_cli.rs`: safe binary resolution (reject `/usr/bin/orca`, `ORCA_CLI_COMMAND`, `orca-ide` PATH, shim fallback, injectable `resolve_from`/`with_binary`), `run_json` with `Command` args array and error truncation/redaction, flexible JSON extraction helpers and `map_orca_agent_status`; unit tests for resolution (including rejecting `/usr/bin/orca`), exit code/JSON errors, and the 6 statuses. Export module in `src-tauri/src/services/mod.rs` (`pub mod orca_cli;` only). Depends on T003.
- [X] T006 [US3] (Claude Sonnet) Update `src-tauri/src/db/tasks_repo.rs` to LEFT JOIN `task_orca_links` and add `pub orca_link: Option<TaskOrcaLinkDto>` to `TaskDto` (mapping null when absent) while preserving all existing filters/order and tests. Depends on T004.
- [X] T007 [US2] (Claude Sonnet) Implement `src-tauri/src/services/orca_service.rs` and export it in `services/mod.rs` (`pub mod orca_service;`): `register_project_folder`, `create_task_worktree`, `launch_task_agent`, `refresh_task_links` with `OrcaCli` injectable (e.g. `*_with_cli` helpers), task/project validation, slug generation, prompt context builder, link persistence, and tests using executable fake scripts in `tempfile::tempdir` covering register/reuse, create worktree + reference + persistence, launch agent context + whitelist + ensures worktree, refresh status mapping/missing worktree -> unknown, archived/missing folder errors, no nested mutex deadlocks, no secret in prompt/errors. Depends on T004, T005, T006.
- [X] T008 [US1] (Claude Sonnet) Expose the 4 `#[tauri::command]` handlers (`orca_register_project_folder`, `orca_create_task_worktree`, `orca_launch_task_agent`, `orca_refresh_task_links`) in `src-tauri/src/commands/orca.rs`, add `pub mod orca;` to `src-tauri/src/commands/mod.rs`, register all 4 in `src-tauri/src/lib.rs` preserving existing commands. Depends on T007.

## Phase 3: Frontend UI & Integration

- [X] T009 [P] [US3] (Codex) Update `src/components/calendar/TaskChip.tsx` to render a compact Orca badge when `task.orcaLink` exists: label `Orca · ${ORCA_AGENT_STATUS_LABELS[status]}` (from `src/types/orca.ts`), `data-orca-status={status}`, tooltip with worktree/branch/agent; preserve existing props and behavior. Depends on T002.
- [X] T010 [P] [US3] (Codex) Extend `src/components/calendar/TaskDetailDrawer.tsx` with optional props `onRegisterInOrca?: (projectId: string) => Promise<void>`, `onCreateWorktree?: (taskId: string) => Promise<void>`, `onLaunchAgent?: (taskId: string, agent: OrcaAgentId) => Promise<void>`, `onRefreshOrcaLinks?: () => Promise<void>` and render an **Orca** section: shows current link status/worktree path/branch/agent or "Sin worktree vinculado"; agent selector from `ORCA_AGENT_OPTIONS`; buttons `Registrar en Orca`, `Crear worktree`, `Trabajar en Orca` (label changes to `Retomar en Orca` when link exists), `Actualizar estado`; loading states and errors via `parseCommandError`; action success notice; preserve all existing editing/status/folder/delete behavior and unclosed drawer after delete parent flow. Depends on T002.
- [X] T011 [US3] (Claude Sonnet) Wire Orca actions in `src/components/calendar/CalendarWorkspace.tsx`: import `registerProjectFolderInOrca`, `createTaskWorktree`, `launchTaskAgent`, `refreshTaskOrcaLinks` from `../../lib/orca-ipc`; handlers call IPC, reload `listTasks(buildListFilter(filters))` after successful mutations, pass callbacks to `TaskDetailDrawer`; on mount after tasks load and every 15 s (with cleanup) invoke `refreshTaskOrcaLinks({})` then reload tasks only if links refreshed (swallow passive errors without banner); keep existing creation/schedule/filter/drawer logic intact. If necessary, update only mock blocks of existing `src/__tests__/calendar-view.test.tsx` and `src/__tests__/projects-view.test.tsx` to mock `../lib/orca-ipc` without altering assertions. Depends on T008, T010.
- [X] T012 [P] [US3] (Codex) Create `src/__tests__/orca-integration.test.tsx` integrating `<App />` with mocked `../lib/orca-ipc`, `../lib/tasks-ipc`, `../lib/tauri` and project data (`TaskDto` with/without `orcaLink`): covers Orca badge in calendar from `orcaLink`, opening drawer, `Registrar en Orca` calling `registerProjectFolderInOrca(projectId)`, `Crear worktree` calling `createTaskWorktree`, selecting agent + `Trabajar en Orca` calling `launchTaskAgent(taskId, agent)`, `Actualizar estado` calling `refreshTaskOrcaLinks`, error message shown in drawer (no secret leak), and tasks reloaded after action. Depends on T011.
- [X] T013 [US3] (Planner) Run final gates (`cargo check`, `cargo test`, `pnpm typecheck`, `pnpm test --run`, `pnpm build`), verify `capabilities/default.json` unchanged and no `/usr/bin/orca` invocation in code, mark T001–T013 `[X]` in `tasks.md`.

## Mapa de orquestación y propiedad de archivos

| Ola | Modo | Agente | Tareas | Archivos exclusivos |
| :--- | :--- | :--- | :--- | :--- |
| **004-A (Setup)** | Paralelo | OpenCode + Claude | T001, T002, T003 | `004_create_orca_links.sql` \| `project.ts`+`task.ts`+`orca.ts`+`orca-ipc.ts` \| `error.rs`+`db/mod.rs` |
| **004-B (Core)** | Paralelo | Claude | T004, T005 | `orca_repo.rs` \| `orca_cli.rs` + 1 línea mod |
| **004-C (Join)** | Secuencial | Claude | T006 | `tasks_repo.rs` |
| **004-D (Service)** | Secuencial | Claude | T007 | `orca_service.rs` + línea mod |
| **004-E (Commands)** | Secuencial | Claude | T008 | `commands/orca.rs` + `commands/mod.rs` + `lib.rs` |
| **004-F (UI)** | Paralelo/Seq | Codex/Claude | T009, T010 → T011 → T012 | `TaskChip.tsx` \| `TaskDetailDrawer.tsx` → `CalendarWorkspace.tsx` (+ mocks) → `orca-integration.test.tsx` |
| **004-G (Gate)** | Final | Planner | T013 | Quality Gates + tasks.md |
