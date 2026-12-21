# Phase 0 Research: Gestión de Proyectos y Vínculo con Carpetas Locales

**Feature**: `001-projects-and-folders`
**Date**: 2026-12-21

## 1. Persistencia Local SQLite en Rust (`src-tauri`)

- **Decision**: Utilizar `rusqlite` (con feature `bundled` para empaquetar SQLite 3 de forma determinista y activar `WAL` + `foreign_keys`) encapsulado detrás de un gestor `AppDatabase` en el estado administrado de Tauri (`tauri::State<AppDatabase>`), con migraciones SQL versionadas mediante `PRAGMA user_version`.
- **Rationale**: Cumple el Principio III (*Local-First*) y el Principio IV (*Frontera Estricta Tauri v2*, donde Rust es dueño exclusivo de SQLite). Para un catálogo local de proyectos (y futuras tareas en calendario), lecturas síncronas rápidas sobre conexión protegida en modo WAL entregan latencias `<2 ms` para 100 registros sin sobrecarga de ORM pesado.
- **Alternatives considered**:
  - `tauri-plugin-sql`: Rechazado porque expone ejecución SQL al frontend TypeScript, violando el Principio IV de la Constitución.
  - `sqlx`: Rechazado para esta capa embebida local porque añade complejidad de macros en tiempo de compilación (`DATABASE_URL` offline) sin ventaja frente a `rusqlite` en una base SQLite monousuario de escritorio.

## 2. Detección de Repositorio Git, Worktrees y Rama Activa

- **Decision**: Implementar un inspector puro en Rust (`fs_inspector`) que evalúe la entrada `.git` dentro de la carpeta seleccionada:
  1. Si `<path>/.git` es un directorio, lee `<path>/.git/HEAD`.
  2. Si `<path>/.git` es un archivo que inicia con `gitdir: <ruta>` (estándar de **Git worktrees**, como los gestionados por `stablyai/orca`), resuelve la ruta relativa/absoluta del `gitdir` y lee su `HEAD` y `commondir`.
  3. Analiza `HEAD`: si contiene `ref: refs/heads/<branch>`, verifica si existe el ref suelto o entrada en `packed-refs` para distinguir entre rama con commits (`git_has_commits = true`) y repositorio recién inicializado (`git_has_commits = false`, mostrando `"Sin commits iniciales"`). Si contiene un hash SHA directo, reporta `HEAD` desacoplado (`HEAD@<sha7>`).
- **Rationale**: Verifica 100 carpetas en `<5 ms` (cumpliendo holgadamente `SC-002 < 1 s`), soporta repositorios vacíos sin commits (caso borde de `spec.md`), soporta nativamente worktrees de Orca y evita invocar 100 subprocesos `git` al arrancar la aplicación.
- **Alternatives considered**:
  - Invocar subproceso `git status` / `git rev-parse` por cada proyecto al inicio: Rechazado por costo acumulado de creación de procesos al escalar a decenas/cientos de proyectos.
  - Crate `git2` (`libgit2`): Rechazado por incrementar significativamente tiempos de compilación y dependencias nativas C (`libgit2`/`openssl`) solo para inspeccionar `HEAD` local.

## 3. Normalización Canónica de Rutas y Estados de Salud

- **Decision**: Al registrar o editar una carpeta existente, resolver su ruta real con `std::fs::canonicalize` (eliminando barras finales duplicadas, `.` / `..` y resolviendo enlaces simbólicos) y almacenar tanto `folder_path` (ruta limpia legible) como `canonical_path`. Garantizar unicidad entre proyectos activos mediante un índice único parcial en SQLite (`WHERE status = 'active'`) además de validación previa con mensaje en español indicando el nombre del proyecto en conflicto. Para revalidaciones posteriores (`revalidate_projects`), clasificar el directorio sin sobrescribir `canonical_path` cuando desaparezca:
  - `available`: existe, `is_dir() == true` y `std::fs::read_dir` es exitoso.
  - `not_found`: error `NotFound` (movida, renombrada o eliminada externamente).
  - `access_denied`: error `PermissionDenied` o la ruta dejó de ser directorio (ej. reemplazada por archivo).
- **Rationale**: Cumple `FR-004`, `FR-005`, `FR-011` y los casos borde de enlaces simbólicos y carpetas movidas sin perder el registro del proyecto.
- **Alternatives considered**:
  - Comparación textual simple de strings de ruta: Rechazado porque no detecta enlaces simbólicos ni rutas equivalentes.
  - Índice `UNIQUE` global sobre `canonical_path` incluyendo proyectos archivados: Rechazado porque impediría archivar un proyecto histórico y crear uno nuevo activo sobre la misma carpeta.

## 4. Permisos Tauri v2 (Capabilities de Mínimo Privilegio)

- **Decision**:
  - Selector de carpetas: usar el plugin oficial `tauri-plugin-dialog` habilitando únicamente `dialog:allow-open` en `src-tauri/capabilities/default.json` (solo devuelve la ruta elegida por el usuario en ventana nativa del SO).
  - Apertura en explorador de archivos (`FR-012`): exponer un comando Rust `open_project_folder(id: String)` que busca el `id` en SQLite, verifica que exista y que su carpeta esté `available`, y la abre desde Rust con `tauri-plugin-opener` (`OpenerExt::open_path`) **sin** otorgar `opener:allow-open-path` arbitrario al WebView.
- **Rationale**: Cumple estrictamente el Principio IV de la Constitución (*capabilities de mínimo privilegio, sin shell ni apertura arbitraria de rutas desde el frontend*).
- **Alternatives considered**:
  - Llamar `openPath(rawPath)` directamente desde React con permiso abierto en `capabilities`: Rechazado porque permitiría al WebView solicitar la apertura de cualquier ruta o binario fuera de los proyectos registrados.

## 5. Stack Frontend y Pruebas

- **Decision**: React 19 + TypeScript (`strict: true`) + Vite + Tailwind CSS v4 (`@tailwindcss/vite`) + iconos `lucide-react`, con un cliente IPC tipado único en `src/lib/tauri.ts`. Pruebas unitarias/integración de dominio y SQLite en Rust con `cargo test` (usando `tempfile` para directorios y bases efímeras) y pruebas de componentes/contratos en frontend con `vitest` + `@testing-library/react` + `pnpm typecheck`.
- **Rationale**: Mantiene el bundle ligero sobre WebKitGTK (`webkit2gtk-4.1` v2.54.4 ya verificado en el entorno Linux CachyOS del usuario), prepara el shell lateral (`Proyectos` / `Calendario`) para la Fase 2 y asegura cumplimiento del Principio VI.
- **Alternatives considered**:
  - Librerías pesadas de estado global (Redux): Rechazado por innecesario en Fase 1; hooks tipados sobre comandos Tauri mantienen el flujo simple y predecible.
