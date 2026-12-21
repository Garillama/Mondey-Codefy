import type { JSX } from 'react';
import { ChevronLeft, ChevronRight, Plus } from 'lucide-react';

import { formatDayTitle, formatMonthTitle, formatWeekTitle } from '../../lib/calendar-dates';
import { CALENDAR_VIEW_MODE_OPTIONS, type CalendarViewMode } from '../../types/task';

export interface CalendarToolbarProps {
  viewMode: CalendarViewMode;
  viewDate: Date;
  onViewModeChange: (mode: CalendarViewMode) => void;
  onPrevious: () => void;
  onToday: () => void;
  onNext: () => void;
  onNewTask: () => void;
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
}: CalendarToolbarProps): JSX.Element {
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
    </header>
  );
}
