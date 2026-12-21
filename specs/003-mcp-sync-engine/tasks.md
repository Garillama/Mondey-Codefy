# Tasks: Motor de Sincronización MCP Bidireccional

**Input**: Design documents from `/specs/003-mcp-sync-engine/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/tauri-ipc.md, quickstart.md

**Tests**: Incluidas pruebas unitarias/integración Rust (`cargo test`) y frontend (`vitest`) conforme al Principio VI.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Ejecutable en paralelo (archivos disjuntos, sin dependencias abiertas)
- **[Story]**: `[US1]`, `[US2]`, `[US3]`
- Cada tarea indica agente asignado y rutas exactas.

---

## Phase 1: Setup & Schemas cerrados

- [ ] T001 [P] [US1] (OpenCode) Create SQLite migration v3 defining `project_sync_bindings` and `sync_runs` with CHECKs and indexes per `data-model.md` in `src-tauri/src/db/migrations/003_create_sync_tables.sql`.
- [ ] T002 [P] [US1] (OpenCode) Add `MCP_CONFIG_ERROR`, `MCP_CONNECTION_ERROR`, `MCP_PROTOCOL_ERROR`, `SYNC_BINDING_NOT_FOUND`, `SYNC_ERROR` to `CommandErrorCode` in `src/types/project.ts`; create `src/types/sync.ts` matching `contracts/tauri-ipc.md`; implement 7 typed wrappers (`listMcpServers`, `checkMcpServer`, `listProjectBindings`, `saveProjectBinding`, `deleteProjectBinding`, `syncProjectTasks`, `listSyncRuns`) in `src/lib/sync-ipc.ts`.
- [ ] T003 [P] [US1] (Claude Sonnet) Add MCP/SYNC error variants/codes and mapping in `src-tauri/src/error.rs`; wire `MIGRATION_003` and `PRAGMA user_version = 3` in `src-tauri/src/db/mod.rs` plus a test verifying v3 tables (adjust existing v2 test expectation to 3).

## Phase 2: Foundational Rust (MCP client, config, redaction, repos, mapper)

- [ ] T004 [P] [US2] (Claude Sonnet) Implement `src-tauri/src/db/sync_repo.rs` with `ProjectSyncBindingRecord`, `SyncRunRecord`, binding CRUD (`upsert_binding`, `find_binding_by_project`, `list_bindings` joining project name, `delete_binding`) and run persistence/queries (`insert_run`, `list_runs` filtering optional project, `update_run_finish`) using `AppError` and UTC timestamps; add a small in-memory repo test. Register `pub mod sync_repo;` in `db/mod.rs` (only that line).
- [ ] T005 [P] [US1] (Claude Sonnet) Implement `src-tauri/src/mcp/mod.rs`, `mcp/config.rs`, `mcp/protocol.rs`: load `MONDEY_MCP_CONFIG_PATH` or `~/.gemini/config/mcp_config.json`, parse `mcpServers` stdio/http configs, build redacted `McpServerSummaryDto` (envKeys only, command/url sanitized), implement `SecretRedactor` collecting sensitive values (token/key/secret/password/authorization/headers) and redacting arbitrary strings; define JSON-RPC 2.0 request/response/error structures and `McpToolSummary`. Include unit tests for config parsing, missing/malformed file, and redaction. Never log/return secret values.
- [ ] T006 [P] [US3] (Claude Sonnet) Implement `src-tauri/src/services/teable_mapper.rs`: constants for Teable field names and status/priority label maps per `data-model.md`; pure functions `record_to_task_fields(value)` (title/ticket/notes/status/priority/scheduled_date normalization, skip invalid/empty title, date parse `YYYY-MM-DD` or ISO prefix) and `task_to_teable_fields(fields)`; include unit tests for all 7 statuses, 4 priorities, `Critica`/`Crítica`, invalid date, missing/empty fields, max lengths. No network/DB.
- [ ] T007 [US1] (Claude Sonnet) Implement `src-tauri/src/mcp/transport.rs` and `mcp/client.rs`, updating `src-tauri/Cargo.toml` with `reqwest` (`default-features = false`, features for blocking/json/rustls) and keeping `Cargo.lock` updated. `StdioTransport` spawns configured command (args array, no shell), writes JSON-RPC lines, reads matching id with timeout/EOF handling and kills child on drop; `HttpTransport` POSTs JSON with headers and Accept JSON/SSE, parses JSON or `data:` SSE lines, timeout. `McpClient` over trait `McpTransport` implements `initialize`, `ping`, `tools_list`, `call_tool` and maps errors (`MCP_CONNECTION_ERROR`, `MCP_PROTOCOL_ERROR`) with `SecretRedactor`. Tests with in-memory MockTransport covering initialize/tools/errors and a stdio test with a small Node fixture script (optional if Node present). Depends on T005.
- [ ] T008 [US3] (Claude Sonnet) Implement `src-tauri/src/services/sync_service.rs` and export `pub mod teable_mapper; pub mod sync_service;` in `services/mod.rs`: `list_mcp_servers`, `check_mcp_server`, `list_project_bindings`, `save_project_binding`, `delete_project_binding`, `sync_project_tasks` (`pull`/`push`/`both`), `list_sync_runs` per `data-model.md` and `contracts/tauri-ipc.md`; use `tasks_repo`, `projects_repo`, `sync_repo`, `McpClient`/transport factory injectable for tests; persist `sync_runs`; redact all errors; tests with MockTransport covering pull create/update/mapping, push create/update/external_id, both order, partial remote failure preserving local, missing binding, archived project, list_runs ordering, secret redaction in persisted summary. Depends on T003, T004, T005, T006, T007.
- [ ] T009 [US1] (Claude Sonnet) Expose the 7 `#[tauri::command]` handlers (`list_mcp_servers`, `check_mcp_server`, `list_project_bindings`, `save_project_binding`, `delete_project_binding`, `sync_project_tasks`, `list_sync_runs`) in `src-tauri/src/commands/sync.rs`, add `pub mod sync;` in `commands/mod.rs`, register all 7 in `lib.rs` preserving existing commands. Depends on T008.

## Phase 3: Frontend UI & Integration

- [ ] T010 [P] [US1] (Codex) Build `src/components/sync/SyncWorkspace.tsx` per contract: props `{ activeProjects: ProjectDto[]; onOpenProjects: () => void }`; load servers/bindings/runs via `sync-ipc`, show server cards (name/transport/envKeys, never values) with `Probar conexión` result, binding creation form for active projects (provider teable/server/optional base/table/view), binding list with `Quitar vínculo`, sync direction buttons `Jalar remoto`/`Enviar local`/`Sincronizar ambos` per bound project, result summary counters/status/errors and recent run history; Spanish empty/error states; no `any`. Depends on T002.
- [ ] T011 [US1] (Codex) Extend `ActiveSection` to `'projects' | 'calendar' | 'sync'` in `src/components/layout/AppShell.tsx` (add nav button `Sincronización` with icon and active styles), wire `src/App.tsx` to render `<SyncWorkspace activeProjects={activeProjects} onOpenProjects={() => setSection('projects')} />` in that section without altering calendar/projects behavior. Depends on T010.
- [ ] T012 [P] [US1] (Codex) Create `src/__tests__/sync-view.test.tsx` integrating `<App />` with mocked `../lib/sync-ipc` and `../lib/tauri` (and `../lib/tasks-ipc` as needed for calendar default): covers navigating to Sincronización, listing servers without secret values, test connection result, creating and deleting a binding, running pull/push/both and rendering summary/history, and error banner without leaked secret. Depends on T011.
- [ ] T013 [US1] (Planner) Run final verification gates (`cargo check`, `cargo test`, `pnpm typecheck`, `pnpm test --run`, `pnpm build`), validate quickstart automated checks and mark T001–T013 `[X]` in `tasks.md`.

## Mapa de orquestación y propiedad de archivos

| Ola | Modo | Agente | Tareas | Archivos exclusivos |
| :--- | :--- | :--- | :--- | :--- |
| **003-A (Setup)** | Paralelo | OpenCode + Claude | T001, T002, T003 | `003_create_sync_tables.sql` \| `project.ts`+`sync.ts`+`sync-ipc.ts` \| `error.rs`+`db/mod.rs` |
| **003-B (Core)** | Paralelo | Claude | T004, T005, T006 | `sync_repo.rs` (+1 línea mod) \| `mcp/{mod,config,protocol}.rs` \| `teable_mapper.rs` |
| **003-C (Transporte)** | Secuencial | Claude | T007 | `mcp/{transport,client}.rs` + `Cargo.toml`/lock |
| **003-D (Servicio)** | Secuencial | Claude | T008 | `sync_service.rs` + `services/mod.rs` |
| **003-E (Comandos)** | Secuencial | Claude | T009 | `commands/sync.rs` + `commands/mod.rs` + `lib.rs` |
| **003-F (UI)** | Paralelo/Seq | Codex | T010 → T011 → T012 | `SyncWorkspace.tsx` → `AppShell.tsx`+`App.tsx` → `sync-view.test.tsx` |
| **003-G (Gate)** | Final | Planner | T013 | Quality Gates + tasks.md |
