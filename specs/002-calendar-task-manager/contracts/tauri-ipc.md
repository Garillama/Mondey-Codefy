# Contract: Tauri v2 IPC Commands (`002-calendar-task-manager`)

Extiende los contratos IPC de la Fase 1 manteniendo intactos los 9 comandos de proyectos y añadiendo 8 comandos específicos de tareas/calendario bajo `src/lib/tasks-ipc.ts` y `src-tauri/src/commands/tasks.rs`.

## 1. Tipos Compartidos (`src/types/task.ts`)

```ts
import type { FolderHealth, ProjectStatus } from './project';

export type TaskStatus =
  | 'todo'
  | 'in_progress'
  | 'in_review'
  | 'done'
  | 'blocked'
  | 'missing_material'
  | 'cancelled';

export type TaskPriority = 'critical' | 'high' | 'medium' | 'low';

export type CalendarViewMode = 'month' | 'week' | 'day' | 'agenda';

export interface TaskDto {
  id: string;
  projectId: string;
  projectName: string;
  projectColor: string;
  projectStatus: ProjectStatus;
  projectFolderPath: string;
  projectFolderHealth: FolderHealth;
  title: string;
  ticket: string | null;
  notes: string | null;
  status: TaskStatus;
  priority: TaskPriority;
  scheduledDate: string | null; // 'YYYY-MM-DD' local o null ("Sin programar")
  startTime: string | null;     // 'HH:MM' 24h o null (día completo)
  endTime: string | null;       // 'HH:MM' 24h o null (día completo)
  externalSource: string | null;
  externalId: string | null;
  completedAt: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface CreateTaskInput {
  projectId: string;
  title: string;
  ticket?: string | null;
  notes?: string | null;
  status?: TaskStatus;
  priority?: TaskPriority;
  scheduledDate?: string | null;
  startTime?: string | null;
  endTime?: string | null;
}

export interface UpdateTaskInput {
  id: string;
  projectId: string;
  title: string;
  ticket?: string | null;
  notes?: string | null;
  status: TaskStatus;
  priority: TaskPriority;
  scheduledDate?: string | null;
  startTime?: string | null;
  endTime?: string | null;
}

export interface ScheduleTaskInput {
  id: string;
  scheduledDate: string | null; // null devuelve la tarea a "Sin programar"
  startTime?: string | null;
  endTime?: string | null;
}

export interface ListTasksFilter {
  projectIds?: string[];
  statuses?: TaskStatus[];
  priorities?: TaskPriority[];
  hideCompleted?: boolean;           // excluye 'done' y 'cancelled'
  includeArchivedProjects?: boolean; // false por defecto
  onlyUnscheduled?: boolean;         // true devuelve solo scheduledDate IS NULL
  dateFrom?: string;                 // 'YYYY-MM-DD' inclusivo (si se usa junto con includeUnscheduled=false)
  dateTo?: string;                   // 'YYYY-MM-DD' inclusivo
  query?: string;                    // busca en title, ticket y notes
}
```

### Extensión de `CommandErrorCode` (`src/types/project.ts` y `src-tauri/src/error.rs`)

Se añaden dos códigos de error semánticos conservando todos los de Fase 1:
- `'TASK_NOT_FOUND'`: La tarea solicitada no existe.
- `'PROJECT_ARCHIVED'`: Intento de asignar o crear una tarea en un proyecto archivado (`"No se pueden asignar tareas a un proyecto archivado."`).

---

## 2. Comandos Expuestos por `src-tauri` (`commands::tasks`)

| Comando Tauri | Argumentos (`camelCase`) | Retorno | Propósito y Reglas |
| :--- | :--- | :--- | :--- |
| `list_tasks` | `{ filter?: ListTasksFilter }` | `TaskDto[]` | Lista tareas con datos de proyecto unidos (`JOIN projects`), ordenadas por `scheduled_date ASC NULLS LAST`, `start_time ASC NULLS FIRST`, precedencia de `priority` y `updated_at DESC`. |
| `get_task` | `{ id: string }` | `TaskDto` | Obtiene una tarea individual con los metadatos actuales de su proyecto (`TASK_NOT_FOUND` si no existe). |
| `create_task` | `{ input: CreateTaskInput }` | `TaskDto` | Valida campos, formato de fecha/horas, existencia y estado `'active'` del proyecto, inserta en SQLite y devuelve la tarea creada (`FR-003`..`FR-005`). |
| `update_task` | `{ input: UpdateTaskInput }` | `TaskDto` | Actualiza todos los campos editables de una tarea y gestiona automáticamente `completed_at` (`FR-009`). |
| `schedule_task` | `{ input: ScheduleTaskInput }` | `TaskDto` | Reprograma (o desprograma a `null`) una tarea tras una operación de *drag & drop* (`FR-008`, `SC-002`). |
| `set_task_status` | `{ id: string, status: TaskStatus }` | `TaskDto` | Cambio rápido de estado desde el drawer o tarjeta gestionando `completed_at` (`FR-004`, `FR-009`). |
| `delete_task` | `{ id: string }` | `void` (`null`) | Elimina el registro de la tarea en SQLite (`FR-009`). |
| `count_project_tasks` | `{ projectId: string }` | `number` | Devuelve la cantidad exacta de tareas asociadas a un proyecto para mostrarla en el diálogo de confirmación antes de eliminar dicho proyecto (`FR-012`). |

---

## 3. Capabilities Tauri v2

No se añade ningún permiso nuevo en `src-tauri/capabilities/default.json` (se conserva intacto `core:default` + `dialog:allow-open`). La apertura de la carpeta del proyecto desde el detalle de una tarea reutiliza el comando seguro `open_project_folder(projectId)` validado en Rust en la Fase 1.
