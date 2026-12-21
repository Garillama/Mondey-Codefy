# Data Model: Calendario Interactivo de Tareas Vinculadas a Proyectos

**Feature**: `002-calendar-task-manager`
**Storage Engine**: SQLite local embebido (`mondey_codefy.db`, migración `PRAGMA user_version = 2`)

## 1. Esquema Relacional (`tasks`)

Cada registro en `tasks` pertenece obligatoriamente a un registro existente en `projects` (`001-projects-and-folders`).

| Columna | Tipo SQLite | Nulo | Descripción y Reglas Canónicas |
| :--- | :--- | :--- | :--- |
| `id` | `TEXT PRIMARY KEY` | No | UUID v4 generado en Rust. |
| `project_id` | `TEXT NOT NULL` | No | Clave foránea `REFERENCES projects(id) ON DELETE CASCADE`. Al crear tarea o reasignar proyecto, el proyecto destino debe existir y tener `projects.status = 'active'`. |
| `title` | `TEXT NOT NULL` | No | Título de la tarea (`trim()`, longitud `1..=160` caracteres Unicode). |
| `ticket` | `TEXT` | Sí | Clave opcional de ticket (ej. `AKP-12`; `trim()`, longitud `<= 40`, `NULL` si vacío). |
| `notes` | `TEXT` | Sí | Notas o descripción de entregable (`trim()`, longitud `<= 4000`, `NULL` si vacío). |
| `status` | `TEXT NOT NULL` | No | Uno de: `'todo'`, `'in_progress'`, `'in_review'`, `'done'`, `'blocked'`, `'missing_material'`, `'cancelled'` (por defecto `'todo'`). |
| `priority` | `TEXT NOT NULL` | No | Uno de: `'critical'`, `'high'`, `'medium'`, `'low'` (por defecto `'medium'`). |
| `scheduled_date` | `TEXT` | Sí | Fecha local ISO `'YYYY-MM-DD'` válida (`chrono::NaiveDate`). `NULL` indica tarea en bandeja **"Sin programar"**. |
| `start_time` | `TEXT` | Sí | Hora local `'HH:MM'` 24h (`chrono::NaiveTime`). `NULL` si la tarea es de día completo o si `scheduled_date IS NULL`. |
| `end_time` | `TEXT` | Sí | Hora local `'HH:MM'` 24h (`chrono::NaiveTime`). Si se define `start_time` o `end_time`, ambos son obligatorios, `scheduled_date` debe existir y `end_time > start_time`. |
| `external_source` | `TEXT` | Sí | Reservado para proveedor MCP en Fase 3 (ej. `'teable'`); `NULL` para tareas creadas localmente. |
| `external_id` | `TEXT` | Sí | Reservado para ID remoto MCP en Fase 3 (ej. `'reccIOqM5thDzrFiDom'`); `NULL` para tareas locales. |
| `completed_at` | `TEXT` | Sí | Marca de tiempo UTC ISO-8601 (`YYYY-MM-DDTHH:MM:SSZ`) fijada automáticamente al pasar `status` a `'done'`, y limpiada a `NULL` si sale de `'done'`. |
| `created_at` | `TEXT NOT NULL` | No | Marca de tiempo UTC ISO-8601 de creación. |
| `updated_at` | `TEXT NOT NULL` | No | Marca de tiempo UTC ISO-8601 de última modificación. |

### Restricciones SQL e Índices (`002_create_tasks.sql`)

```sql
CREATE TABLE IF NOT EXISTS tasks (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  title TEXT NOT NULL,
  ticket TEXT,
  notes TEXT,
  status TEXT NOT NULL CHECK (
    status IN ('todo', 'in_progress', 'in_review', 'done', 'blocked', 'missing_material', 'cancelled')
  ),
  priority TEXT NOT NULL CHECK (
    priority IN ('critical', 'high', 'medium', 'low')
  ),
  scheduled_date TEXT,
  start_time TEXT,
  end_time TEXT,
  external_source TEXT,
  external_id TEXT,
  completed_at TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  CHECK (
    (start_time IS NULL AND end_time IS NULL)
    OR (scheduled_date IS NOT NULL AND start_time IS NOT NULL AND end_time IS NOT NULL AND end_time > start_time)
  )
);

CREATE INDEX IF NOT EXISTS idx_tasks_scheduled_date
  ON tasks(scheduled_date, start_time);

CREATE INDEX IF NOT EXISTS idx_tasks_project_id
  ON tasks(project_id);

CREATE INDEX IF NOT EXISTS idx_tasks_status_priority
  ON tasks(status, priority);

CREATE UNIQUE INDEX IF NOT EXISTS idx_tasks_external_ref
  ON tasks(external_source, external_id)
  WHERE external_source IS NOT NULL AND external_id IS NOT NULL;
```

---

## 2. Mapeo Taxonómico con UI en Español y Teable (Fase 3)

| Valor Interno (`status`) | Etiqueta UI / Teable | Comportamiento Visual |
| :--- | :--- | :--- |
| `todo` | `Sin iniciar` | Estado inicial neutro |
| `in_progress` | `En proceso` | Indicador activo azul |
| `in_review` | `En revisión` | Indicador cerceta/teal |
| `done` | `Hecho` | Tachado sutil, marca `completed_at`, nunca se marca como vencida |
| `blocked` | `Bloqueada` | Alerta roja destacada |
| `missing_material` | `Falta material` | Alerta rosa/ámbar |
| `cancelled` | `Cancelada` | Atenuada, nunca se marca como vencida |

| Valor Interno (`priority`) | Etiqueta UI / Teable | Orden de precedencia en celda diaria |
| :--- | :--- | :--- |
| `critical` | `Crítica` | 1 (más alta) |
| `high` | `Alta` | 2 |
| `medium` | `Media` | 3 |
| `low` | `Baja` | 4 |

---

## 3. Reglas Derivadas y Transiciones

1. **Regla de Tarea Vencida (`isOverdue`)**: Se calcula respecto a la fecha local actual `today` (`YYYY-MM-DD`): `scheduled_date != null && scheduled_date < today && status !== 'done' && status !== 'cancelled'`.
2. **Programación / Desprogramación (`schedule_task`)**:
   - Si `scheduled_date` pasa a `None` (soltada en bandeja **"Sin programar"**): `scheduled_date = NULL`, `start_time = NULL`, `end_time = NULL`.
   - Si `scheduled_date` recibe `'YYYY-MM-DD'` sin horas (soltada en celda de vista Mes o franja de día completo): `start_time = NULL`, `end_time = NULL` (o conserva bloque horario si el comando recibe horas explícitas en vista Semana/Día).
3. **Relación con Proyectos Archivados y Eliminados**:
   - Crear tarea en un proyecto con `projects.status == 'archived'` o mover una tarea hacia un proyecto archivado falla con `PROJECT_ARCHIVED`.
   - `list_tasks` excluye tareas de proyectos archivados por defecto (`include_archived_projects = false`).
   - `count_project_tasks(project_id)` devuelve el total de filas en `tasks` para ese `project_id` antes de confirmar `delete_project` (`FR-012`).
