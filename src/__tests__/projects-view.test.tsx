import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import App from '../App';
import * as tauri from '../lib/tauri';
import type { ProjectDto } from '../types/project';

vi.mock('../lib/tauri', async () => {
  const actual = await vi.importActual<typeof import('../lib/tauri')>('../lib/tauri');
  return {
    ...actual,
    pickProjectDirectory: vi.fn(),
    inspectFolder: vi.fn(),
    listProjects: vi.fn(),
    createProject: vi.fn(),
    updateProject: vi.fn(),
    relocateProjectFolder: vi.fn(),
    setProjectStatus: vi.fn(),
    deleteProject: vi.fn(),
    revalidateProjects: vi.fn(),
    openProjectFolder: vi.fn(),
  };
});

vi.mock('../lib/tasks-ipc', () => ({
  listTasks: vi.fn().mockResolvedValue([]),
  countProjectTasks: vi.fn().mockResolvedValue(0),
}));

function makeProject(overrides: Partial<ProjectDto> = {}): ProjectDto {
  return {
    id: 'p-1',
    name: 'Ah Kim Pech',
    description: 'Tienda Shopify',
    color: '#2563EB',
    status: 'active',
    folderPath: '/home/user/akp-store',
    canonicalPath: '/home/user/akp-store',
    folderKind: 'git_repo',
    gitBranch: 'main',
    gitHasCommits: true,
    folderHealth: 'available',
    lastVerifiedAt: '2026-12-21T00:00:00Z',
    createdAt: '2026-12-21T00:00:00Z',
    updatedAt: '2026-12-21T00:00:00Z',
    ...overrides,
  };
}

describe('Gestión de Proyectos y Vínculo con Carpetas', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('crea un proyecto nuevo con previsualización Git y lo muestra en el catálogo', async () => {
    const user = userEvent.setup();
    const created = makeProject({ id: 'p-new', name: 'Mondey Core' });

    vi.mocked(tauri.listProjects)
      .mockResolvedValueOnce([])
      .mockResolvedValueOnce([])
      .mockResolvedValueOnce([created])
      .mockResolvedValueOnce([created]);

    vi.mocked(tauri.pickProjectDirectory).mockResolvedValue('/home/user/mondey-core');
    vi.mocked(tauri.inspectFolder).mockResolvedValue({
      inputPath: '/home/user/mondey-core',
      canonicalPath: '/home/user/mondey-core',
      folderKind: 'git_repo',
      gitBranch: 'main',
      gitHasCommits: true,
      folderHealth: 'available',
      conflictingProjectId: null,
      conflictingProjectName: null,
    });
    vi.mocked(tauri.createProject).mockResolvedValue(created);

    render(<App />);
    await user.click(screen.getByRole('button', { name: /Proyectos/i }));

    await screen.findByText('Aún no hay proyectos vinculados');
    await user.click(screen.getByRole('button', { name: /Nuevo proyecto/i }));

    await user.type(screen.getByLabelText(/Nombre del proyecto/i), 'Mondey Core');
    await user.click(screen.getByRole('button', { name: /Seleccionar carpeta/i }));

    await screen.findByText(/Repositorio Git · main/i);
    await user.click(screen.getByRole('button', { name: /Crear proyecto/i }));

    await waitFor(() => {
      expect(tauri.createProject).toHaveBeenCalledWith({
        name: 'Mondey Core',
        description: null,
        color: '#2563EB',
        folderPath: '/home/user/mondey-core',
      });
    });

    await screen.findByText('Mondey Core');
  });

  it('bloquea la creación cuando la carpeta ya pertenece a otro proyecto activo', async () => {
    const user = userEvent.setup();
    const existing = makeProject();

    vi.mocked(tauri.listProjects).mockResolvedValue([existing]);
    vi.mocked(tauri.pickProjectDirectory).mockResolvedValue('/home/user/akp-store');
    vi.mocked(tauri.inspectFolder).mockResolvedValue({
      inputPath: '/home/user/akp-store',
      canonicalPath: '/home/user/akp-store',
      folderKind: 'git_repo',
      gitBranch: 'main',
      gitHasCommits: true,
      folderHealth: 'available',
      conflictingProjectId: 'p-1',
      conflictingProjectName: 'Ah Kim Pech',
    });

    render(<App />);
    await user.click(screen.getByRole('button', { name: /Proyectos/i }));
    await screen.findByText('Ah Kim Pech');

    await user.click(screen.getByRole('button', { name: /Nuevo proyecto/i }));
    await user.type(screen.getByLabelText(/Nombre del proyecto/i), 'Duplicado');
    await user.click(screen.getByRole('button', { name: /Seleccionar carpeta/i }));

    await screen.findByText(/ya está vinculada al proyecto activo "Ah Kim Pech"/i);
    expect(screen.getByRole('button', { name: /Crear proyecto/i })).toBeDisabled();
  });

  it('filtra por estado Archivados, advierte al eliminar y relocaliza carpetas faltantes', async () => {
    const user = userEvent.setup();
    const missing = makeProject({
      id: 'p-missing',
      name: 'Proyecto Movido',
      folderHealth: 'not_found',
    });
    const archived = makeProject({
      id: 'p-arch',
      name: 'Histórico',
      status: 'archived',
    });

    vi.mocked(tauri.listProjects).mockImplementation(async (filter) => {
      if (filter?.status === 'archived') return [archived];
      return [missing];
    });
    vi.mocked(tauri.pickProjectDirectory).mockResolvedValue('/home/user/nueva-ruta');
    vi.mocked(tauri.relocateProjectFolder).mockResolvedValue({
      ...missing,
      folderPath: '/home/user/nueva-ruta',
      canonicalPath: '/home/user/nueva-ruta',
      folderHealth: 'available',
    });
    vi.mocked(tauri.deleteProject).mockResolvedValue();

    render(<App />);
    await user.click(screen.getByRole('button', { name: /Proyectos/i }));

    await screen.findByText('Carpeta no encontrada');
    await user.click(screen.getByRole('button', { name: /Relocalizar carpeta/i }));
    expect(tauri.relocateProjectFolder).toHaveBeenCalledWith(
      'p-missing',
      '/home/user/nueva-ruta'
    );

    await user.click(screen.getByRole('button', { name: 'Archivados' }));
    await screen.findByText('Histórico');

    await user.click(screen.getByRole('button', { name: /Eliminar/i }));
    await screen.findByText(/Ningún archivo ni carpeta en tu disco será borrado/i);
    await user.click(screen.getByRole('button', { name: /Sí, eliminar/i }));

    await waitFor(() => {
      expect(tauri.deleteProject).toHaveBeenCalledWith('p-arch');
    });
  });
});
