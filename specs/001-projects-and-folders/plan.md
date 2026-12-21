# Implementation Plan: Gestión de Proyectos y Vínculo con Carpetas Locales

**Branch**: `001-projects-and-folders` | **Date**: 2026-12-21 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/001-projects-and-folders/spec.md`

## Summary

Construir el cimiento de escritorio de **Mondey-Codefy** con **Tauri v2 (Rust + React/TypeScript)** implementando el shell de navegación principal (**Proyectos** / **Calendario**) y el módulo completo de **Gestión de Proyectos vinculados a carpetas locales**. El backend en Rust (`src-tauri`) administrará una base de datos SQLite local (`rusqlite` en modo WAL con migraciones versionadas), un inspector de sistema de archivos capaz de clasificar repositorios Git (incluyendo repositorios sin commits y worktrees de Orca) frente a carpetas estándar, validación de unicidad canónica entre proyectos activos y apertura segura en el explorador del sistema bajo *capabilities* de mínimo privilegio.

## Technical Context

**Language/Version**: Rust `1.100.1` (edición 2021) en backend (`src-tauri`) + TypeScript `5.x` (`strict: true`) con React `19` en frontend (`src`)

**Primary Dependencies**: Tauri `v2` (`tauri`, `tauri-plugin-dialog`, `tauri-plugin-opener`), `rusqlite` (`0.32`, `bundled`), `serde` / `serde_json`, `uuid`, `chrono`, `thiserror`; Frontend: React `19`, Vite `6`, Tailwind CSS `v4`, `lucide-react`, `@tauri-apps/api`, `@tauri-apps/plugin-dialog`

**Storage**: SQLite local embebido (`mondey_codefy.db` en `app_data_dir` del SO, gestionado exclusivamente desde Rust)

**Testing**: `cargo test` (con `tempfile` para bases SQLite y directorios Git/estándar efímeros en Rust) + `vitest` y `@testing-library/react` + `tsc --noEmit` en frontend

**Target Platform**: Escritorio Linux primario (CachyOS / Ubuntu con `webkit2gtk-4.1`), compatible multiplataforma con Windows y macOS vía Tauri v2

**Project Type**: `desktop-app` (Tauri v2: Rust Core + React WebView)

**Performance Goals**: Apertura y listado con revalidación de hasta 100 proyectos locales en `< 100 ms` en backend y `< 1 s` hasta renderizado interactivo (`SC-002`); creación de proyecto en `< 30 s` de flujo de usuario (`SC-001`)

**Constraints**: 100% *offline-capable* (cero llamadas de red en Fase 1), bajo consumo de memoria, `strict: true` sin `any`, sin exponer `shell` ni acceso arbitrario a archivos al WebView

**Scale/Scope**: Estación de trabajo monousuario local (1 a ~500 proyectos registrados; 1 vista funcional completa de Proyectos + shell de navegación preparado para Calendario en Fase 2)

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principio de la Constitución | Evaluación Pre-Diseño | Evaluación Post-Diseño | Evidencia en este Plan |
| :--- | :--- | :--- | :--- |
| **I. Calendario como Superficie Central** | PASS | PASS | El shell principal incluye desde Fase 1 la navegación `Calendario` / `Proyectos` (`FR-001`) y cada proyecto define `color` obligatorio para pintar sus tareas en el calendario de la Fase 2 (`002-calendar-task-manager`). |
| **II. Todo Proyecto Vinculado a una Carpeta y a Orca** | PASS | PASS | `folder_path` y `canonical_path` son obligatorios por proyecto (`FR-002`), y el inspector soporta tanto repositorios Git normales como worktrees (`gitdir:`) creados por Orca y carpetas estándar, dejando la tabla `projects` lista para `004-orca-integration`. |
| **III. Arquitectura Local-First con Sync MCP** | PASS | PASS | SQLite local en Rust es la única fuente de lectura inmediata (0 ms red, 100% offline). La clave primaria UUID `projects.id` queda preparada para vincular orígenes MCP en `003-mcp-sync-engine`. |
| **IV. Frontera Estricta Tauri v2 (Rust + React TS)** | PASS | PASS | SQLite e inspección de disco viven solo en `src-tauri`. El WebView solo recibe `core:default` y `dialog:allow-open`; `open_project_folder` valida el `id` en Rust antes de abrir el directorio ([tauri-ipc.md](./contracts/tauri-ipc.md)). |
| **V. Seguridad de Credenciales y Secretos** | PASS | PASS | Fase 1 no maneja tokens externos, y los errores `CommandErrorDto` devuelven mensajes controlados en español sin filtrar variables de entorno ni trazas internas. |
| **VI. Entrega Incremental y Verificación** | PASS | PASS | Alcance acotado estrictamente a `001-projects-and-folders`, con gates verificables (`cargo check`, `cargo test`, `pnpm typecheck`, `pnpm test`) documentados en [quickstart.md](./quickstart.md). |

## Project Structure

### Documentation (this feature)

```text
specs/001-projects-and-folders/
├── plan.md              # Este archivo (plan técnico de implementación)
├── research.md          # Decisiones de Fase 0 (SQLite, inspector Git/worktree, capabilities)
├── data-model.md        # Esquema SQLite, índices, validaciones y transiciones
├── quickstart.md        # Guía de ejecución, comandos de verificación y pruebas de aceptación
├── contracts/
│   └── tauri-ipc.md     # Contratos tipados de comandos IPC y códigos de error
└── tasks.md             # Pendiente para el Paso 4 (/speckit-tasks)
```

### Source Code (repository root)

```text
package.json
pnpm-lock.yaml
tsconfig.json
vite.config.ts
index.html
src/
├── main.tsx
├── App.tsx
├── styles/
│   └── globals.css
├── types/
│   └── project.ts                 # Espejo exacto de contratos en contracts/tauri-ipc.md
├── lib/
│   └── tauri.ts                   # Cliente IPC tipado (invoke wrappers)
├── components/
│   ├── layout/
│   │   └── AppShell.tsx           # Barra lateral (Calendario / Proyectos) + contenedor principal
│   ├── projects/
│   │   ├── ProjectList.tsx        # Catálogo, buscador, filtros (Activos/Archivados/Todos) y acción Revalidar
│   │   ├── ProjectCard.tsx        # Tarjeta con color, ruta, badge Git/rama, salud y acciones rápidas
│   │   ├── ProjectFormDialog.tsx  # Modal crear/editar con selector nativo y previsualización inspect_folder
│   │   └── DeleteProjectDialog.tsx# Confirmación explícita aclarando que no borra archivos en disco
│   └── calendar/
│       └── CalendarPlaceholder.tsx# Estado informativo de Fase 2 conectado al conteo de proyectos activos
└── __tests__/
    └── projects-view.test.tsx     # Pruebas de flujos UI con mocks tipados de IPC

src-tauri/
├── Cargo.toml
├── build.rs
├── tauri.conf.json
├── capabilities/
│   └── default.json               # Mínimo privilegio: core:default + dialog:allow-open
└── src/
    ├── main.rs
    ├── lib.rs                     # Inicialización de AppDatabase, revalidación inicial y registro de comandos
    ├── error.rs                   # CommandError / CommandErrorDto serializable en español
    ├── db/
    │   ├── mod.rs                 # Conexión SQLite WAL + ejecutor de migraciones (PRAGMA user_version)
    │   ├── migrations/
    │   │   └── 001_create_projects.sql
    │   └── projects_repo.rs       # Consultas CRUD, búsqueda, filtro por estado y unicidad activa
    ├── services/
    │   ├── mod.rs
    │   ├── folder_inspector.rs    # Canonicalización, salud y detección Git (.git dir + worktree gitdir + HEAD)
    │   └── project_service.rs     # Reglas de negocio (crear, editar, relocalizar, archivar/restaurar, revalidar)
    └── commands/
        ├── mod.rs
        └── projects.rs            # Handlers #[tauri::command] expuestos según contracts/tauri-ipc.md
```

**Structure Decision**: Se adopta la estructura estándar monorrepo ligera de **Tauri v2** en la raíz (`src/` para el frontend React/Vite/TS y `src-tauri/` para el core nativo en Rust), separando claramente en Rust `commands/` (frontera IPC), `services/` (lógica de negocio e inspección de carpetas/Git) y `db/` (persistencia SQLite aislada). Esto permite agregar en las fases 2, 3 y 4 nuevos módulos (`tasks`, `mcp`, `orca`) sin reestructurar el repositorio.

## Complexity Tracking

No se registran violaciones a la Constitución; todos los gates (Principios I al VI) se cumplen sin excepciones.
