import type { JSX } from 'react';
import { buildWeekGrid, formatDayTitle, parseLocalDate } from '../../lib/calendar-dates';
import { TASK_PRIORITY_PRECEDENCE } from '../../types/task';
import type { TaskDto } from '../../types/task';
import { TaskChip } from './TaskChip';

export interface AgendaViewProps {
  viewDate: Date;
  tasks: TaskDto[];
  onTaskClick: (task: TaskDto) => void;
}

function compareTasks(a: TaskDto, b: TaskDto): number {
  return (
    (a.startTime ?? '').localeCompare(b.startTime ?? '') ||
    TASK_PRIORITY_PRECEDENCE[a.priority] - TASK_PRIORITY_PRECEDENCE[b.priority] ||
    Date.parse(b.updatedAt) - Date.parse(a.updatedAt)
  );
}

export function AgendaView({ viewDate, tasks, onTaskClick }: AgendaViewProps): JSX.Element {
  const groups = buildWeekGrid(viewDate)
    .map(({ dateString }) => ({
      dateString,
      dayTasks: tasks.filter((task) => task.scheduledDate === dateString).sort(compareTasks),
    }))
    .filter(({ dayTasks }) => dayTasks.length > 0);

  return (
    <section aria-label="Agenda semanal" className="h-full min-h-0 overflow-y-auto px-4 py-5">
      {groups.length === 0 ? (
        <div className="flex min-h-full flex-col items-center justify-center gap-2 text-center">
          <p className="font-semibold text-slate-900">No hay tareas programadas para esta semana.</p>
          <p className="text-sm text-slate-600">
            Crea una tarea o arrastra una desde «Sin programar» al calendario.
          </p>
        </div>
      ) : (
        <div className="mx-auto max-w-3xl space-y-6">
          {groups.map(({ dateString, dayTasks }) => (
            <section key={dateString} data-date={dateString}>
              <h3 className="mb-3 border-b border-slate-200 pb-2 text-sm font-semibold text-blue-800">
                {formatDayTitle(parseLocalDate(dateString))}
              </h3>
              <div className="grid gap-2">
                {dayTasks.map((task) => (
                  <TaskChip key={task.id} task={task} onClick={onTaskClick} />
                ))}
              </div>
            </section>
          ))}
        </div>
      )}
    </section>
  );
}
