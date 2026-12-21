import type { TaskOrcaLinkDto } from './orca';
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
  orcaLink?: TaskOrcaLinkDto | null;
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
  dateFrom?: string;                 // 'YYYY-MM-DD' inclusivo
  dateTo?: string;                   // 'YYYY-MM-DD' inclusivo
  query?: string;                    // busca en title, ticket y notes
}

export interface TaskStatusOption {
  value: TaskStatus;
  label: string;
}

export interface TaskPriorityOption {
  value: TaskPriority;
  label: string;
  precedence: 1 | 2 | 3 | 4;
}

export interface CalendarViewModeOption {
  value: CalendarViewMode;
  label: string;
}

export const TASK_DRAG_MIME = 'application/x-mondey-task-id';

export const TASK_STATUS_VALUES: readonly TaskStatus[] = [
  'todo',
  'in_progress',
  'in_review',
  'done',
  'blocked',
  'missing_material',
  'cancelled',
];

export const TASK_STATUS_LABELS: Record<TaskStatus, string> = {
  todo: 'Sin iniciar',
  in_progress: 'En proceso',
  in_review: 'En revisión',
  done: 'Hecho',
  blocked: 'Bloqueada',
  missing_material: 'Falta material',
  cancelled: 'Cancelada',
};

export const TASK_STATUS_OPTIONS: readonly TaskStatusOption[] = TASK_STATUS_VALUES.map(
  (value) => ({ value, label: TASK_STATUS_LABELS[value] })
);

export const TASK_PRIORITY_VALUES: readonly TaskPriority[] = [
  'critical',
  'high',
  'medium',
  'low',
];

export const TASK_PRIORITY_LABELS: Record<TaskPriority, string> = {
  critical: 'Crítica',
  high: 'Alta',
  medium: 'Media',
  low: 'Baja',
};

export const TASK_PRIORITY_PRECEDENCE: Record<TaskPriority, 1 | 2 | 3 | 4> = {
  critical: 1,
  high: 2,
  medium: 3,
  low: 4,
};

export const TASK_PRIORITY_OPTIONS: readonly TaskPriorityOption[] = TASK_PRIORITY_VALUES.map(
  (value) => ({
    value,
    label: TASK_PRIORITY_LABELS[value],
    precedence: TASK_PRIORITY_PRECEDENCE[value],
  })
);

export const CALENDAR_VIEW_MODES: readonly CalendarViewMode[] = [
  'month',
  'week',
  'day',
  'agenda',
];

export const CALENDAR_VIEW_MODE_LABELS: Record<CalendarViewMode, string> = {
  month: 'Mes',
  week: 'Semana',
  day: 'Día',
  agenda: 'Agenda',
};

export const CALENDAR_VIEW_MODE_OPTIONS: readonly CalendarViewModeOption[] =
  CALENDAR_VIEW_MODES.map((value) => ({
    value,
    label: CALENDAR_VIEW_MODE_LABELS[value],
  }));

export function isCompletedTaskStatus(status: TaskStatus): boolean {
  return status === 'done' || status === 'cancelled';
}
