# Implementation Plan: Calendario Interactivo de Tareas Vinculadas a Proyectos

**Branch**: `002-calendar-task-manager` | **Date**: 2026-12-21 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/002-calendar-task-manager/spec.md`

## Summary

Implementar la superficie principal de **Calendario de Tareas** de **Mondey-Codefy** sobre la base Tauri v2 + SQLite construida en la Fase 1 (`001-projects-and-folders`). En el backend Rust (`src-tauri`) se añadirá la migración SQLite `002_create_tasks.sql` (`PRAGMA user_version = 2`), el repositorio `tasks_repo.rs` con unión (`JOIN`) a `projects`, el servicio de dominio `task_service.rs` (validaciones de fechas/horarios locales, estados, prioridades, bloqueo en proyectos archivados y reprogramación rápida) y 8 comandos IPC tipados. En el frontend React 19 + TypeScript + Tailwind CSS v4 (`src/`) se construirá un calendario modular desacoplado por archivo (**Mes**, **Semana**, **Día**, **Agenda**), bandeja lateral **"Sin programar"** con soporte completo de *drag & drop*, panel de detalle con acceso en 1 clic a la carpeta local del proyecto y barra de filtros en tiempo real.

La ejecución se realizará bajo **orquestación multi-agente estricta** (**Gemini Carbon** como Planner/Coordinador sin escribir código; **Claude Sonnet** en Rust + lógica de estado; **ChatGPT** en componentes UI + tests de integración; **DeepSeek V4.1 Flash** en esquemas SQL/DTOs y utilidades puras con tests unitarios), garantizando **1 solo agente por archivo** en cada bloque.

## Technical Context

**Language/Version**: Rust `1.100.1` (edición 2021) en `src-tauri` + TypeScript `5.7` (`strict: true`) con React `19` en `src`

**Primary Dependencies**: Sin nuevas dependencias externas respecto a Fase 1 — Tauri `v2`, `rusqlite` (`0.32`, `bundled`), `chrono` (`NaiveDate`, `NaiveTime`, `Utc`), `uuid`, `serde`, `thiserror`; Frontend: React `19`, Vite `6`, Tailwind CSS `v4`, `lucide-react`, HTML5 Drag & Drop nativo

**Storage**: SQLite local (`mondey_codefy.db`, migración `002_create_tasks.sql` con `FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE`)

**Testing**: `cargo test` en Rust (migración `v1 -> v2`, validaciones de rango horario, filtros, *drag & drop* `schedule_task`, cascada y bloqueo en proyecto archivado) + `vitest` y `@testing-library/react` + `tsc --noEmit` en frontend

**Target Platform**: Escritorio Linux primario (CachyOS / Ubuntu con `webkit2gtk-4.1`), multiplataforma Tauri v2

**Project Type**: `desktop-app` (Tauri v2: Rust Core + React WebView)

**Performance Goals**: Renderizado y cambio de vista/filtros con 500 tareas en `< 50 ms` (`SC-003 < 500 ms`); persistencia de *drag & drop* `schedule_task` en `< 20 ms` (`SC-002 < 200 ms`)

**Constraints**: 100% *offline-capable*, fechas `YYYY-MM-DD` sin desfase UTC, `strict: true` sin `any`, 0 permisos nuevos en `capabilities/default.json`, **1 agente por archivo** durante la implementación

**Scale/Scope**: Monousuario local (hasta miles de tareas en SQLite; 4 vistas de calendario + bandeja lateral + modal de creación + drawer de detalle + barra de filtros)

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principio de la Constitución | Evaluación Pre-Diseño | Evaluación Post-Diseño | Evidencia en este Plan |
| :--- | :--- | :--- | :--- |
| **I. Calendario como Superficie Central** | PASS | PASS | El Calendario pasa a ser la vista inicial (`FR-001`), soporta Mes, Semana, Día y Agenda (`FR-002`) e incluye la bandeja lateral **"Sin programar"** arrastrable por *drag & drop* (`FR-007`, `FR-008`). |
| **II. Todo Proyecto Vinculado a una Carpeta y a Orca** | PASS | PASS | Toda tarea exige `project_id` válido (`FR-003`), hereda `projectFolderPath` y `projectFolderHealth`, permite abrir la carpeta desde el drawer (`FR-009`) y reserva la sección de espacio de trabajo para Orca en Fase 4. |
| **III. Arquitectura Local-First con Sync MCP** | PASS | PASS | Lectura/escritura inmediata en SQLite local y columnas `external_source` / `external_id` más taxonomía idéntica a Teable listas para la sincronización MCP bidireccional de la Fase 3. |
| **IV. Frontera Estricta Tauri v2 (Rust + React TS)** | PASS | PASS | SQLite y validaciones residen solo en `src-tauri`; `capabilities/default.json` no añade ningún permiso nuevo ([tauri-ipc.md](./contracts/tauri-ipc.md)). |
| **V. Seguridad de Credenciales y Secretos** | PASS | PASS | Cero secretos en código o IPC; errores tipados en español mediante `CommandErrorDto`. |
| **VI. Entrega Incremental y Verificación** | PASS | PASS | Ejecución por checkpoints verificados con `cargo check`, `cargo test`, `pnpm typecheck`, `pnpm test --run` y `pnpm build` ([quickstart.md](./quickstart.md)). |

## Project Structure

### Documentation (this feature)

```text
specs/002-calendar-task-manager/
├── spec.md              # Especificación funcional aprobada (4 User Stories)
├── plan.md              # Este archivo (arquitectura y reparto modular)
├── research.md          # Decisiones de Fase 0 (calendario propio, fechas locales, migración v2)
├── data-model.md        # Esquema SQLite tasks, taxonomía Teable y transiciones
├── quickstart.md        # Checkpoints del coordinador y guía de validación
├── contracts/
│   └── tauri-ipc.md     # DTOs de tareas y 8 comandos IPC tipados
└── tasks.md             # Lista ejecutable repartida entre Claude Sonnet, ChatGPT y DeepSeek
```

### Source Code (repository root — archivos nuevos y modificados en Fase 2)

```text
src/
├── App.tsx                                    # [MOD] Vista inicial en Calendario + coordinación Proyectos/Calendario
├── types/
│   ├── project.ts                             # [MOD] Añade códigos TASK_NOT_FOUND y PROJECT_ARCHIVED
│   └── task.ts                                # [NEW] DTOs TaskDto, filtros, constantes de estados y prioridades
├── lib/
│   ├── calendar-dates.ts                      # [NEW] Aritmética pura de fechas locales (Mes/Semana/Día/vencidas)
│   └── tasks-ipc.ts                           # [NEW] Cliente IPC tipado para los 8 comandos de tareas
├── components/
│   ├── layout/
│   │   └── AppShell.tsx                       # [MOD] Orden Calendario primero, contadores activos/sin programar
│   ├── projects/
│   │   └── DeleteProjectDialog.tsx            # [MOD] Consulta countProjectTasks y advierte conteo en cascada (FR-012)
│   └── calendar/
│       ├── TaskChip.tsx                       # [NEW] Tarjeta arrastrable con color de proyecto, estado, prioridad y vencida
│       ├── CalendarToolbar.tsx                # [NEW] Navegación Hoy/Ant/Sig, selector Mes/Semana/Día/Agenda y filtros
│       ├── MonthView.tsx                      # [NEW] Cuadrícula mensual 7x5/6 con dropzones diarios y "+N más"
│       ├── TimeGridView.tsx                   # [NEW] Vista Semana y Día con franja todo el día + 24 bloques horarios
│       ├── AgendaView.tsx                     # [NEW] Lista cronológica agrupada por fecha local
│       ├── UnscheduledTray.tsx                # [NEW] Bandeja lateral colapsable "Sin programar" (drag source & drop target)
│       ├── TaskFormDialog.tsx                 # [NEW] Modal rápido para crear tarea (con aviso si no hay proyectos activos)
│       ├── TaskDetailDrawer.tsx               # [NEW] Panel lateral de detalle/edición, cambio rápido de estado y Abrir carpeta
│       └── CalendarWorkspace.tsx              # [NEW] Contenedor orquestador de la superficie completa de Calendario
└── __tests__/
    ├── calendar-dates.test.ts                 # [NEW] Tests unitarios de grilla mensual/semanal y detección de vencidas
    └── calendar-view.test.tsx                 # [NEW] Tests de integración UI (vistas, creación, drag & drop, drawer y filtros)

src-tauri/
└── src/
    ├── error.rs                               # [MOD] Variantes TaskNotFound y ProjectArchived
    ├── lib.rs                                 # [MOD] Registro de los 8 comandos de commands::tasks
    ├── db/
    │   ├── mod.rs                             # [MOD] Ejecuta migración 002_create_tasks.sql (PRAGMA user_version = 2)
    │   ├── migrations/
    │   │   └── 002_create_tasks.sql           # [NEW] Tabla tasks, CHECKs de estado/prioridad/horas e índices
    │   └── tasks_repo.rs                      # [NEW] CRUD SQLite + JOIN projects + filtros dinámicos + conteo por proyecto
    ├── services/
    │   ├── mod.rs                             # [MOD] Exporta pub mod task_service
    │   └── task_service.rs                    # [NEW] Validaciones de dominio, NaiveDate/NaiveTime, completed_at y tests Rust
    └── commands/
        ├── mod.rs                             # [MOD] Exporta pub mod tasks
        └── tasks.rs                           # [NEW] 8 handlers #[tauri::command] según contracts/tauri-ipc.md
```

**Structure Decision**: Se mantiene intacta la arquitectura de dos capas de Tauri v2 (`src/` y `src-tauri/`) introduciendo módulos hermanos independientes (`task.ts`, `tasks-ipc.ts`, `002_create_tasks.sql`, `tasks_repo.rs`, `task_service.rs`, `commands/tasks.rs` y subcomponentes atómicos en `src/components/calendar/`). Esta granularidad garantiza que **ningún par de tareas paralelas `[P]` toque el mismo archivo**, habilitando delegación limpia entre **DeepSeek**, **Claude Sonnet** y **ChatGPT**.

## Complexity Tracking

Sin violaciones a la Constitución; los 6 principios y las reglas de orquestación multi-agente se cumplen íntegramente.
