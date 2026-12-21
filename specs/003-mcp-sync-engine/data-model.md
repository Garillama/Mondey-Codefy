# Data Model: Motor de Sincronización MCP Bidireccional

**Feature**: `003-mcp-sync-engine`
**Storage Engine**: SQLite local (`mondey_codefy.db`, migración `PRAGMA user_version = 3`)

## 1. Esquema Relacional (`003_create_sync_tables.sql`)

### `project_sync_bindings`

Vínculo 1:1 opcional entre un proyecto local y una fuente remota MCP.

| Columna | Tipo SQLite | Nulo | Reglas |
| :--- | :--- | :--- | :--- |
| `project_id` | `TEXT PRIMARY KEY` | No | `REFERENCES projects(id) ON DELETE CASCADE`. Un proyecto tiene a lo sumo un vínculo. |
| `provider` | `TEXT NOT NULL` | No | `CHECK (provider IN ('teable'))`. |
| `server_name` | `TEXT NOT NULL` | No | Nombre del servidor en `mcp_config.json` (ej. `teable`); `trim()`, longitud `1..=80`. |
| `remote_base_id` | `TEXT` | Sí | ID de base Teable opcional; `trim()`, null si vacío. |
| `remote_table_id` | `TEXT` | Sí | ID de tabla Teable opcional; si es null se usa el default del servidor MCP. |
| `remote_view_id` | `TEXT` | Sí | ID de vista Teable opcional. |
| `created_at` | `TEXT NOT NULL` | No | UTC ISO-8601 `YYYY-MM-DDTHH:MM:SSZ`. |
| `updated_at` | `TEXT NOT NULL` | No | UTC ISO-8601. |

Índice: `idx_project_sync_bindings_server ON project_sync_bindings(server_name)`.

### `sync_runs`

Bitácora auditable de cada sincronización ejecutada.

| Columna | Tipo SQLite | Nulo | Reglas |
| :--- | :--- | :--- | :--- |
| `id` | `TEXT PRIMARY KEY` | No | UUID v4 generado en Rust. |
| `project_id` | `TEXT NOT NULL` | No | `REFERENCES projects(id) ON DELETE CASCADE`. |
| `provider` | `TEXT NOT NULL` | No | `'teable'` por ahora. |
| `direction` | `TEXT NOT NULL` | No | `CHECK (direction IN ('pull', 'push', 'both'))`. |
| `status` | `TEXT NOT NULL` | No | `CHECK (status IN ('success', 'partial', 'error'))`. |
| `pulled` | `INTEGER NOT NULL DEFAULT 0` | No | Registros remotos leídos y procesados en `pull`. |
| `pushed` | `INTEGER NOT NULL DEFAULT 0` | No | Tareas locales enviadas al remoto (`createdRemote + updatedRemote`). |
| `created_remote` | `INTEGER NOT NULL DEFAULT 0` | No | Registros creados en Teable. |
| `updated_remote` | `INTEGER NOT NULL DEFAULT 0` | No | Registros actualizados en Teable. |
| `created_local` | `INTEGER NOT NULL DEFAULT 0` | No | Tareas locales creadas desde remoto. |
| `updated_local` | `INTEGER NOT NULL DEFAULT 0` | No | Tareas locales actualizadas desde remoto. |
| `skipped` | `INTEGER NOT NULL DEFAULT 0` | No | Registros/tareas omitidos (título vacío, fecha inválida, etc.). |
| `error_count` | `INTEGER NOT NULL DEFAULT 0` | No | Número de errores individuales. |
| `error_summary` | `TEXT` | Sí | Mensajes concatenados con `\n`, ya redactados de secretos. |
| `started_at` | `TEXT NOT NULL` | No | UTC ISO-8601. |
| `finished_at` | `TEXT` | Sí | UTC ISO-8601 al terminar. |

Índice: `idx_sync_runs_project_started ON sync_runs(project_id, started_at DESC)`.

```sql
CREATE TABLE IF NOT EXISTS project_sync_bindings (
  project_id TEXT PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
  provider TEXT NOT NULL CHECK (provider IN ('teable')),
  server_name TEXT NOT NULL,
  remote_base_id TEXT,
  remote_table_id TEXT,
  remote_view_id TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_project_sync_bindings_server
  ON project_sync_bindings(server_name);

CREATE TABLE IF NOT EXISTS sync_runs (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  provider TEXT NOT NULL,
  direction TEXT NOT NULL CHECK (direction IN ('pull', 'push', 'both')),
  status TEXT NOT NULL CHECK (status IN ('success', 'partial', 'error')),
  pulled INTEGER NOT NULL DEFAULT 0,
  pushed INTEGER NOT NULL DEFAULT 0,
  created_remote INTEGER NOT NULL DEFAULT 0,
  updated_remote INTEGER NOT NULL DEFAULT 0,
  created_local INTEGER NOT NULL DEFAULT 0,
  updated_local INTEGER NOT NULL DEFAULT 0,
  skipped INTEGER NOT NULL DEFAULT 0,
  error_count INTEGER NOT NULL DEFAULT 0,
  error_summary TEXT,
  started_at TEXT NOT NULL,
  finished_at TEXT
);

CREATE INDEX IF NOT EXISTS idx_sync_runs_project_started
  ON sync_runs(project_id, started_at DESC);
```

## 2. Configuración MCP local (fuera de SQLite y fuera del repo)

`~/.gemini/config/mcp_config.json` (o `MONDEY_MCP_CONFIG_PATH`):

- `mcpServers.<name>.command` + `args[]` + `env{}` → transporte `stdio`.
- `mcpServers.<name>.url` (+ `headers{}` opcional) → transporte `http` (Streamable HTTP).
- Los valores de `env`/`headers` se usan solo en memoria en Rust; los DTOs exponen únicamente nombres de llaves.

## 3. Mapeo canónico Teable ↔ Mondey

| Campo Teable | Campo local `tasks` | Transformación |
| :--- | :--- | :--- |
| `Elemento` | `title` | `trim()`, requerido 1..=160; si falta se **omite** el registro/tarea (incrementa `skipped`). |
| `Ticket` | `ticket` | `trim()`, vacío → `NULL`, máx 40. |
| `Notas` | `notes` | `trim()`, vacío → `NULL`, máx 4000. |
| `Estadoo` | `status` | Etiqueta Teable → valor interno (tabla abajo); desconocido → `todo` y se reporta advertencia/skip si es inválido. |
| `Prioridad` | `priority` | Etiqueta Teable → valor interno (tabla abajo); desconocido → `medium`. |
| `fecha de entrega` | `scheduled_date` | Fecha local `YYYY-MM-DD`; acepta `YYYY-MM-DD` o prefijo `YYYY-MM-DD` de timestamps ISO; vacío/inválido → `NULL`. |
| — | `start_time`/`end_time` | No existe en Teable; al jalar se conserva el horario local si la fecha no cambia; si cambia o queda `NULL`, se limpian. |
| — | `external_source`/`external_id` | Fijados a `'teable'` y `record.id` al jalar/crear remoto. |

### Catálogo de estados

| Interno (`status`) | Etiqueta Teable (`Estadoo`) |
| :--- | :--- |
| `todo` | `Sin iniciar` |
| `in_progress` | `En proceso` |
| `in_review` | `En revisión` |
| `done` | `Hecho` |
| `blocked` | `Bloqueada` |
| `missing_material` | `Falta material` |
| `cancelled` | `Cancelada` |

### Catálogo de prioridades

| Interno (`priority`) | Etiqueta Teable (`Prioridad`) |
| :--- | :--- |
| `critical` | `Critica` (sin acento en Teable; aceptar también `Crítica`) |
| `high` | `Alta` |
| `medium` | `Media` |
| `low` | `Baja` |

### Forma de respuesta remota esperada

`teable_get_records` devuelve `content[0].text` con JSON tipo:

```json
{
  "records": [
    {
      "id": "recXXXXXXXXXXXXXX",
      "fields": {
        "Elemento": "Configuración GA4",
        "Ticket": "AKP-12",
        "Estadoo": "En proceso",
        "Prioridad": "Alta",
        "fecha de entrega": "2026-12-23",
        "Notas": "Entregable"
      }
    }
  ]
}
```

`teable_create_records` debe devolver `records[0].id`; si no hay `id` se reporta error individual y no se guarda `external_id`.

## 4. Reglas de sincronización

1. **Bindings**: `save_project_binding` valida proyecto existente, proveedor `'teable'` y `server_name` presente; hace UPSERT en `project_sync_bindings`. `list_project_bindings` une con `projects.name` para contexto. `delete_project_binding` es idempotente o devuelve `SYNC_BINDING_NOT_FOUND` (se prefiere devolver error semántico si no existía).
2. **Pull**: obtiene registros remotos con `teable_get_records` (`tableId`, `viewId`, `take` como argumentos opcionales del binding); por cada registro válido:
   - Busca tarea local por `external_source='teable'` y `external_id=record.id`.
   - Si existe: actualiza campos mapeados conservando `id`, `project_id`, `start_time`/`end_time` si `scheduled_date` no cambió, y `completed_at` según transición de estado (`done` fija timestamp si no existía; salir de `done` lo limpia).
   - Si no existe: crea tarea nueva en el proyecto del binding con UUID local, estado/prioridad mapeados y `external_source='teable'`, `external_id=record.id`.
3. **Push**: obtiene todas las tareas locales del proyecto (incluidas sin fecha y archivadas? solo tareas de proyecto aunque esté archivado no se sincroniza si proyecto archivado → error de validación `PROJECT_ARCHIVED`). Por cada tarea:
   - Construye `fields` Teable con `Elemento`, `Ticket`, `Notas`, `Estadoo`, `Prioridad`, `fecha de entrega`.
   - Si `external_source=='teable'` y `external_id` existe → `teable_update_records` con `{ id, fields }`.
   - Si no → `teable_create_records` con `{ fields }`; parsea `id` devuelto y actualiza `external_source='teable'`, `external_id` en la tarea local.
   - Error remoto individual → conserva la tarea local, suma `errorCount` y agrega mensaje redactado.
4. **Both**: ejecuta `push` y después `pull`; acumula contadores y errores en una sola `sync_runs`.
5. **Estado de corrida**: `success` si `errorCount == 0`; `partial` si hubo errores pero también operaciones exitosas o el proyecto/tareas se conservaron; `error` si falló la conexión/config antes de procesar o `errorCount > 0` sin operaciones exitosas.
6. **Seguridad**: cualquier texto persistido en `error_summary` o devuelto en `errors` pasa por `SecretRedactor` antes de guardarse/responder.
