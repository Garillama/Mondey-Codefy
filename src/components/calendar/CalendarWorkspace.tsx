import { useCallback, useEffect, useState } from 'react';

import { shiftViewDate } from '../../lib/calendar-dates';
import { createTask, listTasks, scheduleTask } from '../../lib/tasks-ipc';
import { parseCommandError } from '../../lib/tauri';
import type { ProjectDto } from '../../types/project';
import type { CalendarViewMode, CreateTaskInput, TaskDto } from '../../types/task';
import { AgendaView } from './AgendaView';
import { CalendarToolbar } from './CalendarToolbar';
import { MonthView } from './MonthView';
import { TaskFormDialog } from './TaskFormDialog';
import { TimeGridView } from './TimeGridView';
import { UnscheduledTray } from './UnscheduledTray';

export interface CalendarWorkspaceProps {
  activeProjects: ProjectDto[];
  onOpenProjects: () => void;
  onUnscheduledCountChange?: (count: number) => void;
}

export function CalendarWorkspace({
  activeProjects,
  onOpenProjects,
  onUnscheduledCountChange,
}: CalendarWorkspaceProps) {
  const [viewMode, setViewMode] = useState<CalendarViewMode>('month');
  const [viewDate, setViewDate] = useState<Date>(() => new Date());
  const [tasks, setTasks] = useState<TaskDto[]>([]);
  const [loading, setLoading] = useState(true);
  const [errorBanner, setErrorBanner] = useState<string | null>(null);
  const [formOpen, setFormOpen] = useState(false);
  const [formInitialDate, setFormInitialDate] = useState<string | null>(null);
  const [formInitialStartTime, setFormInitialStartTime] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    async function load() {
      try {
        const items = await listTasks();
        if (!cancelled) setTasks(items);
      } catch (err) {
        if (!cancelled) setErrorBanner(parseCommandError(err).message);
      } finally {
        if (!cancelled) setLoading(false);
      }
    }
    void load();
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    onUnscheduledCountChange?.(tasks.filter((t) => t.scheduledDate === null).length);
  }, [tasks, onUnscheduledCountChange]);

  const openTaskForm = useCallback((date: string | null, startTime: string | null) => {
    setFormInitialDate(date);
    setFormInitialStartTime(startTime);
    setFormOpen(true);
  }, []);

  async function handleCreateTask(input: CreateTaskInput): Promise<void> {
    await createTask(input);
    const updated = await listTasks();
    setTasks(updated);
    setErrorBanner(null);
  }

  async function handleScheduleTask(
    taskId: string,
    scheduledDate: string | null,
    startTime: string | null,
    endTime: string | null,
  ): Promise<void> {
    if (!tasks.some((t) => t.id === taskId)) return;
    const snapshot = tasks;
    setErrorBanner(null);
    setTasks((prev) =>
      prev.map((t) => (t.id === taskId ? { ...t, scheduledDate, startTime, endTime } : t)),
    );
    try {
      const updated = await scheduleTask({ id: taskId, scheduledDate, startTime, endTime });
      setTasks((prev) => prev.map((t) => (t.id === taskId ? updated : t)));
    } catch (err) {
      setTasks(snapshot);
      setErrorBanner(parseCommandError(err).message);
    }
  }

  function handleDropTask(
    taskId: string,
    scheduledDate: string,
    startTime: string | null,
    endTime: string | null,
  ): void {
    void handleScheduleTask(taskId, scheduledDate, startTime, endTime);
  }

  // T022 conectará esto al drawer de detalle.
  const handleTaskClick = useCallback((_task: TaskDto) => {}, []);

  return (
    <div className="flex h-full min-h-0 flex-col gap-4 p-6">
      <CalendarToolbar
        viewMode={viewMode}
        viewDate={viewDate}
        onViewModeChange={setViewMode}
        onPrevious={() => setViewDate((prev) => shiftViewDate(prev, viewMode, -1))}
        onToday={() => setViewDate(new Date())}
        onNext={() => setViewDate((prev) => shiftViewDate(prev, viewMode, 1))}
        onNewTask={() => openTaskForm(null, null)}
      />

      {errorBanner && (
        <div
          role="alert"
          className="flex items-start justify-between gap-3 rounded-lg border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700"
        >
          <span>{errorBanner}</span>
          <button
            type="button"
            onClick={() => setErrorBanner(null)}
            aria-label="Cerrar aviso"
            className="font-medium hover:underline"
          >
            Cerrar
          </button>
        </div>
      )}

      <div className="flex min-h-0 flex-1 gap-4">
        <div className="min-h-0 min-w-0 flex-1 overflow-auto">
          {loading ? (
            <p className="text-sm text-slate-500">Cargando tareas...</p>
          ) : viewMode === 'month' ? (
            <MonthView
              viewDate={viewDate}
              tasks={tasks}
              onSelectDate={(dateString) => openTaskForm(dateString, null)}
              onTaskClick={handleTaskClick}
              onDropTask={handleDropTask}
            />
          ) : viewMode === 'agenda' ? (
            <AgendaView viewDate={viewDate} tasks={tasks} onTaskClick={handleTaskClick} />
          ) : (
            <TimeGridView
              mode={viewMode}
              viewDate={viewDate}
              tasks={tasks}
              onSelectDate={(dateString, startTime) =>
                openTaskForm(dateString, startTime ?? null)
              }
              onTaskClick={handleTaskClick}
              onDropTask={handleDropTask}
            />
          )}
        </div>
        <UnscheduledTray
          tasks={tasks}
          onTaskClick={handleTaskClick}
          onUnscheduleTask={(taskId) => {
            void handleScheduleTask(taskId, null, null, null);
          }}
        />
      </div>

      <TaskFormDialog
        open={formOpen}
        projects={activeProjects}
        initialDate={formInitialDate}
        initialStartTime={formInitialStartTime}
        onClose={() => setFormOpen(false)}
        onGoToProjects={onOpenProjects}
        onSubmit={handleCreateTask}
      />
    </div>
  );
}
