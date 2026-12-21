import { useState, type JSX } from 'react';
import { ChevronLeft, ChevronRight } from 'lucide-react';

import { TASK_DRAG_MIME, type TaskDto } from '../../types/task';
import { TaskChip } from './TaskChip';

export interface UnscheduledTrayProps {
  tasks: TaskDto[];
  onTaskClick: (task: TaskDto) => void;
  onUnscheduleTask: (taskId: string) => void;
}

export function UnscheduledTray({
  tasks,
  onTaskClick,
  onUnscheduleTask,
}: UnscheduledTrayProps): JSX.Element {
  const [collapsed, setCollapsed] = useState(false);
  const [isDragOver, setIsDragOver] = useState(false);
  const unscheduled = tasks.filter((task) => task.scheduledDate === null);
  const toggleLabel = collapsed ? 'Expandir Sin programar' : 'Colapsar Sin programar';

  return (
    <aside
      aria-label="Bandeja de tareas sin programar"
      data-unscheduled-tray="true"
      className={`flex h-full min-h-0 shrink-0 flex-col border-l border-slate-200 ${
        collapsed ? 'w-14' : 'w-72'
      } ${isDragOver ? 'bg-blue-50 ring-2 ring-blue-500 ring-inset' : 'bg-white'}`}
      onDragOver={(event) => {
        event.preventDefault();
        if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
        setIsDragOver(true);
      }}
      onDragLeave={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget as Node | null)) {
          setIsDragOver(false);
        }
      }}
      onDrop={(event) => {
        event.preventDefault();
        setIsDragOver(false);
        const taskId = event.dataTransfer?.getData(TASK_DRAG_MIME).trim();
        if (taskId) onUnscheduleTask(taskId);
      }}
    >
      <header
        className={`flex shrink-0 items-center gap-2 border-b border-slate-200 py-3 ${
          collapsed ? 'flex-col-reverse' : 'px-4'
        }`}
      >
        <h2
          className={`text-sm font-semibold text-slate-900 ${
            collapsed ? 'whitespace-nowrap [writing-mode:vertical-rl]' : ''
          }`}
        >
          Sin programar
        </h2>
        <span
          aria-label={`Tareas sin programar: ${unscheduled.length}`}
          className="rounded-full bg-blue-100 px-2 py-0.5 text-xs font-semibold text-blue-800"
        >
          {unscheduled.length}
        </span>
        <button
          type="button"
          aria-label={toggleLabel}
          title={toggleLabel}
          aria-expanded={!collapsed}
          onClick={() => setCollapsed((value) => !value)}
          className={`rounded-md p-2 text-slate-600 hover:bg-slate-100 focus-visible:ring-2 focus-visible:ring-blue-500 ${
            collapsed ? '' : 'ml-auto'
          }`}
        >
          {collapsed ? <ChevronLeft size={16} aria-hidden /> : <ChevronRight size={16} aria-hidden />}
        </button>
      </header>
      {!collapsed && (
        <div className="min-h-0 flex-1 space-y-2 overflow-y-auto p-3">
          {unscheduled.length === 0 ? (
            <div className="space-y-2 px-2 py-6 text-center text-sm">
              <p className="font-semibold text-slate-900">No hay tareas sin programar.</p>
              <p className="text-slate-600">
                Arrastra aquí una tarea del calendario para quitarle la fecha.
              </p>
            </div>
          ) : (
            unscheduled.map((task) => (
              <TaskChip key={task.id} task={task} onClick={onTaskClick} />
            ))
          )}
        </div>
      )}
    </aside>
  );
}
