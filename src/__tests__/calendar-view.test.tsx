import { fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import App from '../App';
import { addDaysLocal, formatDayTitle, formatLocalDate } from '../lib/calendar-dates';
import * as ipc from '../lib/tasks-ipc';
import * as tauri from '../lib/tauri';
import type { ProjectDto } from '../types/project';
import type { ListTasksFilter, TaskDto } from '../types/task';

vi.mock('../lib/tauri', async () => ({
  ...await vi.importActual<typeof import('../lib/tauri')>('../lib/tauri'),
  listProjects: vi.fn(),
  deleteProject: vi.fn(),
  openProjectFolder: vi.fn(),
  revalidateProjects: vi.fn(),
}));

vi.mock('../lib/tasks-ipc', () => ({
  listTasks: vi.fn(),
  getTask: vi.fn(),
  createTask: vi.fn(),
  updateTask: vi.fn(),
  scheduleTask: vi.fn(),
  setTaskStatus: vi.fn(),
  deleteTask: vi.fn(),
  countProjectTasks: vi.fn(),
}));

const now = new Date();
const today = formatLocalDate(now);
const timestamp = now.toISOString();

function makeProject(id = 'atlas', name = 'Atlas'): ProjectDto {
  return {
    id, name, description: null, color: '#2563EB', status: 'active',
    folderPath: `/proyectos/${id}`, canonicalPath: `/proyectos/${id}`,
    folderKind: 'git_repo', gitBranch: 'main', gitHasCommits: true,
    folderHealth: 'available', lastVerifiedAt: timestamp,
    createdAt: timestamp, updatedAt: timestamp,
  };
}

const project = makeProject();
const other = makeProject('luna', 'Luna');

function makeTask(overrides: Partial<TaskDto> = {}, owner = project): TaskDto {
  return {
    id: 't1', title: 'Revisar diseño',
    projectId: owner.id, projectName: owner.name, projectColor: owner.color,
    projectStatus: owner.status, projectFolderPath: owner.folderPath,
    projectFolderHealth: owner.folderHealth,
    ticket: null, notes: null, status: 'todo', priority: 'medium',
    scheduledDate: today, startTime: null, endTime: null,
    externalSource: null, externalId: null, completedAt: null,
    createdAt: timestamp, updatedAt: timestamp,
    ...overrides,
  };
}

let tasks: TaskDto[];

function matches(task: TaskDto, filter: ListTasksFilter) {
  const text = [task.title, task.ticket, task.notes].join(' ').toLowerCase();
  return (!filter.query || text.includes(filter.query.toLowerCase()))
    && (!filter.projectIds?.length || filter.projectIds.includes(task.projectId))
    && (!filter.statuses?.length || filter.statuses.includes(task.status))
    && (!filter.priorities?.length || filter.priorities.includes(task.priority))
    && (!filter.hideCompleted || !['done', 'cancelled'].includes(task.status));
}

function changeTask(id: string, changes: Partial<TaskDto>) {
  const current = tasks.find(task => task.id === id);
  if (!current) throw new Error(`Tarea desconocida: ${id}`);
  const updated = { ...current, ...changes };
  tasks = tasks.map(task => task.id === id ? updated : task);
  return updated;
}

async function renderCalendar() {
  const user = userEvent.setup();
  render(<App />);
  await screen.findByRole('button', { name: project.name });
  await screen.findByRole('button', { name: /Crear tarea el/i, current: 'date' });
  return user;
}

function button(name: string) {
  return screen.getByRole('button', { name });
}

function todayCell() {
  const cell = document.querySelector<HTMLElement>(`[data-date="${today}"]`);
  if (!cell) throw new Error(`Falta la celda de hoy (${today})`);
  return cell;
}

function tray() {
  return screen.getByLabelText('Bandeja de tareas sin programar');
}

function createDataTransfer() {
  const data = new Map<string, string>();
  return {
    setData(type: string, value: string) { data.set(type, value); },
    getData(type: string) { return data.get(type) ?? ''; },
    get types() { return [...data.keys()]; },
    dropEffect: 'none',
    effectAllowed: 'uninitialized',
  };
}

function dropOnToday(task: TaskDto) {
  const chip = tray().querySelector(`[data-task-id="${task.id}"]`);
  if (!chip) throw new Error(`Falta la tarea ${task.id} en la bandeja`);
  const dataTransfer = createDataTransfer();
  fireEvent.dragStart(chip, { dataTransfer });
  expect(dataTransfer.getData('application/x-mondey-task-id')).toBe(task.id);
  fireEvent.dragOver(todayCell(), { dataTransfer });
  fireEvent.drop(todayCell(), { dataTransfer });
  expect(ipc.scheduleTask).toHaveBeenCalledWith({
    id: task.id, scheduledDate: today, startTime: null, endTime: null,
  });
}

describe('Calendario de tareas', () => {
  beforeEach(() => {
    vi.resetAllMocks();
    tasks = [];
    vi.mocked(tauri.listProjects).mockResolvedValue([project]);
    vi.mocked(tauri.openProjectFolder).mockResolvedValue(undefined);
    vi.mocked(tauri.revalidateProjects).mockResolvedValue([project]);
    vi.mocked(tauri.deleteProject).mockResolvedValue(undefined);
    vi.mocked(ipc.listTasks).mockImplementation(async (filter = {}) =>
      tasks.filter(task => matches(task, filter)),
    );
    vi.mocked(ipc.createTask).mockImplementation(async input => {
      const created = makeTask({ id: 'new', ...input }, input.projectId === other.id ? other : project);
      tasks.push(created);
      return created;
    });
    vi.mocked(ipc.scheduleTask).mockImplementation(async input => changeTask(input.id, input));
    vi.mocked(ipc.setTaskStatus).mockImplementation(async (id, status) => changeTask(id, { status }));
    vi.mocked(ipc.countProjectTasks).mockResolvedValue(0);
  });

  it('arranca en el mes actual con las tareas de hoy y la bandeja sin programar', async () => {
    const task = makeTask();
    tasks = [task];
    await renderCalendar();

    expect(ipc.listTasks).toHaveBeenCalledWith({});
    expect(button('Nueva tarea')).toBeEnabled();
    expect(button('Mes')).toHaveAttribute('aria-pressed', 'true');
    expect(tray()).toHaveAttribute('data-unscheduled-tray', 'true');
    expect(within(todayCell()).getByText(task.title)).toBeVisible();
  });

  it('muestra la hora en semana y día, navega entre días y agrupa la agenda por fecha', async () => {
    const task = makeTask({ startTime: '09:00', endTime: '10:00' });
    tasks = [task];
    const user = await renderCalendar();

    for (const [view, days] of [['Semana', 7], ['Día', 1]] as const) {
      await user.click(button(view));
      expect(button(view)).toHaveAttribute('aria-pressed', 'true');
      expect(screen.getByText('Todo el día')).toBeVisible();
      expect(document.querySelectorAll('[data-hour="09"]')).toHaveLength(days);
      expect(screen.getByText(task.title).closest('[data-hour="09"]')).toHaveAttribute('data-date', today);
    }

    for (const [action, offset] of [['Anterior', -1], ['Hoy', 0], ['Siguiente', 1], ['Hoy', 0]] as const) {
      await user.click(button(action));
      const name = formatDayTitle(addDaysLocal(now, offset));
      expect(screen.getByRole('heading', { name })).toBeVisible();
      expect(button('Día')).toHaveAttribute('aria-pressed', 'true');
    }

    await user.click(button('Agenda'));
    const agenda = within(screen.getByLabelText('Agenda semanal'));
    expect(agenda.getByText(task.title).closest('[data-date]')).toHaveAttribute('data-date', today);
  });

  it('crea una tarea de día completo y recarga el calendario con el filtro activo', async () => {
    vi.mocked(tauri.listProjects).mockResolvedValue([project, other]);
    const user = await renderCalendar();
    await user.click(button(other.name));
    await user.click(todayCell());
    const form = within(await screen.findByRole('dialog'));
    await user.selectOptions(form.getByLabelText('Proyecto'), other.id);
    await user.type(form.getByLabelText('Título'), 'Actualizar guía');
    await user.selectOptions(form.getByLabelText('Estado'), 'in_progress');
    await user.selectOptions(form.getByLabelText('Prioridad'), 'high');
    expect(form.getByLabelText('Modalidad de fecha')).toHaveValue('all_day');
    expect(form.getByLabelText('Fecha')).toHaveValue(today);
    vi.mocked(ipc.listTasks).mockClear();
    await user.click(form.getByRole('button', { name: 'Crear tarea' }));

    expect(ipc.createTask).toHaveBeenCalledWith({
      projectId: other.id, title: 'Actualizar guía', ticket: null, notes: null,
      status: 'in_progress', priority: 'high', scheduledDate: today, startTime: null, endTime: null,
    });
    expect(ipc.listTasks).toHaveBeenCalledWith({ projectIds: [other.id] });
    expect(await within(todayCell()).findByText('Actualizar guía')).toBeVisible();
  });

  it('programa una tarea arrastrada desde la bandeja al mes', async () => {
    const task = makeTask({ scheduledDate: null });
    tasks = [task];
    await renderCalendar();
    dropOnToday(task);

    await waitFor(() => expect(tasks[0].scheduledDate).toBe(today));
    expect(within(tray()).queryByText(task.title)).not.toBeInTheDocument();
    expect(within(todayCell()).getByText(task.title)).toBeVisible();
  });

  it('revierte el movimiento optimista y muestra el error si falla la programación', async () => {
    const task = makeTask({ scheduledDate: null });
    tasks = [task];
    const message = 'No se pudo guardar la fecha';
    vi.mocked(ipc.scheduleTask).mockRejectedValueOnce({ code: 'STORAGE_ERROR', message });
    await renderCalendar();
    dropOnToday(task);
    expect(within(todayCell()).getByText(task.title)).toBeVisible();
    expect(within(tray()).queryByText(task.title)).not.toBeInTheDocument();

    expect(await screen.findByRole('alert')).toHaveTextContent(message);
    expect(within(tray()).getByText(task.title)).toBeVisible();
    expect(within(todayCell()).queryByText(task.title)).not.toBeInTheDocument();
  });

  it('marca la tarea como hecha y abre la carpeta del proyecto desde el detalle', async () => {
    const task = makeTask();
    tasks = [task];
    const user = await renderCalendar();
    await user.click(within(todayCell()).getByText(task.title));
    const detail = within(await screen.findByRole('dialog', { name: task.title }));
    const done = detail.getByRole('button', { name: 'Hecho' });
    expect(done).toHaveAttribute('aria-pressed', 'false');
    await user.click(done);
    expect(ipc.setTaskStatus).toHaveBeenCalledWith(task.id, 'done');
    await waitFor(() => expect(done).toHaveAttribute('aria-pressed', 'true'));
    expect(tasks[0].status).toBe('done');

    expect(detail.getByText('Espacio de trabajo local')).toBeVisible();
    expect(detail.getByText(project.folderPath)).toBeVisible();
    await user.click(detail.getByRole('button', { name: 'Abrir carpeta' }));
    expect(tauri.openProjectFolder).toHaveBeenCalledWith(project.id);
  });

  it('combina y limpia filtros en tiempo real en el mes y la bandeja', async () => {
    vi.mocked(tauri.listProjects).mockResolvedValue([project, other]);
    tasks = [
      makeTask({ title: 'Guía web', priority: 'high' }),
      makeTask({ id: 't2', title: 'Portada' }),
      makeTask({ id: 't3', title: 'Guía móvil' }, other),
      makeTask({ id: 't4', title: 'Guía PDF', scheduledDate: null, priority: 'high' }),
      makeTask({ id: 't5', title: 'Guía antigua', scheduledDate: null, status: 'done' }),
      makeTask({ id: 't6', title: 'Guía interna', scheduledDate: null, status: 'blocked' }),
      makeTask({ id: 't7', title: 'Guía impresa', scheduledDate: null, priority: 'low' }),
    ];
    const user = await renderCalendar();
    expect(within(todayCell()).getByText('Portada')).toBeVisible();
    expect(within(tray()).getByText('Guía antigua')).toBeVisible();

    await user.type(screen.getByLabelText('Buscar tareas'), 'guía');
    await waitFor(() => expect(within(todayCell()).queryByText('Portada')).not.toBeInTheDocument());
    await user.click(button(project.name));
    expect(button(project.name)).toHaveAttribute('aria-pressed', 'true');
    expect(within(todayCell()).queryByText('Guía móvil')).not.toBeInTheDocument();
    await user.click(screen.getByLabelText('Ocultar completadas'));
    expect(within(tray()).queryByText('Guía antigua')).not.toBeInTheDocument();
    await user.selectOptions(screen.getByLabelText('Filtrar por estado'), 'todo');
    expect(within(tray()).queryByText('Guía interna')).not.toBeInTheDocument();
    await user.selectOptions(screen.getByLabelText('Filtrar por prioridad'), 'high');
    await waitFor(() => expect(ipc.listTasks).toHaveBeenLastCalledWith({
      query: 'guía', projectIds: [project.id], statuses: ['todo'], priorities: ['high'], hideCompleted: true,
    }));
    expect(within(tray()).queryByText('Guía impresa')).not.toBeInTheDocument();
    expect(within(tray()).getByText('Guía PDF')).toBeVisible();
    expect(within(todayCell()).getByText('Guía web')).toBeVisible();

    await user.click(button('Limpiar filtros'));
    expect(await screen.findByText('Portada')).toBeVisible();
    expect(ipc.listTasks).toHaveBeenLastCalledWith({});
    for (const task of tasks) {
      expect(within(task.scheduledDate ? todayCell() : tray()).getByText(task.title)).toBeVisible();
    }
  });

  it('muestra el conteo exacto antes de confirmar la eliminación de un proyecto', async () => {
    vi.mocked(ipc.countProjectTasks).mockResolvedValue(3);
    const user = await renderCalendar();
    await user.click(screen.getByRole('button', { name: /Proyectos/i }));
    await user.click(await screen.findByRole('button', { name: /Eliminar/i }));
    const dialog = within(await screen.findByRole('dialog'));
    expect(ipc.countProjectTasks).toHaveBeenCalledWith(project.id);
    expect(await dialog.findByText(/3 tareas asociadas que también se eliminarán/)).toBeVisible();
    expect(dialog.getByRole('button', { name: 'Sí, eliminar' })).toBeEnabled();
  });
});
