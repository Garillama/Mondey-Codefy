import { useState } from 'react';
import { FolderPlus, Plus, RefreshCw, Search, X } from 'lucide-react';

import { pickProjectDirectory } from '../../lib/tauri';
import type { ProjectDto } from '../../types/project';
import { DeleteProjectDialog } from './DeleteProjectDialog';
import { ProjectCard } from './ProjectCard';
import { ProjectFormDialog } from './ProjectFormDialog';

export type StatusFilter = 'active' | 'archived' | 'all';

interface ProjectListProps {
  projects: ProjectDto[];
  loading: boolean;
  revalidating: boolean;
  statusFilter: StatusFilter;
  searchQuery: string;
  errorBanner: string | null;
  onDismissError: () => void;
  onStatusFilterChange: (next: StatusFilter) => void;
  onSearchQueryChange: (next: string) => void;
  onRevalidate: () => void;
  onCreateProject: (input: {
    name: string;
    description: string;
    color: string;
    folderPath: string;
  }) => Promise<void>;
  onUpdateProject: (
    id: string,
    input: {
      name: string;
      description: string;
      color: string;
      folderPath: string;
    }
  ) => Promise<void>;
  onRelocateProject: (id: string, newPath: string) => Promise<void>;
  onToggleArchive: (project: ProjectDto) => Promise<void>;
  onDeleteProject: (id: string) => Promise<void>;
  onOpenFolder: (id: string) => Promise<void>;
}

export function ProjectList({
  projects,
  loading,
  revalidating,
  statusFilter,
  searchQuery,
  errorBanner,
  onDismissError,
  onStatusFilterChange,
  onSearchQueryChange,
  onRevalidate,
  onCreateProject,
  onUpdateProject,
  onRelocateProject,
  onToggleArchive,
  onDeleteProject,
  onOpenFolder,
}: ProjectListProps) {
  const [formOpen, setFormOpen] = useState(false);
  const [editingProject, setEditingProject] = useState<ProjectDto | null>(null);
  const [deletingProject, setDeletingProject] = useState<ProjectDto | null>(null);

  function handleOpenCreate() {
    setEditingProject(null);
    setFormOpen(true);
  }

  function handleOpenEdit(project: ProjectDto) {
    setEditingProject(project);
    setFormOpen(true);
  }

  async function handleRelocate(project: ProjectDto) {
    const newPath = await pickProjectDirectory();
    if (!newPath) return;
    await onRelocateProject(project.id, newPath);
  }

  return (
    <div className="mx-auto max-w-6xl px-6 py-6">
      <header className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h2 className="text-2xl font-bold tracking-tight text-slate-900">
            Proyectos
          </h2>
          <p className="mt-1 text-sm text-slate-600">
            Vincula cada frente de trabajo a una carpeta local para organizar tus
            entregas y abrir espacios en Orca.
          </p>
        </div>

        <div className="flex items-center gap-2.5">
          <button
            type="button"
            onClick={onRevalidate}
            disabled={revalidating}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 bg-white px-3.5 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50 disabled:opacity-50"
          >
            <RefreshCw className={`h-4 w-4 ${revalidating ? 'animate-spin' : ''}`} />
            Revalidar carpetas
          </button>
          <button
            type="button"
            onClick={handleOpenCreate}
            className="inline-flex items-center gap-1.5 rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium text-white hover:bg-blue-700"
          >
            <Plus className="h-4 w-4" />
            Nuevo proyecto
          </button>
        </div>
      </header>

      {errorBanner && (
        <div
          role="alert"
          className="mt-4 flex items-center justify-between gap-3 rounded-xl border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-800"
        >
          <span>{errorBanner}</span>
          <button
            type="button"
            onClick={onDismissError}
            aria-label="Descartar aviso"
            className="rounded p-1 hover:bg-red-100"
          >
            <X className="h-4 w-4" />
          </button>
        </div>
      )}

      <div className="mt-6 flex flex-wrap items-center justify-between gap-3">
        <div className="inline-flex rounded-lg border border-slate-200 bg-white p-1">
          {(
            [
              { id: 'active', label: 'Activos' },
              { id: 'archived', label: 'Archivados' },
              { id: 'all', label: 'Todos' },
            ] as const
          ).map((tab) => (
            <button
              key={tab.id}
              type="button"
              onClick={() => onStatusFilterChange(tab.id)}
              className={`rounded-md px-3 py-1.5 text-xs font-medium transition ${
                statusFilter === tab.id
                  ? 'bg-slate-900 text-white'
                  : 'text-slate-600 hover:text-slate-900'
              }`}
            >
              {tab.label}
            </button>
          ))}
        </div>

        <div className="relative w-full max-w-xs">
          <Search className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-slate-400" />
          <input
            type="search"
            value={searchQuery}
            onChange={(e) => onSearchQueryChange(e.target.value)}
            placeholder="Buscar por nombre o ruta..."
            className="w-full rounded-lg border border-slate-300 bg-white py-2 pr-3 pl-9 text-sm text-slate-900 focus:border-blue-500 focus:ring-2 focus:ring-blue-500/20 focus:outline-none"
          />
        </div>
      </div>

      {loading ? (
        <div className="mt-10 text-center text-sm text-slate-500">
          Cargando proyectos locales...
        </div>
      ) : projects.length === 0 ? (
        <div className="mt-10 flex flex-col items-center justify-center rounded-2xl border border-dashed border-slate-300 bg-white px-6 py-14 text-center">
          <div className="mb-3 flex h-12 w-12 items-center justify-center rounded-xl bg-blue-50 text-blue-600">
            <FolderPlus className="h-6 w-6" />
          </div>
          <h3 className="text-base font-semibold text-slate-900">
            {searchQuery.trim()
              ? 'No se encontraron proyectos con ese filtro'
              : statusFilter === 'archived'
                ? 'No tienes proyectos archivados'
                : 'Aún no hay proyectos vinculados'}
          </h3>
          <p className="mt-1 max-w-md text-sm text-slate-500">
            {searchQuery.trim()
              ? 'Prueba con otro término de búsqueda o cambia el filtro de estado.'
              : 'Crea tu primer proyecto seleccionando su carpeta local de trabajo.'}
          </p>
          {!searchQuery.trim() && statusFilter !== 'archived' && (
            <button
              type="button"
              onClick={handleOpenCreate}
              className="mt-5 inline-flex items-center gap-1.5 rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium text-white hover:bg-blue-700"
            >
              <Plus className="h-4 w-4" />
              Registrar primer proyecto
            </button>
          )}
        </div>
      ) : (
        <div className="mt-6 grid grid-cols-1 gap-4 lg:grid-cols-2">
          {projects.map((project) => (
            <ProjectCard
              key={project.id}
              project={project}
              onOpenFolder={(item) => void onOpenFolder(item.id)}
              onRelocate={(item) => void handleRelocate(item)}
              onEdit={handleOpenEdit}
              onToggleArchive={(item) => void onToggleArchive(item)}
              onDelete={setDeletingProject}
            />
          ))}
        </div>
      )}

      <ProjectFormDialog
        open={formOpen}
        editingProject={editingProject}
        onClose={() => setFormOpen(false)}
        onSubmit={async (values) => {
          if (editingProject) {
            await onUpdateProject(editingProject.id, values);
          } else {
            await onCreateProject(values);
          }
        }}
      />

      <DeleteProjectDialog
        project={deletingProject}
        onClose={() => setDeletingProject(null)}
        onConfirm={(item) => onDeleteProject(item.id)}
      />
    </div>
  );
}
