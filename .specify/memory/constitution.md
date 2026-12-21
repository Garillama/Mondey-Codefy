# Mondey-Codefy Constitution

## Core Principles

### I. Calendario como Superficie Central (Calendar-First UX)
Toda tarea, entregable o bloque de trabajo DEBE poder visualizarse, filtrarse y reprogramarse desde una interfaz de calendario interactiva (vistas de Mes, Semana, Día y Agenda). Queda prohibido diseñar listas de tareas desconectadas del tiempo: las tareas sin fecha de entrega asignada DEBEN mostrarse en una bandeja lateral ("Sin programar") desde la cual puedan arrastrarse directamente al calendario para asignarles fecha.
- **Racional:** El propósito central de Mondey-Codefy es gestionar la carga real de trabajo sobre el calendario diario/semanal y evitar que los tickets queden ocultos en tablas planas.

### II. Todo Proyecto Vinculado a una Carpeta y a Orca (Workspace-Bound Projects)
Cada proyecto o fuente de tareas (por ejemplo, una base o tabla de Teable, Jira o proyecto local) DEBE poder vincularse explícitamente a una ruta de directorio local (`folder_path`), distinguiendo entre repositorios Git y carpetas nativas. Toda operación sobre workspaces, worktrees aislados, referencias de tickets o lanzamiento de agentes de IA DEBE ejecutarse mediante el CLI oficial de Orca (`orca ... --json`), resolviendo de forma segura el binario (`ORCA_CLI_COMMAND` o `orca-ide` en Linux fuera de Orca, nunca `/usr/bin/orca` del lector de pantalla GNOME).
- **Racional:** Unificar planificación (calendario) y ejecución (código y agentes en `stablyai/orca`) sin reinventar gestores de worktrees ni emuladores de terminal propios.

### III. Arquitectura Local-First con Sincronización MCP Bidireccional
Una base de datos SQLite local gestionada por el backend en Rust ES la fuente inmediata de lectura para la interfaz gráfica, garantizando arranque instantáneo y operación sin bloqueo de red. Los proveedores externos de tareas DEBEN integrarse mediante el estándar **Model Context Protocol (MCP)** (`stdio` JSON-RPC 2.0 o `Streamable HTTP`), pudiendo importar configuraciones existentes como `~/.gemini/config/mcp_config.json` sin acoplar el núcleo del sistema a una única API REST propietaria. Toda edición realizada en el calendario (reprogramar fecha por *drag & drop*, cambiar estado/prioridad o crear tarea) DEBE guardarse localmente y sincronizarse de forma trazable hacia el servidor MCP origen, conservando el cambio local y notificando claramente si ocurre un error remoto.
- **Racional:** Evitar latencia al navegar el calendario y permitir que cualquier herramienta conectada por MCP (actual o futura) alimente el mismo flujo de trabajo.

### IV. Frontera Estricta Tauri v2: Rust Seguro en Backend, React Tipado en Frontend
El backend nativo (`src-tauri` en Rust) es el único responsable de la persistencia en SQLite, acceso al sistema de archivos, manejo de variables de entorno/secretos y ejecución de subprocesos (`orca` CLI y servidores MCP `stdio`). El frontend (`src` en React + TypeScript con `strict: true`) se limita exclusivamente a la capa visual, interacción del calendario y estado de presentación; el uso de `any` está prohibido salvo justificación documentada. Toda comunicación Frontend ↔ Backend DEBE cruzar comandos/eventos de Tauri v2 con contratos tipados en ambos extremos y *capabilities* de mínimo privilegio (nunca exponer ejecución de shell arbitraria al frontend).
- **Racional:** Aprovechar el bajo consumo de memoria y la seguridad de tipos de Rust junto con la agilidad de React en la interfaz sin abrir vectores de ejecución insegura.

### V. Seguridad de Credenciales y Aislamiento de Secretos (NON-NEGOTIABLE)
Ningún token, clave de API o Personal Access Token (como `TEABLE_API_KEY` o `ATLASSIAN_API_TOKEN`) DEBE enviarse al frontend React, imprimirse en logs/consola ni almacenarse dentro del repositorio Git. El backend en Rust DEBE leer credenciales únicamente desde configuraciones locales fuera del control de versiones o desde el llavero del sistema operativo, redactando cualquier secreto antes de devolver mensajes de error por IPC.
- **Racional:** Los servidores MCP manejan tokens con permisos de lectura y escritura sobre tableros de producción de Codefy.

### VI. Entrega Incremental Guiada por Especificación y Verificación (NON-NEGOTIABLE)
Ningún módulo de código DEBE construirse "de un jalón" ni fuera del flujo de Spec-Kit (`Specify → Plan → Tasks → Implement`). Cada fase funcional DEBE definirse en su propia especificación (`specs/NNN-nombre/`), aprobarse antes de implementar y cerrar únicamente cuando compile y pase sus verificaciones (`cargo check` / `cargo test` en Rust y `pnpm typecheck` / tests en TypeScript) sin errores.
- **Racional:** Mantener control total del diseño desde el inicio, reducir retrabajo y asegurar que cada bloque funcione antes de conectar el siguiente.

## Stack Tecnológico y Arquitectura Base

- **Runtime de Escritorio y Backend:** **Tauri v2** con **Rust** (`cargo` / `rustc` estable), `tokio` para concurrencia y manejo asíncrono de procesos hijos (MCP `stdio` y `orca` CLI), SQLite embebido (`rusqlite` o `sqlx` con migraciones versionadas) y serialización tipada con `serde` / `serde_json`.
- **Frontend:** **React + TypeScript (`strict: true`) + Vite** gestionado con **`pnpm`**, estilizado con **Tailwind CSS** y componentes accesibles (`shadcn/ui` / Radix UI), más un motor de calendario interactivo con soporte de *drag & drop* para vistas de Mes, Semana, Día y Agenda.
- **Integración MCP:** Cliente MCP en Rust sobre JSON-RPC 2.0 (`stdio` y `Streamable HTTP`), compatible con la lectura de servidores declarados en `~/.gemini/config/mcp_config.json` (comenzando con `teable`).
- **Integración Orca:** Puente en Rust sobre el CLI de `stablyai/orca` con bandera `--json` (`repo list`, `repo add [--kind folder]`, `worktree ps`, `worktree create`, `worktree set`, `reference add`, `agent launch`).
- **Convenciones de Idioma y Git:** Interfaz de usuario, documentos de Spec-Kit y mensajes de commit (Conventional Commits en español, ej. `docs(spec): define constitución del proyecto`, `feat(calendario): ...`) en **español**; identificadores de código fuente y esquema SQL en **inglés** consistente.

## Hoja de Ruta Incremental (Fases Autorizadas)

El producto se construirá estrictamente por partes independientes y verificables:

1. **`001-projects-and-folders`:** Base de la aplicación Tauri v2 (Rust + React/TS) + base de datos SQLite local + gestión de Proyectos vinculados a carpetas del sistema de archivos (validación de ruta, detección de repositorio Git vs carpeta normal).
2. **`002-calendar-task-manager`:** Vista principal de Calendario (Mes, Semana, Día, Agenda) + bandeja de tareas sin fecha + CRUD local de tareas, estados, prioridades, notas y reprogramación mediante *drag & drop*.
3. **`003-mcp-sync-engine`:** Cliente MCP en Rust + descubrimiento/conexión con el servidor MCP de Teable (y futuros MCPs) + sincronización bidireccional entre las tablas remotas y el calendario local.
4. **`004-orca-integration`:** Integración completa con `orca` CLI para registrar/abrir la carpeta de un proyecto en Orca, crear o retomar un worktree desde cualquier tarea del calendario, lanzar un agente con el contexto de la tarea y reflejar el estado de Orca en vivo en el calendario.

## Governance

Esta Constitución tiene precedencia sobre cualquier decisión ad-hoc durante el desarrollo de `Mondey-Codefy`.
- **Aprobación por etapas:** Ninguna fase pasará a implementación sin contar con `spec.md`, `plan.md` y `tasks.md` revisados.
- **Procedimiento de enmienda:** Cualquier modificación a los principios, al stack base o a las reglas de seguridad DEBE documentarse primero actualizando `.specify/memory/constitution.md`, justificando el impacto e incrementando la versión bajo Versionado Semántico (`MAJOR` para cambios incompatibles de gobernanza/principios, `MINOR` para nuevos principios o secciones, `PATCH` para aclaraciones editoriales).
- **Revisión de cumplimiento:** Todo `plan.md` generado con Spec-Kit DEBE incluir una sección *Constitution Check* verificando explícitamente el cumplimiento de los Principios I al VI.

**Version**: 1.0.0 | **Ratified**: 2026-12-21 | **Last Amended**: 2026-12-21
