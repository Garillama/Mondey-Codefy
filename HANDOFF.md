# Handoff Completo de Coordinación y Planificación — Mondey-Codefy (OpenCode Go = Planner + Orquestador)

**Fecha de transferencia:** 2026-12-21  
**Nuevo Planner y Coordinador Principal:** **OpenCode (suscripción OpenCode Go)** *(reemplaza temporalmente a Antigravity / Gemini Carbon por límite de cuota)*  
**Repositorio:** `/home/alanrichard/orca/Mondey-Codefy` (rama `main`)  
**Workspace en Orca:** `id:36b2b529-0026-46a4-bc79-4f0e23dd73c2::/home/alanrichard/orca/Mondey-Codefy` (`identity:wt2:local:b0e4a921-52d2-48a2-a2dd-2bdf6ebc621f`)

---

## 1. Tu Nuevo Rol (OpenCode Go = Planner / Coordinador de Orquestación)

Por indicación expresa del usuario, **tú (OpenCode usando modelos `opencode-go/*`) asumes ahora el rol completo de Planner / Coordinador** que antes tenía Gemini Carbon:
1. **Planificas** las fases con **GitHub Spec-Kit (`specify` CLI v1.4.9, `.specify/` y `.agents/skills/speckit-*`)**.
2. **Orquestas y despachas** las tareas a los demás agentes instalados en Orca (`claude` = Claude Sonnet, `codex` = ChatGPT, y workers `opencode` con `opencode-go/*` para boilerplate), entregándoles **contratos cerrados** y respetando **1 solo agente por archivo**.
3. **Revisas los `git diff`** al terminar cada ola y ejecutas los **checkpoints de verificación** antes de avanzar a la siguiente ola:
   ```bash
   cargo check --manifest-path src-tauri/Cargo.toml && \
   cargo test --manifest-path src-tauri/Cargo.toml && \
   pnpm typecheck && \
   pnpm test --run && \
   pnpm build
   ```

### Cómo usar Orca CLI para orquestar a `claude` y `codex` desde aquí
- **Ejecutable obligatorio en esta máquina Linux:** usa `$ORCA_CLI_COMMAND` si está definido, o `/home/alanrichard/.config/orca/linux-orca-cli-shim/orca` (o `orca-ide`). **NUNCA** ejecutes `/usr/bin/orca` (es el lector de pantalla de GNOME).
- **Guías oficiales integradas (cárgalas primero antes de despachar workers):**
  ```bash
  /home/alanrichard/.config/orca/linux-orca-cli-shim/orca skills get orchestration
  /home/alanrichard/.config/orca/linux-orca-cli-shim/orca skills get orchestration --reference references/parallel-start.md
  /home/alanrichard/.config/orca/linux-orca-cli-shim/orca skills get orca-cli
  ```
- **Agentes disponibles verificados en este Orca (`orca agent installed --json`):**
  - `claude` → **Claude Sonnet** (Executor principal: Rust `src-tauri/`, SQLite, migraciones, servicios de dominio, estado complejo React en `CalendarWorkspace.tsx` y `App.tsx`).
  - `codex` → **ChatGPT** (Executor secundario: componentes UI en React 19 + Tailwind CSS v4, diálogos/drawers/vistas del calendario y tests de integración frontend en Vitest).
  - `opencode` → **OpenCode Go (`opencode-go/deepseek-v4.1-flash`, configurado en `./opencode.json`)** (Coordinador/Planner actual + boilerplate rápido, DTOs cerrados y utilidades puras).
  - *(No uses `antigravity` por ahora porque el usuario está cuidando su límite de cuota de Gemini).*
- **Ejemplo para despachar un worker supervisado sobre este mismo workspace:**
  Escribe primero la especificación de la tarea en un archivo temporal (ej. `/tmp/spec-t005.md`, **nunca uses heredocs `<<`**) terminando con `Placement: this machine (local), the user named it.`, y ejecuta:
  ```bash
  /home/alanrichard/.config/orca/linux-orca-cli-shim/orca orchestration worker-start \
    --environment local \
    --worktree "identity:wt2:local:b0e4a921-52d2-48a2-a2dd-2bdf6ebc621f" \
    --agent claude \
    --spec-file /tmp/spec-t005.md \
    --json
  ```

---

## 2. Contexto Completo del Producto `Mondey-Codefy`

Aplicación nativa de escritorio en **Tauri v2 (Rust + React 19 / TypeScript `strict: true` / Tailwind CSS v4)** para:
1. Gestionar todas las tareas del usuario mediante un **Calendario interactivo** (Mes, Semana, Día, Agenda + bandeja lateral *"Sin programar"* con *drag & drop*).
2. Vincular cada **Proyecto** a una **carpeta local** (detectando repositorios Git, ramas, repos vacíos sin commits y *worktrees* `gitdir:` de Orca).
3. Conectar proveedores de tareas vía **MCP** (el servidor MCP local de **Teable** para `https://seguimiento.codefy.com.mx/api`, Base `bsedsQEOwSGYjuRDRPZ`, ya está creado y funcionando en `/home/alanrichard/.gemini/config/mcp/teable-mcp.mjs` y configurado en `/home/alanrichard/.gemini/config/mcp_config.json` — **Principio V NON-NEGOTIABLE:** jamás exponer ni imprimir tokens/API keys en frontend, logs ni Git).
4. Conectarse en la Fase 4 con **Orca** (`orca ... --json`) para abrir carpetas, crear *worktrees* desde una tarea del calendario y lanzar agentes con el contexto de la tarea.

---

## 3. Estado Actual Exacto en Git (`main`)

1. **`6d364c2`** — Constitución v1.0.0 en `.specify/memory/constitution.md` (6 principios + 4 fases incrementales).
2. **`566d7f4` + `7c0cdeb`** — **Fase 1 (`001-projects-and-folders`) 100% implementada y verificada**:
   - Rust (`src-tauri/src/`): `error.rs`, `db/mod.rs` (`rusqlite` bundled WAL, `PRAGMA user_version = 1`), `001_create_projects.sql`, `projects_repo.rs`, `folder_inspector.rs`, `project_service.rs`, `commands/projects.rs`, `lib.rs` (`9/9` tests en `cargo test`).
   - React (`src/`): `AppShell.tsx`, `ProjectList.tsx`, `ProjectCard.tsx`, `ProjectFormDialog.tsx`, `DeleteProjectDialog.tsx`, `CalendarPlaceholder.tsx`, `src/lib/tauri.ts`, `src/types/project.ts` (`3/3` tests en Vitest + `pnpm build` OK).
3. **`b75467a`** — **Fase 2 (`002-calendar-task-manager`) 100% especificada y planeada** en `specs/002-calendar-task-manager/`:
   - `spec.md`: 4 historias de usuario aprobadas por el usuario.
   - `research.md`: calendario modular propio en React 19 + Tailwind v4 con HTML5 *Drag & Drop* (cero dependencias npm nuevas) y fechas locales `YYYY-MM-DD` sin desfase UTC.
   - `data-model.md`: tabla `tasks` (`ON DELETE CASCADE` a `projects`), 7 estados (`todo`, `in_progress`, `in_review`, `done`, `blocked`, `missing_material`, `cancelled`) y 4 prioridades (`critical`, `high`, `medium`, `low`) idénticos a Teable.
   - `contracts/tauri-ipc.md`: `TaskDto` (`JOIN projects`) y 8 comandos Tauri (`list_tasks`, `get_task`, `create_task`, `update_task`, `schedule_task`, `set_task_status`, `delete_task`, `count_project_tasks`).
   - `tasks.md`: **26 tareas (`T001`–`T026`)** organizadas en **7 olas** con propiedad exclusiva de archivos (**ninguna tarea de Fase 2 ha tocado código todavía**).

---

## 4. Plan Inmediato de Ejecución para Ti (Fase 2: `T001`–`T026`)

1. **Lee** `.specify/memory/constitution.md` y `specs/002-calendar-task-manager/tasks.md` (+ `data-model.md` y `contracts/tauri-ipc.md`).
2. **Ola 1 (`T001`–`T004`, Boilerplate y Schemas cerrados):**
   - `T001`: `src-tauri/src/db/migrations/002_create_tasks.sql`
   - `T002`: `src/types/project.ts` y `src/types/task.ts`
   - `T003`: `src/lib/calendar-dates.ts` y `src/__tests__/calendar-dates.test.ts`
   - `T004`: `src/lib/tasks-ipc.ts`
   *(Puedes ejecutarlos con workers paralelos `opencode` o resolver esta ola base respetando los contratos exactos).*
3. **Ola 2 (`T005 → T006 → T007 → T008`, Cadena secuencial Rust):** despacha a **`claude`** tarea por tarea (`error.rs`+`db/mod.rs` → `tasks_repo.rs` → `task_service.rs` → `commands/tasks.rs`+`lib.rs`) y corre **Gate 1** (`cargo check && cargo test && pnpm typecheck && pnpm test --run`).
4. **Olas 3 a 7 (`T009`–`T026`):** despacha los componentes UI paralelos `[P]` a **`codex`** y el estado coordinador (`CalendarWorkspace.tsx` / `App.tsx`) a **`claude`**, corriendo el checkpoint de compilación y tests al cerrar cada ola y marcando `- [X] T0XX` en `specs/002-calendar-task-manager/tasks.md`.
5. Al terminar la Fase 2 en verde, continúa como Planner con Spec-Kit para la **Fase 3 (`003-mcp-sync-engine`)** y **Fase 4 (`004-orca-integration`)**.
