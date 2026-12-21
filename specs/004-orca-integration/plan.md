# Implementation Plan: Integración con Orca (Worktrees, Agentes y Estado en Vivo)

**Branch**: `004-orca-integration` | **Date**: 2026-12-21 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/004-orca-integration/spec.md`

## Summary

Añadir al backend Tauri v2 un módulo `orca_cli` que resuelve de forma segura el CLI oficial de Orca (`ORCA_CLI_COMMAND` o `orca-ide`/shim, rechazando `/usr/bin/orca`), ejecuta comandos con `--json` mediante `Command` con argumentos en array y parsea respuestas tolerantes. Se añade SQLite v4 con `task_orca_links` (vínculo 1:1 tarea↔worktree/agente), repositorio y servicio de dominio para registrar carpetas de proyecto, crear worktrees, lanzar agentes con contexto y refrescar estados desde `worktree ps --json`. `TaskDto` se enriquece con `orcaLink` (LEFT JOIN) y el frontend muestra insignias de estado en `TaskChip`, acciones Orca en `TaskDetailDrawer` y refresco periódico en `CalendarWorkspace`.

## Technical Context

**Language/Version**: Rust `1.100.1` (edición 2021) + TypeScript `5.7` (`strict: true`) / React `19`

**Primary Dependencies**: Sin dependencias nuevas respecto a 003 (usa `serde_json`, `rusqlite`, `uuid`, `chrono`, `thiserror`; proceso hijo estándar de Rust y `reqwest` solo si 003 lo añadió). Cero dependencias npm nuevas.

**Storage**: SQLite local (`mondey_codefy.db`, migración `004_create_orca_links.sql`, `PRAGMA user_version = 4`) con `task_orca_links` y FK en cascada a `tasks`/`projects`.

**Testing**: `cargo test` con `OrcaCli::with_binary` apuntando a scripts ejecutables falsos en `tempfile::tempdir` (sin tocar el Orca real), pruebas de resolución segura de binario, parser JSON, servicio y migración v4; `vitest` + Testing Library para `TaskChip`, `TaskDetailDrawer` y flujo integrado en `CalendarWorkspace`.

**Target Platform**: Escritorio Linux primario (Tauri v2), multiplataforma.

**Project Type**: `desktop-app` (Rust Core + React WebView).

**Performance Goals**: Llamadas Orca simuladas `< 2 s`; refresco de estado desde `worktree ps --json` `< 1 s`; UI no bloqueante con estados de carga en panel.

**Constraints**: Nunca invocar `/usr/bin/orca`; argumentos en array sin shell; `--json` siempre; sin secretos en prompts/errores; `capabilities/default.json` intacto; `strict: true` sin `any`; 100% funcional offline cuando no hay CLI (errores controlados).

**Scale/Scope**: Un usuario local; una fila de vínculo Orca por tarea; 3 agentes soportados (`claude`, `codex`, `opencode`); refresco manual + polling ligero cada 15 s.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principio de la Constitución | Evaluación Pre-Diseño | Evaluación Post-Diseño | Evidencia en este Plan |
| :--- | :--- | :--- | :--- |
| **I. Calendario como Superficie Central** | PASS | PASS | El estado Orca se refleja como insignia en `TaskChip` del calendario y en la bandeja/drawer; las acciones parten de la tarea seleccionada. |
| **II. Todo Proyecto Vinculado a una Carpeta y a Orca** | PASS | PASS | Todo worktree se crea desde la carpeta `canonical_path` del proyecto registrada en Orca; el binario se resuelve con `ORCA_CLI_COMMAND`/`orca-ide`/shim y jamás `/usr/bin/orca`; todos los comandos usan `--json`. |
| **III. Arquitectura Local-First con Sincronización MCP Bidireccional** | PASS | PASS | `task_orca_links` y `tasks` viven en SQLite local; si Orca no está disponible la app sigue operando y solo las acciones Orca reportan error controlado. |
| **IV. Frontera Estricta Tauri v2** | PASS | PASS | El frontend nunca ejecuta procesos; solo invoca comandos tipados `orca_*`. No se añaden capabilities. |
| **V. Seguridad de Credenciales y Aislamiento de Secretos (NON-NEGOTIABLE)** | PASS | PASS | Los prompts se construyen solo con datos de la tarea/proyecto; errores de CLI se truncan/redactan; nunca se pasan variables de entorno secretas al frontend. |
| **VI. Entrega Incremental Guiada por Especificación y Verificación** | PASS | PASS | Artefactos Spec-Kit completos (`spec/plan/research/data-model/contracts/quickstart/tasks`); olas con propiedad exclusiva y gates completos al cierre. |

## Project Structure

### Documentation (this feature)

```text
specs/004-orca-integration/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── orca-cli.md
│   └── tauri-ipc.md
└── tasks.md
```

### Source Code (repository root — archivos nuevos/modificados en 004)

```text
src-tauri/src/
├── error.rs                                  # [MOD] errores ORCA_*
├── lib.rs                                    # [MOD] registro comandos orca
├── db/
│   ├── mod.rs                                # [MOD] migración v4 + pub mod orca_repo
│   ├── migrations/004_create_orca_links.sql  # [NEW] task_orca_links + índice
│   ├── orca_repo.rs                          # [NEW] CRUD vínculos tarea↔Orca
│   └── tasks_repo.rs                         # [MOD] LEFT JOIN task_orca_links -> TaskDto.orcaLink
├── services/
│   ├── mod.rs                                # [MOD] pub mod orca_cli / orca_service
│   ├── orca_cli.rs                           # [NEW] resolver binario + runner JSON + tests
│   └── orca_service.rs                       # [NEW] registro, worktree, agentes, refresh + tests
└── commands/
    ├── mod.rs                                # [MOD] pub mod orca
    └── orca.rs                               # [NEW] 4 comandos Tauri
src/
├── types/
│   ├── project.ts                            # [MOD] CommandErrorCode ORCA_*
│   ├── task.ts                               # [MOD] TaskDto.orcaLink opcional
│   └── orca.ts                               # [NEW] DTOs, catálogos agentes/estados
├── lib/orca-ipc.ts                           # [NEW] wrappers IPC Orca
├── components/
│   ├── calendar/TaskChip.tsx                 # [MOD] insignia estado Orca
│   ├── calendar/TaskDetailDrawer.tsx         # [MOD] sección Orca y acciones
│   └── calendar/CalendarWorkspace.tsx        # [MOD] handlers + refresco periódico
└── __tests__/orca-integration.test.tsx       # [NEW] tests integración UI
```

**Structure Decision**: `orca_cli.rs` encapsula resolución de binario y ejecución segura; `orca_service.rs` implementa dominio y persiste en `db::orca_repo`; `commands/orca.rs` expone IPC; `TaskDto` integra el vínculo vía LEFT JOIN para que cualquier vista existente lo reciba sin llamadas N+1.

## Complexity Tracking

Sin violaciones. Riesgo controlado: variaciones de formato JSON del CLI Orca entre versiones; se mitiga con parser flexible documentado en `contracts/orca-cli.md` y pruebas con scripts falsos que reproducen las formas esperadas.
