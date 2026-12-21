import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import App from '../App';
import { formatLocalDate } from '../lib/calendar-dates';
import * as orca from '../lib/orca-ipc';
import { listTasks } from '../lib/tasks-ipc';
import { listProjects } from '../lib/tauri';
import type { TaskOrcaLinkDto } from '../types/orca';
import type { ProjectDto } from '../types/project';
import type { TaskDto } from '../types/task';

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

vi.mock('../lib/orca-ipc', () => ({
  registerProjectFolderInOrca: vi.fn(),
  createTaskWorktree: vi.fn(),
  launchTaskAgent: vi.fn(),
  refreshTaskOrcaLinks: vi.fn(),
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
let task: TaskDto;

function makeTask(orcaLink: TaskOrcaLinkDto | null = null): TaskDto {
  return {
    id: 't1', title: 'Revisar diseño',
    projectId: project.id, projectName: project.name, projectColor: project.color,
    projectStatus: project.status, projectFolderPath: project.folderPath,
    projectFolderHealth: project.folderHealth,
    ticket: null, notes: null, status: 'todo', priority: 'medium',
    scheduledDate: today, startTime: null, endTime: null,
    externalSource: null, externalId: null, completedAt: null,
    createdAt: timestamp, updatedAt: timestamp,
    orcaLink,
  };
}

function makeOrcaLink(overrides: Partial<TaskOrcaLinkDto> = {}): TaskOrcaLinkDto {
  return {
    id: 'link-1', taskId: task.id, projectId: project.id,
    worktreeId: 'wt-1', worktreePath: '/tmp/wt', branch: 'task-1',
    agentName: null, agentStatus: 'idle', terminalHandle: null, lastActivityAt: null,
    createdAt: timestamp, updatedAt: timestamp,
    ...overrides,
  };
}

function saveLink(orcaLink: TaskOrcaLinkDto) {
  task = { ...task, orcaLink };
  return orcaLink;
}

beforeEach(() => {
  vi.resetAllMocks();
  task = makeTask();
  vi.mocked(listProjects).mockResolvedValue([project]);
  vi.mocked(listTasks).mockImplementation(async () => [task]);
  vi.mocked(orca.registerProjectFolderInOrca).mockResolvedValue({
    projectId: project.id, projectName: project.name, canonicalPath: project.folderPath,
    folderKind: 'git_repo', registered: true, repoId: 'repo-1',
  });
  vi.mocked(orca.createTaskWorktree).mockImplementation(async () => saveLink(makeOrcaLink()));
  vi.mocked(orca.launchTaskAgent).mockImplementation(async ({ agent }) =>
    saveLink(makeOrcaLink({ agentName: agent, agentStatus: 'running', terminalHandle: 'term-1' }))
  );
  vi.mocked(orca.refreshTaskOrcaLinks).mockResolvedValue([]);
});

async function renderToday() {
  render(<App />);
  await screen.findByText(task.title);
  const cell = document.querySelector<HTMLElement>(`[data-date="${today}"]`);
  if (!cell) throw new Error(`Falta la celda de hoy (${today})`);
  expect(within(cell).getByText(task.title)).toBeVisible();
  return cell;
}

async function openDrawer() {
  const user = userEvent.setup();
  const cell = await renderToday();
  await user.click(within(cell).getByText(task.title));
  const dialog = await screen.findByRole('dialog');
  return { user, dialog, drawer: within(dialog) };
}

describe('Integración de Orca en el calendario', () => {
  it('muestra el estado del agente en la tarea de hoy', async () => {
    task = makeTask(makeOrcaLink({ agentName: 'codex', agentStatus: 'running' }));
    const cell = await renderToday();
    expect(within(cell).getByText('Orca · En ejecución')).toBeVisible();
  });

  it('omite la insignia cuando la tarea no tiene vínculo', async () => {
    const cell = await renderToday();
    expect(cell.querySelector('[data-orca-status]')).toBeNull();
  });

  it('registra el proyecto, crea el worktree, lanza Codex y actualiza el estado', async () => {
    const { user, drawer } = await openDrawer();
    const button = (name: string) => drawer.getByRole('button', { name });
    expect(drawer.getByText('Sin worktree vinculado')).toBeVisible();

    await user.click(button('Registrar en Orca'));
    expect(await drawer.findByText('Proyecto registrado en Orca.')).toBeVisible();
    expect(orca.registerProjectFolderInOrca).toHaveBeenCalledWith(project.id);

    vi.mocked(listTasks).mockClear();
    await user.click(button('Crear worktree'));
    expect(await drawer.findByText('/tmp/wt')).toBeVisible();
    expect(orca.createTaskWorktree).toHaveBeenCalledWith({ taskId: task.id });
    expect(listTasks).toHaveBeenCalled();

    await user.selectOptions(drawer.getByRole('combobox', { name: 'Agente de Orca' }), 'codex');
    await user.click(button('Retomar en Orca'));
    expect(await drawer.findByText('En ejecución')).toBeVisible();
    expect(orca.launchTaskAgent).toHaveBeenCalledWith({ taskId: task.id, agent: 'codex' });

    vi.mocked(orca.refreshTaskOrcaLinks).mockImplementationOnce(async () => [
      saveLink(makeOrcaLink({ agentName: 'codex', agentStatus: 'done' })),
    ]);
    await user.click(button('Actualizar estado'));
    expect(await drawer.findByText('Completado')).toBeVisible();
    expect(orca.refreshTaskOrcaLinks).toHaveBeenCalledWith({});
  });

  it('mantiene abierto el panel y muestra solo el mensaje del error de lanzamiento', async () => {
    const message = 'No se pudo lanzar el agente en Orca.';
    const secret = 'token-ficticio-123';
    vi.mocked(orca.launchTaskAgent).mockRejectedValueOnce({
      code: 'ORCA_COMMAND_ERROR', message, stderr: secret,
    });
    const { user, dialog, drawer } = await openDrawer();
    await user.click(drawer.getByRole('button', { name: 'Trabajar en Orca' }));
    expect(await drawer.findByRole('alert')).toHaveTextContent(message);
    expect(dialog).toBeVisible();
    expect(document.body).not.toHaveTextContent(secret);
  });
});
