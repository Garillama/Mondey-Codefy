# Tasks: Calendario Interactivo de Tareas Vinculadas a Proyectos

**Input**: Design documents from `/specs/002-calendar-task-manager/`

**Prerequisites**: [plan.md](./plan.md) (required), [spec.md](./spec.md) (required for user stories), [research.md](./research.md), [data-model.md](./data-model.md), [contracts/tauri-ipc.md](./contracts/tauri-ipc.md), [quickstart.md](./quickstart.md)

**Tests**: Se incluyen pruebas unitarias y de dominio en Rust (`cargo test`) y pruebas unitarias/integración en Frontend (`vitest`) conforme al Principio VI (*NON-NEGOTIABLE*) de `.specify/memory/constitution.md`.

**Orchestration Rules**:
- **Gemini Carbon (Planner / Coordinador)**: Nunca escribe código de aplicación; emite handoffs con contrato, revisa diffs y ejecuta los checkpoints de verificación (`cargo check && cargo test && pnpm typecheck && pnpm test --run`).
- **Claude Sonnet**: Backend Rust (`src-tauri/`), SQLite, lógica de dominio y estado coordinador complejo en React.
- **ChatGPT**: Componentes UI en React + Tailwind CSS y pruebas de integración frontend.
- **DeepSeek V4.1 Flash (OpenCode)**: Migración SQL cerrada, DTOs/constantes TypeScript, wrappers IPC con schema fijo y utilidades puras de fecha con tests unitarios simples.
- **Aislamiento**: **1 solo agente por archivo** en cada bloque; las cadenas secuenciales nunca se lanzan en paralelo.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Ejecutable en paralelo dentro de su fase (archivos 100% disjuntos, sin dependencias abiertas)
- **[Story]**: `[US1]`, `[US2]`, `[US3]`, `[US4]` (exclusivo de las fases de historias de usuario)
- Cada tarea indica entre paréntesis el agente ejecutor asignado y las rutas de archivo exactas

---

## Phase 1: Setup & Closed Schemas (Parallel Boilerplate Wave)

**Purpose**: Archivos con esquema cerrado y cero ambigüedad de dominio que pueden generarse en paralelo sin tocar el mismo archivo.

- [ ] T001 [P] (DeepSeek) Create SQLite migration defining `tasks.id`, `tasks.project_id`, `tasks.title`, `tasks.ticket`, `tasks.notes`, `tasks.status`, `tasks.priority`, `tasks.scheduled_date`, `tasks.start_time`, `tasks.end_time`, `tasks.external_source`, `tasks.external_id`, `tasks.completed_at`, `tasks.created_at`, and `tasks.updated_at` plus CHECK constraints and indexes per `data-model.md` in src-tauri/src/db/migrations/002_create_tasks.sql
- [ ] T002 [P] (DeepSeek) Add `'TASK_NOT_FOUND'` and `'PROJECT_ARCHIVED'` to `CommandErrorCode` and define `TaskStatus`, `TaskPriority`, `CalendarViewMode`, `TaskDto`, inputs, filters, and Spanish status/priority catalog constants matching `contracts/tauri-ipc.md` and `data-model.md` in src/types/project.ts and src/types/task.ts
- [ ] T003 [P] (DeepSeek) Implement pure local-timezone date helpers (`formatLocalDate`, `parseLocalDate`, month/week/day grid builders, time range validator, and `isTaskOverdue`) with unit tests in src/lib/calendar-dates.ts and src/__tests__/calendar-dates.test.ts
- [ ] T004 [P] (DeepSeek) Implement typed Tauri IPC client wrappers (`listTasks`, `getTask`, `createTask`, `updateTask`, `scheduleTask`, `setTaskStatus`, `deleteTask`, `countProjectTasks`) matching `contracts/tauri-ipc.md` in src/lib/tasks-ipc.ts

---

## Phase 2: Foundational Backend Rust (Sequential Chain)

**Purpose**: Persistencia SQLite v2, reglas de dominio de tareas y exposición de los 8 comandos Tauri. Cadena estrictamente secuencial (`T005 → T006 → T007 → T008`).

**⚠️ CRITICAL**: Ninguna historia de usuario en UI puede integrarse hasta que el **Checkpoint 1** esté en verde.

- [ ] T005 (Claude Sonnet) Add `TaskNotFound` and `ProjectArchived` error variants per `contracts/tauri-ipc.md` and wire `PRAGMA user_version = 2` migration execution for `002_create_tasks.sql` in src-tauri/src/error.rs and src-tauri/src/db/mod.rs
- [ ] T006 (Claude Sonnet) Implement `TaskDto` mapping (`INNER JOIN projects`) and parameterized SQLite queries (`insert_task`, `find_by_id`, `list_tasks` with dynamic filters, `update_task`, `update_schedule`, `update_status`, `delete_task`, `count_by_project`) enforcing all `tasks.*` columns from `data-model.md` in src-tauri/src/db/tasks_repo.rs
- [ ] T007 (Claude Sonnet) Implement task domain service validating `tasks.project_id` active status, `tasks.title`, `tasks.ticket`, `tasks.notes`, `tasks.status`, `tasks.priority`, `tasks.scheduled_date` (`NaiveDate`), `tasks.start_time`/`tasks.end_time` (`NaiveTime` ordering), and `tasks.completed_at` transitions per `data-model.md` with Rust unit/integration tests in src-tauri/src/services/task_service.rs and src-tauri/src/services/mod.rs
- [ ] T008 (Claude Sonnet) Expose the 8 `#[tauri::command]` handlers (`list_tasks`, `get_task`, `create_task`, `update_task`, `schedule_task`, `set_task_status`, `delete_task`, `count_project_tasks`) per `contracts/tauri-ipc.md` in src-tauri/src/commands/tasks.rs, src-tauri/src/commands/mod.rs, and src-tauri/src/lib.rs

**Checkpoint 1 (Gemini Carbon)**: Ejecutar `cargo check && cargo test && pnpm typecheck && pnpm test --run` antes de iniciar Phase 3.

---

## Phase 3: User Story 1 - Visualizar y registrar tareas por proyecto en el Calendario (Priority: P1) 🎯 MVP

**Goal**: Establecer el Calendario como pantalla inicial con navegación (`Anterior`, `Hoy`, `Siguiente`), vistas de **Mes**, **Semana**, **Día** y **Agenda**, y creación de tareas vinculadas a proyectos activos con su color identificador.

**Independent Test**: Abrir la app directamente en Calendario, cambiar entre Mes/Semana/Día/Agenda, crear una tarea de día completo y otra con horario asociadas a un proyecto activo, reiniciar la app y confirmar que persisten en sus celdas y bloques horarios.

### Parallel UI Building Blocks for User Story 1 (`T009`–`T014` en archivos disjuntos)

- [ ] T009 [P] [US1] (ChatGPT) Build draggable `TaskChip` displaying project color accent, optional time/ticket, title, status/priority indicator, completed style, and `Vencida` badge in src/components/calendar/TaskChip.tsx
- [ ] T010 [P] [US1] (ChatGPT) Build `CalendarToolbar` with period title, `Anterior`/`Hoy`/`Siguiente` navigation, `Mes`/`Semana`/`Día`/`Agenda` switcher, and `Nueva tarea` button in src/components/calendar/CalendarToolbar.tsx
- [ ] T011 [P] [US1] (ChatGPT) Build `MonthView` 7-column calendar grid highlighting today, handling day-click to create tasks, and providing `+N más` overflow expansion in src/components/calendar/MonthView.tsx
- [ ] T012 [P] [US1] (ChatGPT) Build `TimeGridView` supporting both `Semana` and `Día` modes with an all-day strip and 24 hourly rows (`00:00`–`23:00`) in src/components/calendar/TimeGridView.tsx
- [ ] T013 [P] [US1] (ChatGPT) Build chronological `AgendaView` grouped by local date with Spanish empty state in src/components/calendar/AgendaView.tsx
- [ ] T014 [P] [US1] (ChatGPT) Build `TaskFormDialog` modal with active-project selector, status/priority selectors, `Sin fecha`/`Día completo`/`Bloque horario` modes, time range validation, and guided empty-projects prompt in src/components/calendar/TaskFormDialog.tsx

### Sequential Integration for User Story 1 (`T015 → T016`)

- [ ] T015 [US1] (ChatGPT) Update `AppShell` navigation ordering `Calendario` first (removing `"Fase 2"` placeholder tag and showing unscheduled count badge) in src/components/layout/AppShell.tsx
- [ ] T016 [US1] (Claude Sonnet) Implement `CalendarWorkspace` state container and switch `App` default active section to `'calendar'` (`FR-001`), wiring task loading, view navigation, and `createTask` in src/components/calendar/CalendarWorkspace.tsx and src/App.tsx

**Checkpoint 2 (Gemini Carbon)**: Ejecutar `cargo check && cargo test && pnpm typecheck && pnpm test --run` y validar el MVP de US1.

---

## Phase 4: User Story 2 - Bandeja "Sin programar" y reprogramación Drag & Drop (Priority: P2)

**Goal**: Mostrar todas las tareas sin fecha en la bandeja lateral colapsable `"Sin programar"` y permitir arrastrar y soltar tareas entre la bandeja y las vistas Mes/Semana/Día en ambas direcciones.

**Independent Test**: Crear una tarea sin fecha, arrastrarla desde `"Sin programar"` a un día del calendario, arrastrarla después a otra fecha/hora y arrastrarla de vuelta a `"Sin programar"`, comprobando que cada cambio persiste con `schedule_task`.

- [ ] T017 [P] [US2] (ChatGPT) Build collapsible `UnscheduledTray` sidebar listing tasks with `scheduledDate === null`, supporting HTML5 drag start and drop-to-unschedule target in src/components/calendar/UnscheduledTray.tsx
- [ ] T018 [P] [US2] (ChatGPT) Add HTML5 drag-over highlight and drop handlers (`application/x-mondey-task-id`) on day cells and hourly slots in src/components/calendar/MonthView.tsx and src/components/calendar/TimeGridView.tsx
- [ ] T019 [US2] (Claude Sonnet) Wire `UnscheduledTray` and optimistic `scheduleTask` drag-and-drop persistence (with error rollback banner) in src/components/calendar/CalendarWorkspace.tsx

**Checkpoint 3 (Gemini Carbon)**: Ejecutar `cargo check && cargo test && pnpm typecheck && pnpm test --run`.

---

## Phase 5: User Story 3 - Panel de detalle, estados operativos y acceso a carpeta (Priority: P3)

**Goal**: Permitir abrir el detalle completo de cualquier tarea para editar notas/entregables, cambiar rápidamente entre los 7 estados y 4 prioridades, eliminar la tarea con confirmación, abrir la carpeta local de su proyecto en 1 clic, e informar el conteo de tareas al eliminar un proyecto (`FR-012`).

**Independent Test**: Abrir una tarea en el drawer, cambiar estado a `Hecho`, pulsar `"Abrir carpeta"` verificando que invoca `openProjectFolder(task.projectId)`, y verificar en la vista Proyectos que el diálogo de borrado muestra cuántas tareas tiene asociadas el proyecto.

- [ ] T020 [P] [US3] (ChatGPT) Build `TaskDetailDrawer` slide-over panel with inline editing, quick status/priority controls, delete confirmation, and `"Espacio de trabajo local"` project-folder card (`Abrir carpeta` + degraded health warning) in src/components/calendar/TaskDetailDrawer.tsx
- [ ] T021 [P] [US3] (ChatGPT) Enhance `DeleteProjectDialog` to query `countProjectTasks(project.id)` when opened and display the exact associated task count warning per `FR-012` in src/components/projects/DeleteProjectDialog.tsx
- [ ] T022 [US3] (Claude Sonnet) Connect selected task state, `updateTask`, `setTaskStatus`, `deleteTask`, and `openProjectFolder` to `TaskDetailDrawer` inside src/components/calendar/CalendarWorkspace.tsx

**Checkpoint 4 (Gemini Carbon)**: Ejecutar `cargo check && cargo test && pnpm typecheck && pnpm test --run`.

---

## Phase 6: User Story 4 - Filtros por proyecto, estado, prioridad y vencidas (Priority: P4)

**Goal**: Filtrar en tiempo real tanto el calendario como la bandeja `"Sin programar"` por proyectos, estados, prioridad, toggle `"Ocultar completadas"` y búsqueda textual.

**Independent Test**: Filtrar por un proyecto específico, activar `"Ocultar completadas"` y buscar por texto, verificando que tanto las casillas del calendario como la bandeja `"Sin programar"` se actualizan al instante.

- [ ] T023 [US4] (ChatGPT) Extend `CalendarToolbar` with search input, multi-project color filter pills, status/priority dropdown filters, and `"Ocultar completadas"` toggle in src/components/calendar/CalendarToolbar.tsx
- [ ] T024 [US4] (Claude Sonnet) Wire filter state in `CalendarWorkspace` to `listTasks(filter)` across all calendar views and `UnscheduledTray` in src/components/calendar/CalendarWorkspace.tsx

**Checkpoint 5 (Gemini Carbon)**: Ejecutar `cargo check && cargo test && pnpm typecheck && pnpm test --run`.

---

## Phase 7: Polish & Cross-Cutting Verification

**Purpose**: Cobertura integral de pruebas de integración frontend y cierre de Quality Gates de la Fase 2.

- [ ] T025 [P] (ChatGPT) Create frontend integration test suite covering default Calendar launch, view switching, task creation, drag-and-drop scheduling via `scheduleTask`, drawer status/folder actions, filters, and project delete task-count warning in src/__tests__/calendar-view.test.tsx
- [ ] T026 (Gemini Carbon) Run final verification gates (`cargo check`, `cargo test`, `pnpm typecheck`, `pnpm test --run`, `pnpm build`) and validate against specs/002-calendar-task-manager/quickstart.md

---

## Mapa de Orquestación Multi-Agente y Propiedad de Archivos

| Bloque / Ola | Modo | Agente | Tareas | Archivos exclusivos en esa ola (0 colisiones) |
| :--- | :--- | :--- | :--- | :--- |
| **Ola 1 (Setup)** | Paralelo `[P]` | **DeepSeek** | `T001`, `T002`, `T003`, `T004` | `002_create_tasks.sql` \| `project.ts`+`task.ts` \| `calendar-dates.ts`+`calendar-dates.test.ts` \| `tasks-ipc.ts` |
| **Ola 2 (Rust Core)** | Secuencial | **Claude Sonnet** | `T005 → T006 → T007 → T008` | `error.rs`, `db/mod.rs` → `tasks_repo.rs` → `task_service.rs`, `services/mod.rs` → `commands/tasks.rs`, `commands/mod.rs`, `lib.rs` |
| *Gate 1* | Checkpoint | **Gemini Carbon** | Verificación | `cargo check && cargo test && pnpm typecheck && pnpm test --run` |
| **Ola 3A (UI US1)** | Paralelo `[P]` | **ChatGPT** | `T009`..`T014` | `TaskChip.tsx` \| `CalendarToolbar.tsx` \| `MonthView.tsx` \| `TimeGridView.tsx` \| `AgendaView.tsx` \| `TaskFormDialog.tsx` |
| **Ola 3B (Wiring US1)**| Secuencial | **ChatGPT → Sonnet**| `T015 → T016` | `AppShell.tsx` → `CalendarWorkspace.tsx`, `App.tsx` |
| *Gate 2 (MVP)* | Checkpoint | **Gemini Carbon** | Verificación | `cargo check && cargo test && pnpm typecheck && pnpm test --run` |
| **Ola 4A (UI US2)** | Paralelo `[P]` | **ChatGPT** | `T017`, `T018` | `UnscheduledTray.tsx` \| `MonthView.tsx`+`TimeGridView.tsx` |
| **Ola 4B (State US2)** | Secuencial | **Claude Sonnet** | `T019` | `CalendarWorkspace.tsx` |
| *Gate 3* | Checkpoint | **Gemini Carbon** | Verificación | `cargo check && cargo test && pnpm typecheck && pnpm test --run` |
| **Ola 5A (UI US3)** | Paralelo `[P]` | **ChatGPT** | `T020`, `T021` | `TaskDetailDrawer.tsx` \| `DeleteProjectDialog.tsx` |
| **Ola 5B (State US3)** | Secuencial | **Claude Sonnet** | `T022` | `CalendarWorkspace.tsx` |
| *Gate 4* | Checkpoint | **Gemini Carbon** | Verificación | `cargo check && cargo test && pnpm typecheck && pnpm test --run` |
| **Ola 6 (US4 Filtros)**| Secuencial | **ChatGPT → Sonnet**| `T023 → T024` | `CalendarToolbar.tsx` → `CalendarWorkspace.tsx` |
| *Gate 5* | Checkpoint | **Gemini Carbon** | Verificación | `cargo check && cargo test && pnpm typecheck && pnpm test --run` |
| **Ola 7 (Tests & Gate)**| Secuencial | **ChatGPT → Carbon**| `T025 → T026` | `src/__tests__/calendar-view.test.tsx` → Quality Gates finales |
