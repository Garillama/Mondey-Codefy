import type { JSX } from 'react';
import { ChevronLeft, ChevronRight, Plus } from 'lucide-react';

import { formatDayTitle, formatMonthTitle, formatWeekTitle } from '../../lib/calendar-dates';
import type { ProjectDto } from '../../types/project';
import {
  CALENDAR_VIEW_MODE_OPTIONS,
  TASK_PRIORITY_OPTIONS,
  TASK_STATUS_OPTIONS,
  type CalendarViewMode,
  type TaskPriority,
  type TaskStatus,
} from '../../types/task';

export interface CalendarFilters {
  query: string;
  projectIds: string[];
  statuses: TaskStatus[];
  priorities: TaskPriority[];
  hideCompleted: boolean;
}

export const DEFAULT_CALENDAR_FILTERS: CalendarFilters = {
  query: '',
  projectIds: [],
  statuses: [],
  priorities: [],
  hideCompleted: false,
};

export interface CalendarToolbarProps {
  viewMode: CalendarViewMode;
  viewDate: Date;
  onViewModeChange: (mode: CalendarViewMode) => void;
  onPrevious: () => void;
  onToday: () => void;
  onNext: () => void;
  onNewTask: () => void;
  projects?: ProjectDto[];
  filters?: CalendarFilters;
  onFiltersChange?: (filters: CalendarFilters) => void;
}

const titleFormatters = {
  month: formatMonthTitle,
  week: formatWeekTitle,
  day: formatDayTitle,
  agenda: formatWeekTitle,
};

export function CalendarToolbar({
  viewMode,
  viewDate,
  onViewModeChange,
  onPrevious,
  onToday,
  onNext,
  onNewTask,
  projects = [],
  filters = DEFAULT_CALENDAR_FILTERS,
  onFiltersChange,
}: CalendarToolbarProps): JSX.Element {
  const hasFilters =
    filters.query !== '' ||
    filters.projectIds.length > 0 ||
    filters.statuses.length > 0 ||
    filters.priorities.length > 0 ||
    filters.hideCompleted;

  return (
    <header className="space-y-3">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex flex-wrap items-center gap-3">
          <h2 className="text-2xl font-bold tracking-tight text-slate-900" aria-live="polite">
            {titleFormatters[viewMode](viewDate)}
          </h2>
          <div className="inline-flex items-center rounded-lg border border-slate-200 bg-white text-slate-700">
            <button
              type="button"
              aria-label="Anterior"
              onClick={onPrevious}
              className="rounded-l-lg p-2.5 hover:bg-slate-50"
            >
              <ChevronLeft aria-hidden="true" className="h-4 w-4" />
            </button>
            <button
              type="button"
              onClick={onToday}
              className="border-x border-slate-200 px-3 py-2 text-sm font-medium hover:bg-slate-50"
            >
              Hoy
            </button>
            <button
              type="button"
              aria-label="Siguiente"
              onClick={onNext}
              className="rounded-r-lg p-2.5 hover:bg-slate-50"
            >
              <ChevronRight aria-hidden="true" className="h-4 w-4" />
            </button>
          </div>
        </div>

        <div className="flex flex-wrap items-center gap-3">
          <div
            role="group"
            aria-label="Vista del calendario"
            className="inline-flex flex-wrap rounded-lg border border-slate-200 bg-white p-1"
          >
            {CALENDAR_VIEW_MODE_OPTIONS.map((option) => (
              <button
                key={option.value}
                type="button"
                aria-pressed={viewMode === option.value}
                onClick={() => onViewModeChange(option.value)}
                className="rounded-md px-3 py-1.5 text-xs font-medium text-slate-600 transition hover:bg-slate-50 aria-pressed:bg-blue-600 aria-pressed:text-white aria-pressed:hover:bg-blue-700"
              >
                {option.label}
              </button>
            ))}
          </div>
          <button
            type="button"
            onClick={onNewTask}
            className="inline-flex items-center gap-1.5 rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium text-white hover:bg-blue-700"
          >
            <Plus aria-hidden="true" className="h-4 w-4" />
            Nueva tarea
          </button>
        </div>
      </div>
      <div className="flex flex-wrap items-center gap-3 text-sm text-slate-700">
        <input
          type="search"
          aria-label="Buscar tareas"
          placeholder="Buscar por título, ticket o notas..."
          value={filters.query}
          onChange={(event) => onFiltersChange?.({ ...filters, query: event.target.value })}
          className="min-w-0 flex-auto rounded-lg border border-slate-200 bg-white px-3 py-2"
        />
        {projects.length > 0 && (
          <div role="group" aria-label="Filtrar por proyecto" className="flex flex-wrap gap-2">
            {projects.map((project) => {
              const selected = filters.projectIds.includes(project.id);
              return (
                <button
                  key={project.id}
                  type="button"
                  aria-pressed={selected}
                  onClick={() =>
                    onFiltersChange?.({
                      ...filters,
                      projectIds: selected
                        ? filters.projectIds.filter((id) => id !== project.id)
                        : [...filters.projectIds, project.id],
                    })
                  }
                  className="inline-flex items-center gap-2 rounded-full border border-slate-200 bg-white px-3 py-1.5 font-medium hover:bg-slate-50 aria-pressed:border-blue-500 aria-pressed:bg-blue-50 aria-pressed:text-blue-800"
                >
                  <span
                    aria-hidden="true"
                    className="h-2.5 w-2.5 shrink-0 rounded-full"
                    style={{ backgroundColor: project.color }}
                  />
                  <span className="max-w-48 truncate" title={project.name}>{project.name}</span>
                </button>
              );
            })}
          </div>
        )}
        <select
          id="calendar-filter-status"
          aria-label="Filtrar por estado"
          value={filters.statuses[0] ?? ''}
          onChange={({ target: { value } }) =>
            onFiltersChange?.({ ...filters, statuses: value ? [value as TaskStatus] : [] })
          }
          className="rounded-lg border border-slate-200 bg-white px-3 py-2"
        >
          <option value="">Todos los estados</option>
          {TASK_STATUS_OPTIONS.map(({ value, label }) => (
            <option key={value} value={value}>{label}</option>
          ))}
        </select>
        <select
          id="calendar-filter-priority"
          aria-label="Filtrar por prioridad"
          value={filters.priorities[0] ?? ''}
          onChange={({ target: { value } }) =>
            onFiltersChange?.({ ...filters, priorities: value ? [value as TaskPriority] : [] })
          }
          className="rounded-lg border border-slate-200 bg-white px-3 py-2"
        >
          <option value="">Todas las prioridades</option>
          {TASK_PRIORITY_OPTIONS.map(({ value, label }) => (
            <option key={value} value={value}>{label}</option>
          ))}
        </select>
        <label className="inline-flex items-center gap-2">
          <input
            type="checkbox"
            checked={filters.hideCompleted}
            onChange={(event) => onFiltersChange?.({ ...filters, hideCompleted: event.target.checked })}
            className="h-4 w-4 accent-blue-600"
          />
          Ocultar completadas
        </label>
        {hasFilters && (
          <button
            type="button"
            onClick={() =>
              onFiltersChange?.({
                ...DEFAULT_CALENDAR_FILTERS,
                projectIds: [],
                statuses: [],
                priorities: [],
              })
            }
            className="font-medium text-blue-600 hover:underline"
          >
            Limpiar filtros
          </button>
        )}
      </div>
    </header>
  );
}
