import { useState, type JSX } from 'react';
import { buildMonthGrid, formatDayTitle, WEEKDAY_SHORT_LABELS } from '../../lib/calendar-dates';
import { TASK_DRAG_MIME, TASK_PRIORITY_PRECEDENCE } from '../../types/task';
import type { TaskDto } from '../../types/task';
import { TaskChip } from './TaskChip';

export type TaskDropHandler = (
  taskId: string,
  scheduledDate: string,
  startTime: string | null,
  endTime: string | null
) => void;

export interface MonthViewProps {
  viewDate: Date;
  tasks: TaskDto[];
  onSelectDate: (dateString: string) => void;
  onTaskClick: (task: TaskDto) => void;
  onDropTask?: TaskDropHandler;
}

const VISIBLE_TASKS = 3;

function compareTasks(a: TaskDto, b: TaskDto): number {
  return (
    (a.startTime ?? '').localeCompare(b.startTime ?? '') ||
    TASK_PRIORITY_PRECEDENCE[a.priority] - TASK_PRIORITY_PRECEDENCE[b.priority] ||
    b.updatedAt.localeCompare(a.updatedAt)
  );
}

export function MonthView({
  viewDate,
  tasks,
  onSelectDate,
  onTaskClick,
  onDropTask,
}: MonthViewProps): JSX.Element {
  const [dragOverDate, setDragOverDate] = useState<string | null>(null);
  const [expandedDates, setExpandedDates] = useState(() => new Set<string>());
  const cells = buildMonthGrid(viewDate);

  // Un febrero de cuatro semanas necesita una fila adicional.
  if (cells.length === 28) {
    const nextMonth = new Date(viewDate.getFullYear(), viewDate.getMonth() + 1, 1);
    cells.push(...buildMonthGrid(nextMonth).slice(0, 7).map(cell => ({
      ...cell,
      isCurrentMonth: false,
    })));
  }

  function toggleDate(dateString: string) {
    setExpandedDates(previous => {
      const next = new Set(previous);
      if (next.has(dateString)) {
        next.delete(dateString);
      } else {
        next.add(dateString);
      }
      return next;
    });
  }

  return (
    <div className="overflow-x-auto rounded-lg border border-slate-200">
      <div className="grid min-w-[720px] grid-cols-7 gap-px bg-slate-200">
        {WEEKDAY_SHORT_LABELS.map(label => (
          <div key={label} className="bg-slate-50 py-2 text-center text-xs font-semibold text-slate-600">
            {label}
          </div>
        ))}
        {cells.map(cell => {
          const dayTasks = tasks
            .filter(task => task.scheduledDate === cell.dateString)
            .sort(compareTasks);
          const expanded = expandedDates.has(cell.dateString);
          const visibleTasks = expanded ? dayTasks : dayTasks.slice(0, VISIBLE_TASKS);
          const selectDate = () => onSelectDate(cell.dateString);

          return (
            <div
              key={cell.dateString}
              data-date={cell.dateString}
              onDragOver={event => {
                event.preventDefault();
                if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
                setDragOverDate(cell.dateString);
              }}
              onDragLeave={event => {
                if (event.relatedTarget instanceof Node && event.currentTarget.contains(event.relatedTarget)) return;
                setDragOverDate(active => active === cell.dateString ? null : active);
              }}
              onDrop={event => {
                event.preventDefault();
                const taskId = event.dataTransfer?.getData(TASK_DRAG_MIME) ?? '';
                setDragOverDate(null);
                if (taskId) onDropTask?.(taskId, cell.dateString, null, null);
              }}
              onClick={event => {
                if (event.target === event.currentTarget) selectDate();
              }}
              className={`flex min-h-36 min-w-0 cursor-pointer flex-col gap-1 p-1.5 hover:bg-blue-50 ${
                cell.isCurrentMonth ? 'text-slate-700' : 'text-slate-400'
              } ${
                dragOverDate === cell.dateString
                  ? 'ring-2 ring-inset ring-blue-500 bg-blue-50'
                  : cell.isCurrentMonth ? 'bg-white' : 'bg-slate-50'
              }`}
            >
              <button
                type="button"
                aria-label={`Crear tarea el ${formatDayTitle(cell.date)}`}
                aria-current={cell.isToday ? 'date' : undefined}
                onClick={selectDate}
                className={`size-7 cursor-pointer self-start rounded-full text-sm font-semibold focus-visible:outline-blue-600 ${
                  cell.isToday ? 'bg-blue-600 text-white' : 'hover:bg-blue-100'
                }`}
              >
                {cell.date.getDate()}
              </button>
              {visibleTasks.map(task => (
                <TaskChip key={task.id} task={task} compact onClick={onTaskClick} />
              ))}
              {dayTasks.length > VISIBLE_TASKS && (
                <button
                  type="button"
                  aria-expanded={expanded}
                  onClick={event => {
                    event.stopPropagation();
                    toggleDate(cell.dateString);
                  }}
                  className="cursor-pointer rounded px-1 py-1 text-left text-xs font-medium text-blue-700 hover:bg-blue-100"
                >
                  {expanded ? 'Mostrar menos' : `+${dayTasks.length - VISIBLE_TASKS} más`}
                </button>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
}
