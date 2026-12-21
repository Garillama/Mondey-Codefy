# Implementation Plan: Motor de Sincronización MCP Bidireccional

**Branch**: `003-mcp-sync-engine` | **Date**: 2026-12-21 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/003-mcp-sync-engine/spec.md`

## Summary

Añadir al backend Tauri v2 un cliente MCP en Rust sobre JSON-RPC 2.0 para transportes `stdio` y `Streamable HTTP`, lectura segura de la configuración local `~/.gemini/config/mcp_config.json`, redacción obligatoria de secretos (Principio V), persistencia SQLite v3 de vínculos proyecto↔tabla (`project_sync_bindings`) y corridas auditables (`sync_runs`), mapeo canónico Teable↔Mondey y servicio de sincronización bidireccional (`pull`/`push`/`both`) tolerante a fallos. En el frontend React 19 + TypeScript se añade la sección **Sincronización** para descubrir/probar servidores, gestionar vínculos y disparar sincronizaciones con reporte de resultados.

## Technical Context

**Language/Version**: Rust `1.100.1` (edición 2021) en `src-tauri` + TypeScript `5.7` (`strict: true`) con React `19` en `src`

**Primary Dependencies**: Las existentes (Tauri v2, `rusqlite` 0.32 bundled, `chrono`, `uuid`, `serde`, `serde_json`, `thiserror`) + cliente HTTP bloqueante en Rust (`reqwest` con `blocking`, `json`, `rustls-tls`) para `Streamable HTTP`; cero dependencias npm nuevas. `node` del sistema solo se invoca como proceso hijo del servidor MCP `stdio` configurado por el usuario.

**Storage**: SQLite local (`mondey_codefy.db`, migración `003_create_sync_tables.sql`, `PRAGMA user_version = 3`) con tablas `project_sync_bindings` y `sync_runs`; `tasks.external_source`/`external_id` ya existen desde la migración 002.

**Testing**: `cargo test` en Rust con transportes MCP simulados (`MockTransport`), fixtures de respuestas Teable, pruebas de redacción de secretos, repositorio SQLite en memoria y servicio de sincronización; `vitest` + Testing Library en frontend con `sync-ipc` y `tauri` simulados; `cargo check`, `pnpm typecheck`, `pnpm test --run`, `pnpm build`.

**Target Platform**: Escritorio Linux primario (Tauri v2), multiplataforma.

**Project Type**: `desktop-app` (Rust Core + React WebView).

**Performance Goals**: Listado de servidores `< 1 s`; prueba de conexión simulada `< 2 s`; sincronización de 50 tareas `< 2 s` (`SC-003`); arranque de la app sin bloqueo de red.

**Constraints**: 100% local-first; credenciales solo en backend y nunca en IPC/logs/Git; no añadir permisos Tauri nuevos (`capabilities/default.json` intacto); `strict: true` sin `any`; sin shell abierto al frontend; 1 agente por archivo en cada ola.

**Scale/Scope**: Un usuario local; servidores MCP de `mcp_config.json` (Teable `stdio` y HTTP genéricos); una tabla remota por proyecto; síncronizaciones manuales por proyecto; cientos/miles de tareas SQLite.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principio de la Constitución | Evaluación Pre-Diseño | Evaluación Post-Diseño | Evidencia en este Plan |
| :--- | :--- | :--- | :--- |
| **I. Calendario como Superficie Central** | PASS | PASS | Las tareas sincronizadas siguen viviendo en el calendario y bandeja “Sin programar”; no se crean listas desconectadas del tiempo. |
| **II. Todo Proyecto Vinculado a una Carpeta y a Orca** | PASS | PASS | El vínculo de sincronización referencia obligatoriamente un `project_id` existente y respeta `ON DELETE CASCADE`; la integración Orca queda para 004. |
| **III. Arquitectura Local-First con Sincronización MCP Bidireccional** | PASS | PASS | SQLite sigue siendo la fuente inmediata; el motor MCP en Rust soporta `stdio` y `Streamable HTTP`, sincroniza `pull`/`push`/`both` y conserva cambios locales ante fallos remotos. |
| **IV. Frontera Estricta Tauri v2** | PASS | PASS | Todo acceso a archivos de config, variables de entorno, subprocesos MCP y HTTP ocurre en Rust; el frontend solo consume comandos tipados. No se añaden capabilities. |
| **V. Seguridad de Credenciales y Aislamiento de Secretos (NON-NEGOTIABLE)** | PASS | PASS | La configuración se lee solo en Rust; los DTOs exponen únicamente nombres de llaves/metadatos; un redactor elimina secretos de errores, stderr y resúmenes persistidos. Cero tokens en código, repo, UI o logs. |
| **VI. Entrega Incremental Guiada por Especificación y Verificación** | PASS | PASS | Se generan `spec.md`, `plan.md`, `research.md`, `data-model.md`, `contracts/`, `quickstart.md` y `tasks.md`; cada ola pasa gates `cargo check`/`cargo test`/`pnpm typecheck`/`pnpm test --run` y `pnpm build` al cierre. |

## Project Structure

### Documentation (this feature)

```text
specs/003-mcp-sync-engine/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── tauri-ipc.md
└── tasks.md
```

### Source Code (repository root — archivos nuevos/modificados en 003)

```text
src-tauri/
├── Cargo.toml                                   # [MOD] reqwest blocking/json/rustls
└── src/
    ├── error.rs                                 # [MOD] errores MCP/SYNC
    ├── lib.rs                                   # [MOD] registro de comandos sync
    ├── db/
    │   ├── mod.rs                               # [MOD] migración v3 + pub mod sync_repo
    │   ├── migrations/
    │   │   └── 003_create_sync_tables.sql       # [NEW] project_sync_bindings + sync_runs
    │   └── sync_repo.rs                         # [NEW] CRUD binding y corridas
    ├── mcp/
    │   ├── mod.rs                               # [NEW] exports mcp
    │   ├── config.rs                            # [NEW] lectura mcp_config + redacción
    │   ├── protocol.rs                          # [NEW] JSON-RPC 2.0 / DTOs
    │   ├── transport.rs                         # [NEW] Stdio + Streamable HTTP
    │   └── client.rs                            # [NEW] McpClient (initialize/tools)
    ├── services/
    │   ├── mod.rs                               # [MOD] exports
    │   ├── teable_mapper.rs                     # [NEW] mapeo canónico + tests
    │   └── sync_service.rs                      # [NEW] bindings + sync + tests
    └── commands/
        ├── mod.rs                               # [MOD] pub mod sync
        └── sync.rs                              # [NEW] 7 comandos Tauri
src/
├── App.tsx                                      # [MOD] sección sync
├── types/
│   ├── project.ts                               # [MOD] CommandErrorCode MCP/SYNC
│   ├── sync.ts                                  # [NEW] DTOs sync
│   └── task.ts                                  # [MOD] TaskDto.orcaLink? (004) / sin cambios en 003
├── lib/
│   └── sync-ipc.ts                              # [NEW] wrappers IPC
├── components/
│   ├── layout/
│   │   └── AppShell.tsx                         # [MOD] nav Sincronización
│   └── sync/
│       └── SyncWorkspace.tsx                    # [NEW] UI de sincronización
└── __tests__/
    └── sync-view.test.tsx                       # [NEW] tests integración UI
```

**Structure Decision**: Se mantiene la arquitectura de dos capas Tauri v2 y se añade un módulo `mcp/` aislado (config, protocolo, transporte, cliente) y un servicio de dominio `sync_service.rs` que depende de repositorios SQLite y del cliente MCP abstracto para poder probarse con transportes simulados sin credenciales reales.

## Complexity Tracking

Sin violaciones a la Constitución. El único riesgo operativo es la disponibilidad de red/crates para `reqwest`; el plan alternativo es usar el cliente HTTP ya transitivo de Tauri o un transporte HTTP mínimo con timeout, manteniendo siempre la interfaz `McpTransport`. Las pruebas automatizadas no requieren internet ni credenciales reales.
