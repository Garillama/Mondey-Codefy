# Tasks: Gestión de Proyectos y Vínculo con Carpetas Locales

**Input**: Design documents from `/specs/001-projects-and-folders/`

**Prerequisites**: [plan.md](./plan.md) (required), [spec.md](./spec.md) (required for user stories), [research.md](./research.md), [data-model.md](./data-model.md), [contracts/tauri-ipc.md](./contracts/tauri-ipc.md), [quickstart.md](./quickstart.md)

**Tests**: Se incluyen pruebas automatizadas en Rust (`cargo test`) y Frontend (`vitest`) conforme al Principio VI (*NON-NEGOTIABLE*) de `.specify/memory/constitution.md`.

**Organization**: Las tareas están agrupadas por historia de usuario (`US1`, `US2`, `US3`) para permitir implementación y validación incremental e independiente.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Ejecutable en paralelo (archivos distintos, sin dependencias pendientes)
- **[Story]**: Historia de usuario asociada (`[US1]`, `[US2]`, `[US3]`, exclusivo de las fases de historias de usuario)
- Todas las tareas incluyen rutas de archivo exactas relativas a la raíz de `/home/alanrichard/orca/Mondey-Codefy`

## Path Conventions

- **Frontend (React + TypeScript + Vite)**: `src/`, `package.json`, `tsconfig.json`, `vite.config.ts`, `index.html`
- **Backend Nativo (Tauri v2 + Rust + SQLite)**: `src-tauri/`

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Inicialización del proyecto Tauri v2 (Rust + React/TypeScript + Tailwind CSS v4 + Vitest) y configuración base.

- [ ] T001 Initialize frontend package manifest, strict TypeScript configuration, Vite config, and HTML entry in package.json, tsconfig.json, vite.config.ts, and index.html
- [ ] T002 Initialize Tauri v2 Rust crate manifest (`tauri`, `tauri-plugin-dialog`, `tauri-plugin-opener`, `rusqlite` bundled, `serde`, `uuid`, `chrono`, `thiserror`, dev `tempfile`), build script, icons, and desktop window configuration in src-tauri/Cargo.toml, src-tauri/build.rs, and src-tauri/tauri.conf.json
- [ ] T003 [P] Configure least-privilege Tauri v2 capabilities (`core:default` and `dialog:allow-open` only, per `contracts/tauri-ipc.md`) in src-tauri/capabilities/default.json
- [ ] T004 [P] Configure Tailwind CSS v4 global stylesheet and Vitest/Testing Library setup in src/styles/globals.css and src/test/setup.ts
- [ ] T005 [P] Configure root Git ignore rules (`node_modules/`, `dist/`, `src-tauri/target/`) in .gitignore

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Infraestructura nuclear en Rust (errores IPC, SQLite WAL + migraciones, inspector de carpetas/Git) y contratos/shell base en React que deben completarse antes de iniciar las historias de usuario.

**⚠️ CRITICAL**: Ninguna historia de usuario puede comenzar hasta completar esta fase.

- [ ] T006 Implement `CommandError` and Spanish-localized `CommandErrorDto` serialization matching `contracts/tauri-ipc.md` in src-tauri/src/error.rs
- [ ] T007 Create initial SQLite migration defining `projects.id`, `projects.name`, `projects.description`, `projects.color`, `projects.status`, `projects.folder_path`, `projects.canonical_path`, `projects.folder_kind`, `projects.git_branch`, `projects.git_has_commits`, `projects.folder_health`, `projects.last_verified_at`, `projects.created_at`, and `projects.updated_at` along with `idx_projects_active_canonical_path` and `idx_projects_status_updated` per `data-model.md` in src-tauri/src/db/migrations/001_create_projects.sql
- [ ] T008 Implement `AppDatabase` SQLite manager (`WAL` journal mode, `foreign_keys = ON`, `PRAGMA user_version` migration runner, and in-memory/tempfile test constructor) in src-tauri/src/db/mod.rs
- [ ] T009 [P] Implement pure-Rust filesystem and Git/worktree inspector (`.git/` directory, Orca `.git` `gitdir:` file, `HEAD` branch/SHA, unborn branch detection, and canonical path resolution) in src-tauri/src/services/folder_inspector.rs
- [ ] T010 [P] Define shared frontend TypeScript DTOs (`ProjectDto`, `FolderInspectionDto`, `CreateProjectInput`, `UpdateProjectInput`, `ListProjectsFilter`, `CommandErrorDto`, and color palette constants) matching `contracts/tauri-ipc.md` in src/types/project.ts
- [ ] T011 Implement typed Tauri IPC client wrappers around `invoke` for all 9 commands in `contracts/tauri-ipc.md` in src/lib/tauri.ts
- [ ] T012 [P] Build desktop navigation layout (`Proyectos` active view + `Calendario` upcoming Phase 2 placeholder per `FR-001`) in src/components/layout/AppShell.tsx and src/components/calendar/CalendarPlaceholder.tsx

**Checkpoint**: Base SQLite, inspector Git, contratos IPC y shell de navegación listos.

---

## Phase 3: User Story 1 - Registrar un proyecto vinculado a una carpeta local (Priority: P1) 🎯 MVP

**Goal**: Permitir al usuario crear proyectos con nombre, color, descripción opcional y carpeta local seleccionada mediante diálogo nativo, clasificando automáticamente Repositorio Git (con rama o sin commits) vs Carpeta estándar, bloqueando carpetas activas duplicadas y persistiendo localmente en SQLite.

**Independent Test**: Abrir la aplicación, registrar un proyecto apuntando a un repositorio Git y otro apuntando a una carpeta común, verificar que un tercer proyecto activo con la misma ruta sea bloqueado en español, y reiniciar la app comprobando que los proyectos persisten con su clasificación intacta.

### Tests for User Story 1

- [ ] T013 [P] [US1] Add unit tests covering Git repo with commits, empty Git repo without commits, `gitdir:` worktree, standard folder, file-not-directory, and missing path in src-tauri/src/services/folder_inspector.rs

### Implementation for User Story 1

- [ ] T014 [US1] Implement `ProjectRecord` mapping and SQLite insert, active `canonical_path` conflict lookup, and base listing queries enforcing `projects.id`, `projects.status`, `projects.folder_kind`, `projects.git_branch`, `projects.git_has_commits`, `projects.folder_health`, `projects.last_verified_at`, `projects.created_at`, and `projects.updated_at` per `data-model.md` in src-tauri/src/db/projects_repo.rs
- [ ] T015 [US1] Implement `inspect_folder`, `create_project`, and `list_projects` domain logic validating `projects.name`, `projects.description`, `projects.color`, `projects.folder_path`, and active uniqueness on `projects.canonical_path` per `data-model.md` (with service unit tests) in src-tauri/src/services/project_service.rs and src-tauri/src/services/mod.rs
- [ ] T016 [US1] Expose `inspect_folder`, `create_project`, and `list_projects` `#[tauri::command]` handlers and wire `AppDatabase`, `tauri_plugin_dialog`, and `tauri_plugin_opener` in src-tauri/src/commands/projects.rs, src-tauri/src/commands/mod.rs, src-tauri/src/lib.rs, and src-tauri/src/main.rs
- [ ] T017 [P] [US1] Create `ProjectCard` component displaying project color, name, description, folder path, Git branch / unborn / standard folder badge, and health badge in src/components/projects/ProjectCard.tsx
- [ ] T018 [US1] Create `ProjectFormDialog` modal with predefined color picker, native folder picker (`@tauri-apps/plugin-dialog`), live `inspect_folder` preview badge, and Spanish error banner for `DUPLICATE_ACTIVE_FOLDER` in src/components/projects/ProjectFormDialog.tsx
- [ ] T019 [US1] Assemble `ProjectList` view with `"Nuevo proyecto"` action, empty state, and root app wiring in src/components/projects/ProjectList.tsx, src/App.tsx, and src/main.tsx

**Checkpoint**: User Story 1 (MVP) completamente funcional y verificable de forma independiente.

---

## Phase 4: User Story 2 - Consultar, buscar, editar y archivar proyectos (Priority: P2)

**Goal**: Permitir buscar proyectos en tiempo real por nombre o ruta, filtrar por estado (`Activos`, `Archivados`, `Todos`), editar sus metadatos o carpeta vinculada, archivarlos/restaurarlos y eliminarlos de forma segura sin tocar archivos en disco.

**Independent Test**: Con 3 proyectos creados, filtrar por texto, editar nombre/color/carpeta de uno, archivar otro y restaurarlo desde la pestaña `Archivados`, y eliminar el tercero confirmando que su carpeta en disco permanece intacta.

### Implementation for User Story 2

- [ ] T020 [US2] Extend SQLite repository with `query` search (`projects.name` and `projects.folder_path`), `projects.status` filtering (`active`/`archived`/`all`), row update, status transition, and row-only delete queries per `data-model.md` in src-tauri/src/db/projects_repo.rs
- [ ] T021 [US2] Implement `update_project`, `set_project_status` (verifying `projects.canonical_path` active uniqueness when restoring from `'archived'` to `'active'` per `data-model.md`), and `delete_project` domain logic + unit tests in src-tauri/src/services/project_service.rs
- [ ] T022 [US2] Register `update_project`, `set_project_status`, and `delete_project` `#[tauri::command]` handlers in src-tauri/src/commands/projects.rs and src-tauri/src/lib.rs
- [ ] T023 [P] [US2] Build `DeleteProjectDialog` confirmation modal warning explicitly that deleting a project removes only its app record and never deletes disk files in src/components/projects/DeleteProjectDialog.tsx
- [ ] T024 [US2] Add search input, `Activos`/`Archivados`/`Todos` filter tabs, edit mode in `ProjectFormDialog`, and archive/restore/delete card actions in src/components/projects/ProjectList.tsx, src/components/projects/ProjectCard.tsx, and src/components/projects/ProjectFormDialog.tsx

**Checkpoint**: Historias de Usuario 1 y 2 completas y funcionales de forma independiente.

---

## Phase 5: User Story 3 - Diagnóstico de salud de carpetas y apertura rápida (Priority: P3)

**Goal**: Detectar automáticamente al inicio y bajo demanda si alguna carpeta vinculada fue movida, renombrada o perdió permisos (`No encontrada` / `Sin acceso`), permitir relocalizarla en pocos clics sin perder el proyecto y abrir carpetas disponibles en el explorador del sistema operativo.

**Independent Test**: Renombrar externamente una carpeta vinculada, pulsar `"Revalidar carpetas"` para observar el estado `"Carpeta no encontrada"`, pulsar `"Relocalizar carpeta"` hacia la nueva ruta para restaurar `"Disponible"` y abrirla con `"Abrir carpeta"`.

### Implementation for User Story 3

- [ ] T025 [US3] Implement `revalidate_projects` (updating `projects.folder_health` and `projects.last_verified_at` while preserving last known `projects.canonical_path` on missing folders per `data-model.md`), `relocate_project_folder`, startup revalidation, and validated `open_project_folder` via `tauri_plugin_opener::OpenerExt` + unit tests in src-tauri/src/services/project_service.rs, src-tauri/src/commands/projects.rs, and src-tauri/src/lib.rs
- [ ] T026 [US3] Add `"Revalidar carpetas"` button in catalog header, `"Relocalizar carpeta"` quick folder-picker action on degraded cards, and `"Abrir carpeta"` action on available cards in src/components/projects/ProjectList.tsx and src/components/projects/ProjectCard.tsx

**Checkpoint**: Las 3 historias de usuario de `001-projects-and-folders` están completas.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Pruebas integrales de interfaz y verificación completa de los *Quality Gates* de la Constitución.

- [ ] T027 [P] Add frontend integration tests covering project creation, duplicate active folder error, search/status filtering, safe delete confirmation, and missing-folder relocation with mocked Tauri IPC in src/__tests__/projects-view.test.tsx
- [ ] T028 Execute all automated quality gates (`cargo check`, `cargo test`, `pnpm typecheck`, `pnpm test --run`) per specs/001-projects-and-folders/quickstart.md

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1: `T001`–`T005`)**: Sin dependencias previas; inicia de inmediato.
- **Foundational (Phase 2: `T006`–`T012`)**: Depende de Phase 1; **bloquea** todas las historias de usuario.
- **User Story 1 (Phase 3: `T013`–`T019`)**: Depende de Phase 2; entrega el MVP funcional.
- **User Story 2 (Phase 4: `T020`–`T024`)**: Depende de Phase 2 y extiende el catálogo/formulario creado en US1 (`T014`–`T019`).
- **User Story 3 (Phase 5: `T025`–`T026`)**: Depende de Phase 2 y se integra sobre el servicio y tarjetas de US1 (`T015`–`T019`).
- **Polish (Phase 6: `T027`–`T028`)**: Depende de completar US1, US2 y US3.

### Parallel Opportunities

- **Phase 1**: `T003`, `T004` y `T005` pueden ejecutarse en paralelo tras `T001`/`T002`.
- **Phase 2**: `T009` (inspector Rust), `T010` (tipos TS) y `T012` (AppShell React) pueden ejecutarse en paralelo con `T006`–`T008` (SQLite).
- **Phase 3 (US1)**: `T013` (tests inspector) y `T017` (`ProjectCard.tsx`) pueden ejecutarse en paralelo mientras se construye el repositorio/servicio Rust (`T014`–`T016`).
- **Phase 4 (US2)**: `T023` (`DeleteProjectDialog.tsx`) puede construirse en paralelo con `T020`–`T022` (backend Rust).

---

## Parallel Example: User Story 1

```text
# En paralelo mientras se implementa SQLite repo (T014):
Task T013: "Add unit tests covering Git repo with commits, empty Git repo without commits, gitdir: worktree, standard folder... in src-tauri/src/services/folder_inspector.rs"
Task T017: "Create ProjectCard component displaying project color, name, description... in src/components/projects/ProjectCard.tsx"
```

---

## Implementation Strategy

### MVP First (User Story 1)

1. Completar **Phase 1 (Setup)** y **Phase 2 (Foundational)**.
2. Completar **Phase 3 (User Story 1)** y verificar `cargo test` + `pnpm typecheck`.
3. Validar que ya se pueden registrar proyectos vinculados a carpetas Git/estándar y que persisten en SQLite.

### Incremental Delivery

1. `Phase 1 + Phase 2` → Base Tauri v2 + SQLite + Inspector lista.
2. `Phase 3 (US1)` → Registro, clasificación Git/estándar y persistencia local.
3. `Phase 4 (US2)` → Búsqueda, filtros, edición, archivado y eliminación segura.
4. `Phase 5 (US3)` → Diagnóstico de salud al arranque/manual, relocalización y apertura en explorador.
5. `Phase 6 (Polish)` → Suite completa en verde (`cargo check`, `cargo test`, `pnpm typecheck`, `pnpm test --run`).
