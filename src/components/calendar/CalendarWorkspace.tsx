import { useCallback, useEffect, useState } from 'react';

import { shiftViewDate } from '../../lib/calendar-dates';
import {
  createTaskWorktree,
  launchTaskAgent,
  refreshTaskOrcaLinks,
  registerProjectFolderInOrca,
} from '../../lib/orca-ipc';
import {
  createTask,
  deleteTask,
  listTasks,
  scheduleTask,
  setTaskStatus,
  updateTask,
} from '../../lib/tasks-ipc';
import { openProjectFolder, parseCommandError } from '../../lib/tauri';
import type { OrcaAgentId } from '../../types/orca';
import type { ProjectDto } from '../../types/project';
import type {
  CalendarViewMode,
  CreateTaskInput,
  ListTasksFilter,
  TaskDto,
  TaskStatus,
  UpdateTaskInput,
} from '../../types/task';
import { AgendaView } from './AgendaView';
import { CalendarToolbar, DEFAULT_CALENDAR_FILTERS } from './CalendarToolbar';
import type { CalendarFilters } from './CalendarToolbar';
import { MonthView } from './MonthView';
import { TaskDetailDrawer } from './TaskDetailDrawer';
import { TaskFormDialog } from './TaskFormDialog';
import { TimeGridView } from './TimeGridView';
import { UnscheduledTray } from './UnscheduledTray';

export interface CalendarWorkspaceProps {
  activeProjects: ProjectDto[];
  onOpenProjects: () => void;
  onUnscheduledCountChange?: (count: number) => void;
}

export function buildListFilter(filters: CalendarFilters): ListTasksFilter {
  const result: ListTasksFilter = {};
  if (filters.projectIds.length > 0) result.projectIds = filters.projectIds;
  if (filters.statuses.length > 0) result.statuses = filters.statuses;
  if (filters.priorities.length > 0) result.priorities = filters.priorities;
  if (filters.hideCompleted) result.hideCompleted = true;
  const query = filters.query.trim();
  if (query !== '') result.query = query;
  return result;
}

export function CalendarWorkspace({
  activeProjects,
  onOpenProjects,
  onUnscheduledCountChange,
}: CalendarWorkspaceProps) {
  const [viewMode, setViewMode] = useState<CalendarViewMode>('month');
  const [viewDate, setViewDate] = useState<Date>(() => new Date());
  const [filters, setFilters] = useState<CalendarFilters>(() => ({
    ...DEFAULT_CALENDAR_FILTERS,
    projectIds: [],
    statuses: [],
    priorities: [],
  }));
  const [tasks, setTasks] = useState<TaskDto[]>([]);
  const [loading, setLoading] = useState(true);
  const [errorBanner, setErrorBanner] = useState<string | null>(null);
  const [formOpen, setFormOpen] = useState(false);
  const [formInitialDate, setFormInitialDate] = useState<string | null>(null);
  const [formInitialStartTime, setFormInitialStartTime] = useState<string | null>(null);
  const [selectedTaskId, setSelectedTaskId] = useState<string | null>(null);
  const selectedTask = selectedTaskId ? (tasks.find((t) => t.id === selectedTaskId) ?? null) : null;

  useEffect(() => {
    let cancelled = false;
    async function load() {
      setLoading(true);
      try {
        const items = await listTasks(buildListFilter(filters));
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
  }, [filters]);

  useEffect(() => {
    let cancelled = false;
    let refreshing = false;
    async function refresh() {
      if (refreshing) return;
      refreshing = true;
      try {
        const links = await refreshTaskOrcaLinks({});
        if (cancelled || !links.length) return;
        const updated = await listTasks(buildListFilter(filters));
        if (!cancelled) setTasks(updated);
      } catch {
        // Passive refresh failures can wait for the next interval.
      } finally {
        refreshing = false;
      }
    }
    const interval = setInterval(() => void refresh(), 15_000);
    return () => {
      cancelled = true;
      clearInterval(interval);
    };
  }, [filters]);

  useEffect(() => {
    onUnscheduledCountChange?.(tasks.filter((t) => t.scheduledDate === null).length);
  }, [tasks, onUnscheduledCountChange]);

  const openTaskForm = useCallback((date: string | null, startTime: string | null) => {
    setFormInitialDate(date);
    setFormInitialStartTime(startTime);
    setFormOpen(true);
  }, []);

  async function reloadTasks(): Promise<void> {
    const updated = await listTasks(buildListFilter(filters));
    setTasks(updated);
  }

  async function handleCreateTask(input: CreateTaskInput): Promise<void> {
    await createTask(input);
    await reloadTasks();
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

  const handleTaskClick = useCallback((task: TaskDto) => {
    setSelectedTaskId(task.id);
  }, []);

  async function handleUpdateTask(input: UpdateTaskInput): Promise<void> {
    const updated = await updateTask(input);
    setTasks((prev) => prev.map((t) => (t.id === updated.id ? updated : t)));
  }

  async function handleStatusChange(taskId: string, status: TaskStatus): Promise<void> {
    const updated = await setTaskStatus(taskId, status);
    setTasks((prev) => prev.map((t) => (t.id === updated.id ? updated : t)));
  }

  async function handleDeleteTask(taskId: string): Promise<void> {
    await deleteTask(taskId);
    setTasks((prev) => prev.filter((t) => t.id !== taskId));
    setSelectedTaskId((current) => (current === taskId ? null : current));
  }

  async function handleOpenFolder(projectId: string): Promise<void> {
    await openProjectFolder(projectId);
  }

  async function handleRegisterInOrca(projectId: string): Promise<void> {
    await registerProjectFolderInOrca(projectId);
  }

  async function handleCreateWorktree(taskId: string): Promise<void> {
    await createTaskWorktree({ taskId });
    await reloadTasks();
  }

  async function handleLaunchAgent(taskId: string, agent: OrcaAgentId): Promise<void> {
    await launchTaskAgent({ taskId, agent });
    await reloadTasks();
  }

  async function handleRefreshOrcaLinks(): Promise<void> {
    await refreshTaskOrcaLinks({});
    await reloadTasks();
  }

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
        projects={activeProjects}
        filters={filters}
        onFiltersChange={setFilters}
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

      <TaskDetailDrawer
        task={selectedTask}
        projects={activeProjects}
        onClose={() => setSelectedTaskId(null)}
        onUpdate={handleUpdateTask}
        onStatusChange={handleStatusChange}
        onDelete={handleDeleteTask}
        onOpenFolder={handleOpenFolder}
        onRegisterInOrca={handleRegisterInOrca}
        onCreateWorktree={handleCreateWorktree}
        onLaunchAgent={handleLaunchAgent}
        onRefreshOrcaLinks={handleRefreshOrcaLinks}
      />
    </div>
  );
}
