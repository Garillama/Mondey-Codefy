import { useState, type JSX } from 'react';
import {
  buildDayGrid,
  buildWeekGrid,
  HOUR_LABELS,
  pad2,
  WEEKDAY_SHORT_LABELS,
} from '../../lib/calendar-dates';
import type { TaskDto } from '../../types/task';
import { TASK_DRAG_MIME, TASK_PRIORITY_PRECEDENCE } from '../../types/task';
import { TaskChip } from './TaskChip';
import type { TaskDropHandler } from './MonthView';

export type { TaskDropHandler } from './MonthView';

export interface TimeGridViewProps {
  mode: 'week' | 'day';
  viewDate: Date;
  tasks: TaskDto[];
  onSelectDate: (dateString: string, startTime?: string | null) => void;
  onTaskClick: (task: TaskDto) => void;
  onDropTask?: TaskDropHandler;
}

function compareTasks(a: TaskDto, b: TaskDto): number {
  return (
    (a.startTime ?? '').localeCompare(b.startTime ?? '') ||
    TASK_PRIORITY_PRECEDENCE[a.priority] - TASK_PRIORITY_PRECEDENCE[b.priority] ||
    b.updatedAt.localeCompare(a.updatedAt)
  );
}

export function TimeGridView({
  mode,
  viewDate,
  tasks,
  onSelectDate,
  onTaskClick,
  onDropTask,
}: TimeGridViewProps): JSX.Element {
  const [dragOverSlot, setDragOverSlot] = useState<string | null>(null);
  const days = mode === 'week' ? buildWeekGrid(viewDate) : buildDayGrid(viewDate);
  const slots = new Map(days.map((day) => [day.dateString, new Map<number | null, TaskDto[]>()]));

  for (const task of tasks) {
    if (task.scheduledDate === null) continue;
    const daySlots = slots.get(task.scheduledDate);
    if (!daySlots) continue;
    const hour = task.startTime === null ? null : Number(task.startTime.slice(0, 2));
    const bucket = daySlots.get(hour);
    if (bucket) bucket.push(task);
    else daySlots.set(hour, [task]);
  }

  const rowStyle = { gridTemplateColumns: `4.5rem repeat(${days.length}, minmax(0, 1fr))` };

  function renderRow(label: string, hour: number | null) {
    return (
      <div key={label} style={rowStyle} className="grid min-h-16 border-b border-slate-200">
        <div className="sticky left-0 z-10 bg-slate-50 py-2 text-center text-xs font-medium tabular-nums text-slate-600">
          {label}
        </div>
        {days.map(({ dateString }) => {
          const slotKey = `${dateString}-${hour === null ? 'all' : pad2(hour)}`;
          const cellTasks = slots.get(dateString)?.get(hour) ?? [];
          const select = () => onSelectDate(dateString, hour === null ? null : label);
          return (
            <div
              key={dateString}
              data-date={dateString}
              data-allday={hour === null ? 'true' : undefined}
              data-hour={hour === null ? undefined : pad2(hour)}
              className={`relative flex min-w-0 cursor-pointer flex-col gap-1 border-l border-slate-200 p-1 hover:bg-blue-50 ${
                dragOverSlot === slotKey ? 'ring-2 ring-inset ring-blue-500 bg-blue-50' : ''
              }`}
              onDragOver={event => {
                event.preventDefault();
                if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
                setDragOverSlot(slotKey);
              }}
              onDragLeave={event => {
                if (event.relatedTarget instanceof Node && event.currentTarget.contains(event.relatedTarget)) return;
                setDragOverSlot(active => active === slotKey ? null : active);
              }}
              onDrop={event => {
                event.preventDefault();
                const taskId = event.dataTransfer?.getData(TASK_DRAG_MIME) ?? '';
                setDragOverSlot(null);
                if (!taskId) return;
                if (hour === null) {
                  onDropTask?.(taskId, dateString, null, null);
                  return;
                }
                const startTime = `${pad2(hour)}:00`;
                const endTime = hour < 23 ? `${pad2(hour + 1)}:00` : '23:59';
                onDropTask?.(taskId, dateString, startTime, endTime);
              }}
              onClick={(event) => {
                if (event.target === event.currentTarget) select();
              }}
            >
              <button
                type="button"
                aria-label={`Crear tarea, ${dateString}, ${label}`}
                className="sr-only focus-visible:not-sr-only focus-visible:text-xs focus-visible:text-blue-700"
                onClick={select}
              >
                Crear tarea
              </button>
              {cellTasks.sort(compareTasks).map((task) => (
                <TaskChip key={task.id} task={task} compact onClick={onTaskClick} />
              ))}
            </div>
          );
        })}
      </div>
    );
  }

  return (
    <div className="h-full min-h-0 min-w-0 overflow-auto rounded-xl border border-slate-200 bg-white">
      <div className={mode === 'week' ? 'min-w-[760px]' : undefined}>
        <div style={rowStyle} className="sticky top-0 z-20 grid border-b border-slate-200 bg-white">
          <div className="sticky left-0 bg-slate-50" />
          {days.map((day) => (
            <div
              key={day.dateString}
              aria-current={day.isToday ? 'date' : undefined}
              className={`border-l border-slate-200 py-3 text-center text-sm font-semibold ${
                day.isToday ? 'bg-blue-50 text-blue-700' : 'text-slate-700'
              }`}
            >
              {WEEKDAY_SHORT_LABELS[(day.date.getDay() + 6) % 7]} {day.date.getDate()}
            </div>
          ))}
        </div>
        {renderRow('Todo el día', null)}
        {HOUR_LABELS.map(renderRow)}
      </div>
    </div>
  );
}
