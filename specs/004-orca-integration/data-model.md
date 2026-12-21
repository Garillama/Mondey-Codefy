# Data Model: Integración Orca

**Feature**: `004-orca-integration`
**Storage Engine**: SQLite local (`mondey_codefy.db`, migración `PRAGMA user_version = 4`)

## 1. Esquema Relacional (`004_create_orca_links.sql`)

### `task_orca_links`

| Columna | Tipo SQLite | Nulo | Reglas |
| :--- | :--- | :--- | :--- |
| `id` | `TEXT PRIMARY KEY` | No | UUID v4. |
| `task_id` | `TEXT NOT NULL UNIQUE` | No | `REFERENCES tasks(id) ON DELETE CASCADE`; un vínculo por tarea. |
| `project_id` | `TEXT NOT NULL` | No | `REFERENCES projects(id) ON DELETE CASCADE`. |
| `worktree_id` | `TEXT` | Sí | Identificador completo devuelto por `worktree create`/`ps` (ej. `<repoId>::<path>`). |
| `worktree_path` | `TEXT` | Sí | Ruta absoluta del worktree. |
| `branch` | `TEXT` | Sí | Rama Git del worktree. |
| `agent_name` | `TEXT` | Sí | `claude`, `codex`, `opencode` o null si no se lanzó agente. |
| `agent_status` | `TEXT NOT NULL` | No | `CHECK (agent_status IN ('idle','running','waiting','done','failed','unknown'))`, default `'idle'`. |
| `terminal_handle` | `TEXT` | Sí | Handle/sesión devuelto por `agent launch` si existe. |
| `last_activity_at` | `TEXT` | Sí | UTC ISO-8601 de último refresco/actividad reportada. |
| `created_at` | `TEXT NOT NULL` | No | UTC ISO-8601. |
| `updated_at` | `TEXT NOT NULL` | No | UTC ISO-8601. |

Índice: `idx_task_orca_links_project_id ON task_orca_links(project_id)`.

```sql
CREATE TABLE IF NOT EXISTS task_orca_links (
  id TEXT PRIMARY KEY,
  task_id TEXT NOT NULL UNIQUE REFERENCES tasks(id) ON DELETE CASCADE,
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  worktree_id TEXT,
  worktree_path TEXT,
  branch TEXT,
  agent_name TEXT,
  agent_status TEXT NOT NULL DEFAULT 'idle' CHECK (
    agent_status IN ('idle', 'running', 'waiting', 'done', 'failed', 'unknown')
  ),
  terminal_handle TEXT,
  last_activity_at TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_task_orca_links_project_id
  ON task_orca_links(project_id);
```

## 2. DTOs (`TaskOrcaLinkDto` / `OrcaProjectLinkDto`)

```ts
export interface TaskOrcaLinkDto {
  id: string;
  taskId: string;
  projectId: string;
  worktreeId: string | null;
  worktreePath: string | null;
  branch: string | null;
  agentName: string | null;
  agentStatus: 'idle' | 'running' | 'waiting' | 'done' | 'failed' | 'unknown';
  terminalHandle: string | null;
  lastActivityAt: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface OrcaProjectLinkDto {
  projectId: string;
  projectName: string;
  canonicalPath: string;
  folderKind: 'git_repo' | 'standard_folder';
  registered: boolean;
  repoId: string | null;
}
```

`TaskDto` (de 002) añade `orcaLink?: TaskOrcaLinkDto | null` serializado camelCase; el backend lo llena con `LEFT JOIN task_orca_links` (null si no hay vínculo).

## 3. Transiciones de estado del agente

| Señal en `worktree ps --json` (case-insensitive) | `agent_status` |
| :--- | :--- |
| `working`, `running`, `busy`, `active`, `in_progress` | `running` |
| `waiting`, `needs-input`, `needs_input`, `waiting_for_input`, `blocked` | `waiting` |
| `done`, `completed`, `finished`, `success`, `succeeded`, `exited` | `done` |
| `failed`, `error`, `crashed` | `failed` |
| `idle`, `ready`, `sleeping`, `asleep`, `stopped` o sin agentes | `idle` |
| worktree no encontrado en `ps` o valor no reconocido | `unknown` |

Al lanzar un agente con `orca_launch_task_agent`, el estado se fija en `running` hasta el siguiente refresco. `last_activity_at` se actualiza en cada refresco exitoso.

## 4. Reglas de dominio

1. **Registro de proyecto**: requiere proyecto existente (`PROJECT_NOT_FOUND`), carpeta en `folder_health = 'available'` (si no, `FOLDER_NOT_FOUND` / `FOLDER_ACCESS_DENIED` según corresponda) y `canonical_path` absoluto. `repo add` usa `--kind folder` si `folder_kind == standard_folder`, `--kind git` si `git_repo`, con `--path`.
2. **Slug de worktree**: derivado de `ticket` si existe o de `title`, normalizado a minúsculas ASCII alfanumérico con guiones, máximo 32 caracteres, sufijo `-<6 primeros chars del id de tarea>` para evitar colisiones.
3. **Worktree create**: si el proyecto está archivado → `PROJECT_ARCHIVED`; si falla el CLI no se crea fila; si ya existe vínculo se actualiza la misma fila (conserva `id`/`created_at`). Si `referenceUrl` está presente debe iniciar con `http://` o `https://`; si no, `VALIDATION_ERROR` antes de crear.
4. **Agente**: whitelist `['claude', 'codex', 'opencode']`; si no hay vínculo se crea el worktree dentro de la misma operación (sin re-bloquear el mutex SQLite); `agent_name`, `agent_status='running'`, `terminal_handle` y `last_activity_at` se guardan al recibir respuesta exitosa.
5. **Refresco**: si no hay vínculos devuelve `[]` sin invocar el CLI; si el CLI falla propaga `ORCA_COMMAND_ERROR`/`ORCA_INVALID_OUTPUT`; los vínculos sin worktree encontrado pasan a `unknown` sin borrarse.
6. **Cascada**: eliminar tarea o proyecto elimina automáticamente su fila en `task_orca_links` (`ON DELETE CASCADE`, `PRAGMA foreign_keys = ON`).
