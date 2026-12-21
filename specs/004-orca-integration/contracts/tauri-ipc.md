# Contract: Tauri v2 IPC (`004-orca-integration`)

Extiende 001/002/003 conservando todos los comandos previos. Añade 4 comandos en `src-tauri/src/commands/orca.rs` y wrappers en `src/lib/orca-ipc.ts`.

## 1. Tipos TypeScript (`src/types/orca.ts`)

```ts
import type { FolderKind } from './project';

export type OrcaAgentId = 'claude' | 'codex' | 'opencode';
export type OrcaAgentStatus = 'idle' | 'running' | 'waiting' | 'done' | 'failed' | 'unknown';

export interface TaskOrcaLinkDto {
  id: string;
  taskId: string;
  projectId: string;
  worktreeId: string | null;
  worktreePath: string | null;
  branch: string | null;
  agentName: string | null;
  agentStatus: OrcaAgentStatus;
  terminalHandle: string | null;
  lastActivityAt: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface OrcaProjectLinkDto {
  projectId: string;
  projectName: string;
  canonicalPath: string;
  folderKind: FolderKind;
  registered: boolean;
  repoId: string | null;
}

export interface CreateTaskWorktreeInput {
  taskId: string;
  referenceUrl?: string | null;
}

export interface LaunchTaskAgentInput {
  taskId: string;
  agent: OrcaAgentId;
  prompt?: string | null;
}

export interface RefreshTaskLinksInput {
  taskId?: string | null;
}

export const ORCA_AGENT_OPTIONS: readonly { value: OrcaAgentId; label: string }[] = [
  { value: 'claude', label: 'Claude' },
  { value: 'codex', label: 'Codex' },
  { value: 'opencode', label: 'OpenCode' },
];

export const ORCA_AGENT_STATUS_LABELS: Record<OrcaAgentStatus, string> = {
  idle: 'Inactivo',
  running: 'En ejecución',
  waiting: 'Esperando',
  done: 'Completado',
  failed: 'Falló',
  unknown: 'Desconocido',
};
```

`src/types/task.ts` añade a `TaskDto`: `orcaLink?: TaskOrcaLinkDto | null;` (importando el tipo desde `./orca`).

### Extensión de `CommandErrorCode` (`src/types/project.ts` y `src-tauri/src/error.rs`)

- `'ORCA_CLI_NOT_FOUND'`: no hay binario Orca válido o se rechazó `/usr/bin/orca`.
- `'ORCA_COMMAND_ERROR'`: el CLI salió con código distinto de 0 o falló al ejecutarse.
- `'ORCA_INVALID_OUTPUT'`: stdout no es JSON válido o faltan campos mínimos.
- `'ORCA_TASK_LINK_NOT_FOUND'`: no existe vínculo Orca para la tarea solicitada.

Mensajes en español, stderr truncado/redactado.

## 2. Comandos Tauri (`commands::orca`)

| Comando Tauri | Argumentos (`camelCase`) | Retorno | Reglas |
| :--- | :--- | :--- | :--- |
| `orca_register_project_folder` | `{ projectId: string }` | `OrcaProjectLinkDto` | Valida proyecto/carpeta; ejecuta `repo list --json` y si falta `repo add --path <canonicalPath> --kind <git\|folder> --json`. |
| `orca_create_task_worktree` | `{ input: CreateTaskWorktreeInput }` | `TaskOrcaLinkDto` | Valida tarea/proyecto/carpeta/referenceUrl; registra repo si falta; `worktree create --name <slug> --no-parent --repo path:<canonicalPath> --json`; opcional `reference add <referenceUrl> --worktree <selector> --json`; UPSERT en `task_orca_links` estado `idle`. |
| `orca_launch_task_agent` | `{ input: LaunchTaskAgentInput }` | `TaskOrcaLinkDto` | Valida agente whitelist; asegura vínculo/worktree (lo crea si falta); construye prompt de contexto si no se provee; ejecuta `agent launch --agent <id> --worktree <selector> --prompt <texto> --json`; persiste `agentName`, `agentStatus='running'`, `terminalHandle`. |
| `orca_refresh_task_links` | `{ input?: RefreshTaskLinksInput }` | `TaskOrcaLinkDto[]` | Si no hay vínculos devuelve `[]`; ejecuta `worktree ps --json`, actualiza `worktreeId/worktreePath/branch/agentStatus/lastActivityAt` por coincidencia id/path y devuelve vínculos (filtrados por `taskId` si se indicó). |

`list_tasks` y `get_task` existentes ahora incluyen `orcaLink` (vía LEFT JOIN) sin cambiar sus firmas.

## 3. Capabilities y seguridad

- `src-tauri/capabilities/default.json` permanece intacto (`core:default`, `dialog:allow-open`).
- Nunca se expone ejecución de shell al frontend; los comandos `orca_*` solo aceptan los inputs tipados validados y construyen argumentos internamente.
- `prompt` opcional se trunca a 4000 caracteres y no incluye variables de entorno/secretos.
