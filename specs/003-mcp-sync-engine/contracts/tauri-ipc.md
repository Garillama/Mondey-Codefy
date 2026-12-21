# Contract: Tauri v2 IPC (`003-mcp-sync-engine`)

Extiende los contratos de 001/002 sin modificar los 9 comandos de proyectos ni los 8 de tareas. Añade 7 comandos en `src-tauri/src/commands/sync.rs` y wrappers en `src/lib/sync-ipc.ts`.

## 1. Tipos TypeScript (`src/types/sync.ts`)

```ts
import type { CommandErrorCode } from './project';

export type McpTransportKind = 'stdio' | 'http';

export interface McpServerSummaryDto {
  serverName: string;
  transport: McpTransportKind;
  configured: boolean;
  command: string | null; // ejecutable/comando, sin args ni env
  url: string | null;     // URL sin credenciales embebidas
  envKeys: string[];      // solo nombres de variables de entorno, nunca valores
}

export interface McpToolSummaryDto {
  name: string;
  description: string | null;
}

export interface McpServerCheckDto {
  serverName: string;
  connected: boolean;
  protocolVersion: string | null;
  serverInfoName: string | null;
  toolCount: number;
  tools: McpToolSummaryDto[];
  message: string | null; // error/success redactado
}

export type SyncProvider = 'teable';
export type SyncDirection = 'pull' | 'push' | 'both';
export type SyncRunStatus = 'success' | 'partial' | 'error';

export interface ProjectSyncBindingDto {
  projectId: string;
  projectName: string;
  provider: SyncProvider;
  serverName: string;
  remoteBaseId: string | null;
  remoteTableId: string | null;
  remoteViewId: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface SaveSyncBindingInput {
  projectId: string;
  provider: SyncProvider;
  serverName: string;
  remoteBaseId?: string | null;
  remoteTableId?: string | null;
  remoteViewId?: string | null;
}

export interface SyncProjectInput {
  projectId: string;
  direction: SyncDirection;
}

export interface SyncRunSummaryDto {
  id: string;
  projectId: string;
  provider: SyncProvider;
  direction: SyncDirection;
  status: SyncRunStatus;
  pulled: number;
  pushed: number;
  createdRemote: number;
  updatedRemote: number;
  createdLocal: number;
  updatedLocal: number;
  skipped: number;
  errorCount: number;
  errors: string[];
  startedAt: string;
  finishedAt: string | null;
}
```

### Extensión de `CommandErrorCode` (`src/types/project.ts` y `src-tauri/src/error.rs`)

Se añaden conservando los existentes:
- `'MCP_CONFIG_ERROR'`: configuración MCP ausente/malformada o servidor no encontrado.
- `'MCP_CONNECTION_ERROR'`: fallo al lanzar/conectar con el servidor MCP o timeout.
- `'MCP_PROTOCOL_ERROR'`: respuesta JSON-RPC inválida o error reportado por el servidor.
- `'SYNC_BINDING_NOT_FOUND'`: vínculo de sincronización inexistente.
- `'SYNC_ERROR'`: error de dominio/sincronización no clasificado.

Mensajes en español; cualquier texto de error debe salir redactado de secretos.

## 2. Comandos Tauri (`commands::sync`)

| Comando Tauri | Argumentos (`camelCase`) | Retorno | Reglas |
| :--- | :--- | :--- | :--- |
| `list_mcp_servers` | `{}` | `McpServerSummaryDto[]` | Lee la configuración local y lista servidores **sin valores sensibles**. Si el archivo falta devuelve `[]`; si está malformado devuelve `MCP_CONFIG_ERROR`. |
| `check_mcp_server` | `{ serverName: string }` | `McpServerCheckDto` | Localiza el servidor, crea el transporte (`stdio`/`http`) y ejecuta `initialize` + `tools/list` con timeout. `connected=false` + `message` redactado si falla (no necesariamente error IPC) o error `MCP_CONFIG_ERROR` si el servidor no existe. |
| `list_project_bindings` | `{}` | `ProjectSyncBindingDto[]` | Lista vínculos con `projectName` (`JOIN projects`), ordenados por proyecto. Sin secretos. |
| `save_project_binding` | `{ input: SaveSyncBindingInput }` | `ProjectSyncBindingDto` | UPSERT validado (proyecto existente, provider `'teable'`, `serverName` no vacío). |
| `delete_project_binding` | `{ projectId: string }` | `void` (`null`) | Elimina el vínculo; `SYNC_BINDING_NOT_FOUND` si no existía. |
| `sync_project_tasks` | `{ input: SyncProjectInput }` | `SyncRunSummaryDto` | Requiere vínculo existente (`SYNC_BINDING_NOT_FOUND` si falta); ejecuta `pull`/`push`/`both` con las herramientas MCP Teable y persiste la corrida en `sync_runs`. Los errores remotos parciales se reflejan en `errors[]`/`errorCount`/`status` sin lanzar necesariamente error IPC; errores de configuración/conexión inicial sí pueden devolver `MCP_CONNECTION_ERROR`/`MCP_CONFIG_ERROR` o una corrida `error` persistida. |
| `list_sync_runs` | `{ projectId?: string }` | `SyncRunSummaryDto[]` | Devuelve corridas (filtradas por proyecto si se indica) ordenadas por `startedAt DESC`, con `errors` separados desde `error_summary` y redactados. |

## 3. Herramientas MCP Teable utilizadas (`tools/call`)

El backend debe llamar por JSON-RPC 2.0 (`params: { name, arguments }`) y parsear `result.content[0].text` como JSON:

- `teable_get_records`: `{ tableId?, viewId?, take?: 200, fieldKeyType: 'name', cellFormat: 'json' }` (pasar `tableId`/`viewId` solo si el binding los define; `take: 200`).
- `teable_create_records`: `{ records: [{ fields }], fieldKeyType: 'name', typecast: true, tableId? }`.
- `teable_update_records`: `{ records: [{ id, fields }], fieldKeyType: 'name', typecast: true, tableId? }`.
- Si `result.isError === true` o `error` JSON-RPC existe → error de operación redactado.

## 4. Capabilities Tauri v2

No se añade ningún permiso a `src-tauri/capabilities/default.json` (se conserva `core:default` + `dialog:allow-open`). Todo acceso a archivos de configuración, procesos hijos MCP y HTTP queda en Rust.
