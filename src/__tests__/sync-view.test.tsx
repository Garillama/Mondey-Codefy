import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import App from '../App';
import * as sync from '../lib/sync-ipc';
import { listTasks } from '../lib/tasks-ipc';
import { listProjects } from '../lib/tauri';
import type { ProjectDto } from '../types/project';
import type { ProjectSyncBindingDto, SyncDirection, SyncRunSummaryDto } from '../types/sync';

vi.mock('../lib/tauri', async () => ({
  ...await vi.importActual<typeof import('../lib/tauri')>('../lib/tauri'),
  listProjects: vi.fn(),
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

vi.mock('../lib/sync-ipc', () => ({
  listMcpServers: vi.fn(),
  checkMcpServer: vi.fn(),
  listProjectBindings: vi.fn(),
  saveProjectBinding: vi.fn(),
  deleteProjectBinding: vi.fn(),
  syncProjectTasks: vi.fn(),
  listSyncRuns: vi.fn(),
}));

const timestamp = '2026-12-21T12:00:00Z';
const secret = 'super-secret-value-xyz';
const emptyBindings = /Aún no hay proyectos vinculados a una fuente MCP/;

function makeProject(): ProjectDto {
  return {
    id: 'atlas', name: 'Atlas', description: null, color: '#2563EB', status: 'active',
    folderPath: '/proyectos/atlas', canonicalPath: '/proyectos/atlas',
    folderKind: 'git_repo', gitBranch: 'main', gitHasCommits: true,
    folderHealth: 'available', lastVerifiedAt: timestamp,
    createdAt: timestamp, updatedAt: timestamp,
  };
}

const project = makeProject();

function makeBinding(): ProjectSyncBindingDto {
  return {
    projectId: project.id, projectName: project.name, provider: 'teable', serverName: 'teable',
    remoteBaseId: null, remoteTableId: null, remoteViewId: null,
    createdAt: timestamp, updatedAt: timestamp,
  };
}

function makeRun(direction: SyncDirection): SyncRunSummaryDto {
  const pull = direction !== 'push';
  const push = direction !== 'pull';
  return {
    id: 'run-' + direction, projectId: project.id, provider: 'teable', direction,
    status: 'success', pulled: pull ? 3 : 0, pushed: push ? 4 : 0,
    createdLocal: pull ? 2 : 0, updatedLocal: pull ? 1 : 0,
    createdRemote: push ? 1 : 0, updatedRemote: push ? 3 : 0,
    skipped: 0, errorCount: 0, errors: [], startedAt: timestamp, finishedAt: timestamp,
  };
}

async function openSync() {
  const user = userEvent.setup();
  render(<App />);
  await user.click(screen.getByRole('button', { name: /Sincronización/i }));
  await screen.findByRole('heading', { name: 'teable' });
  return user;
}

describe('Sincronización de proyectos con Teable', () => {
  beforeEach(() => {
    vi.resetAllMocks();
    vi.mocked(listProjects).mockResolvedValue([project]);
    vi.mocked(listTasks).mockResolvedValue([]);
    vi.mocked(sync.listMcpServers).mockResolvedValue([{
      serverName: 'teable', transport: 'stdio', configured: true,
      command: 'teable-mcp', url: null, envKeys: ['TEABLE_API_KEY'],
    }]);
    vi.mocked(sync.listProjectBindings).mockResolvedValue([]);
    vi.mocked(sync.listSyncRuns).mockResolvedValue([]);
  });

  it('muestra los servidores y las claves de entorno sin exponer valores sensibles', async () => {
    const servers = [{
      serverName: 'teable', transport: 'stdio' as const, configured: true,
      command: 'teable-mcp', url: null, envKeys: ['TEABLE_API_KEY'],
      env: { TEABLE_API_KEY: secret },
    }, {
      serverName: 'remoto', transport: 'http' as const, configured: true,
      command: null, url: 'https://example.test/mcp?token=' + secret, envKeys: [],
    }];
    vi.mocked(sync.listMcpServers).mockResolvedValue(servers);
    await openSync();

    expect(screen.getByText(/stdio/)).toBeInTheDocument();
    expect(screen.getByText('TEABLE_API_KEY')).toBeInTheDocument();
    expect(screen.getByText('https://example.test/mcp')).toBeInTheDocument();
    expect(document.body.innerHTML).not.toContain(secret);
    expect(screen.getByText(emptyBindings)).toBeInTheDocument();
  });

  it('muestra las herramientas al probar la conexión', async () => {
    vi.mocked(sync.checkMcpServer).mockResolvedValue({
      serverName: 'teable', connected: true, protocolVersion: '2024-11-05',
      serverInfoName: 'teable-mcp', toolCount: 1,
      tools: [{ name: 'teable_get_records', description: 'Leer registros' }], message: null,
    });
    const user = await openSync();
    await user.click(screen.getByRole('button', { name: 'Probar conexión' }));

    expect(await screen.findByText('Conectado')).toBeInTheDocument();
    expect(screen.getByText(/teable_get_records/)).toBeInTheDocument();
    expect(sync.checkMcpServer).toHaveBeenCalledWith('teable');
  });

  it('muestra el mensaje redactado cuando falla la conexión', async () => {
    vi.mocked(sync.checkMcpServer).mockResolvedValue({
      serverName: 'teable', connected: false, protocolVersion: null, serverInfoName: null,
      toolCount: 0, tools: [], message: 'Token inválido <REDACTED>',
    });
    const user = await openSync();
    await user.click(screen.getByRole('button', { name: 'Probar conexión' }));

    const alert = await screen.findByRole('alert');
    expect(alert).toHaveTextContent('Sin conexión');
    expect(alert).toHaveTextContent('Token inválido <REDACTED>');
  });

  it('guarda el vínculo con la vista predeterminada y permite quitarlo', async () => {
    let bindings: ProjectSyncBindingDto[] = [];
    vi.mocked(sync.listProjectBindings).mockImplementation(async () => bindings);
    vi.mocked(sync.saveProjectBinding).mockImplementation(async input => {
      const binding = { ...makeBinding(), ...input };
      bindings = [binding];
      return binding;
    });
    vi.mocked(sync.deleteProjectBinding).mockImplementation(async id => {
      bindings = bindings.filter(binding => binding.projectId !== id);
    });
    const user = await openSync();
    await user.selectOptions(screen.getByRole('combobox', { name: 'Proyecto' }), project.id);
    await user.selectOptions(screen.getByRole('combobox', { name: 'Servidor MCP' }), 'teable');
    await user.type(screen.getByLabelText('Base ID'), 'base-1');
    await user.type(screen.getByLabelText('Tabla ID'), 'tabla-2');
    await user.click(screen.getByRole('button', { name: 'Guardar vínculo' }));

    expect(sync.saveProjectBinding).toHaveBeenCalledWith({
      projectId: project.id, provider: 'teable', serverName: 'teable',
      remoteBaseId: 'base-1', remoteTableId: 'tabla-2', remoteViewId: null,
    });
    expect(await screen.findByRole('heading', { name: project.name })).toBeInTheDocument();
    expect(screen.getByText(/Base ID: base-1 · Tabla ID: tabla-2/)).toBeInTheDocument();

    await user.click(screen.getByRole('button', { name: 'Quitar vínculo' }));
    expect(await screen.findByText(emptyBindings)).toBeInTheDocument();
    expect(sync.deleteProjectBinding).toHaveBeenCalledWith(project.id);
    expect(screen.queryByRole('heading', { name: project.name })).not.toBeInTheDocument();
  });

  it.each([
    ['Jalar remoto', 'pull', 'Jalar'],
    ['Enviar local', 'push', 'Enviar'],
    ['Sincronizar ambos', 'both', 'Ambos'],
  ] as const)('%s actualiza el resumen y el historial', async (button, direction, label) => {
    const run = makeRun(direction);
    vi.mocked(sync.listProjectBindings).mockResolvedValue([makeBinding()]);
    vi.mocked(sync.syncProjectTasks).mockResolvedValue(run);
    const user = await openSync();
    await user.click(screen.getByRole('button', { name: button }));

    expect(sync.syncProjectTasks).toHaveBeenCalledWith({ projectId: project.id, direction });
    expect(await screen.findByText('Última sincronización')).toBeInTheDocument();
    expect(screen.getByText(new RegExp('^Exitosa · ' + label))).toBeInTheDocument();
    expect(screen.getByText('Leídas').nextElementSibling).toHaveTextContent(String(run.pulled));
    expect(screen.getByText('Creadas en local').nextElementSibling).toHaveTextContent(String(run.createdLocal));
    expect(screen.getByText('Creadas en remoto').nextElementSibling).toHaveTextContent(String(run.createdRemote));
    const row = screen.getByRole('listitem');
    expect(row).toHaveAttribute('data-sync-run-status', 'success');
    expect(row).toHaveTextContent(project.name + ' · Exitosa · ' + label);
    expect(row).toHaveTextContent('Leídas: ' + run.pulled + ' · Enviadas: ' + run.pushed);
  });

  it('muestra el error IPC sin filtrar detalles sensibles y permite reintentar', async () => {
    const message = 'No se pudo conectar con el servidor MCP.';
    vi.mocked(sync.listProjectBindings).mockResolvedValue([makeBinding()]);
    vi.mocked(sync.syncProjectTasks)
      .mockRejectedValueOnce({ code: 'SYNC_ERROR', message, details: secret })
      .mockResolvedValueOnce(makeRun('both'));
    const user = await openSync();
    const button = screen.getByRole('button', { name: 'Sincronizar ambos' });
    await user.click(button);

    expect(await screen.findByRole('alert')).toHaveTextContent(message);
    expect(document.body.innerHTML).not.toContain(secret);
    expect(button).toBeEnabled();
    await user.click(button);
    expect(await screen.findByText('Última sincronización')).toBeInTheDocument();
    expect(screen.queryByRole('alert')).not.toBeInTheDocument();
  });
});
