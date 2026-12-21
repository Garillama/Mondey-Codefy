import {
  Archive,
  ArchiveRestore,
  Folder,
  FolderOpen,
  FolderSearch,
  GitBranch,
  Pencil,
  Trash2,
} from 'lucide-react';

import type { ProjectDto } from '../../types/project';

interface ProjectCardProps {
  project: ProjectDto;
  onOpenFolder: (project: ProjectDto) => void;
  onRelocate: (project: ProjectDto) => void;
  onEdit: (project: ProjectDto) => void;
  onToggleArchive: (project: ProjectDto) => void;
  onDelete: (project: ProjectDto) => void;
}

function HealthBadge({ health }: { health: ProjectDto['folderHealth'] }) {
  if (health === 'available') {
    return (
      <span className="inline-flex items-center rounded-full bg-emerald-50 px-2.5 py-0.5 text-xs font-medium text-emerald-700 ring-1 ring-emerald-200 ring-inset">
        Disponible
      </span>
    );
  }
  if (health === 'not_found') {
    return (
      <span className="inline-flex items-center rounded-full bg-amber-50 px-2.5 py-0.5 text-xs font-medium text-amber-800 ring-1 ring-amber-200 ring-inset">
        Carpeta no encontrada
      </span>
    );
  }
  return (
    <span className="inline-flex items-center rounded-full bg-red-50 px-2.5 py-0.5 text-xs font-medium text-red-700 ring-1 ring-red-200 ring-inset">
      Sin acceso
    </span>
  );
}

export function ProjectCard({
  project,
  onOpenFolder,
  onRelocate,
  onEdit,
  onToggleArchive,
  onDelete,
}: ProjectCardProps) {
  const isAvailable = project.folderHealth === 'available';
  const isArchived = project.status === 'archived';

  return (
    <article className="flex flex-col justify-between gap-4 rounded-xl border border-slate-200 bg-white p-5 shadow-xs transition hover:border-slate-300">
      <div>
        <div className="flex items-start justify-between gap-3">
          <div className="flex min-w-0 items-center gap-2.5">
            <span
              className="h-3.5 w-3.5 shrink-0 rounded-full"
              style={{ backgroundColor: project.color }}
              aria-hidden="true"
            />
            <h3 className="truncate text-base font-semibold text-slate-900">
              {project.name}
            </h3>
            {isArchived && (
              <span className="rounded-full bg-slate-100 px-2 py-0.5 text-[11px] font-medium text-slate-600">
                Archivado
              </span>
            )}
          </div>
          <HealthBadge health={project.folderHealth} />
        </div>

        {project.description && (
          <p className="mt-2 line-clamp-2 text-sm text-slate-600">
            {project.description}
          </p>
        )}

        <div className="mt-3 rounded-lg bg-slate-50 px-3 py-2 font-mono text-xs text-slate-700 break-all">
          {project.folderPath}
        </div>

        <div className="mt-3 flex flex-wrap items-center gap-2">
          {project.folderKind === 'git_repo' ? (
            <span className="inline-flex items-center gap-1.5 rounded-md bg-indigo-50 px-2.5 py-1 text-xs font-medium text-indigo-700">
              <GitBranch className="h-3.5 w-3.5" />
              Repositorio Git ·{' '}
              {project.gitHasCommits
                ? project.gitBranch ?? 'HEAD'
                : `${project.gitBranch ?? 'HEAD'} (Sin commits iniciales)`}
            </span>
          ) : (
            <span className="inline-flex items-center gap-1.5 rounded-md bg-slate-100 px-2.5 py-1 text-xs font-medium text-slate-700">
              <Folder className="h-3.5 w-3.5" />
              Carpeta estándar
            </span>
          )}
        </div>
      </div>

      <div className="flex flex-wrap items-center justify-between gap-2 border-t border-slate-100 pt-3">
        <div>
          {isAvailable ? (
            <button
              type="button"
              onClick={() => onOpenFolder(project)}
              className="inline-flex items-center gap-1.5 rounded-lg bg-slate-900 px-3 py-1.5 text-xs font-medium text-white hover:bg-slate-800"
            >
              <FolderOpen className="h-3.5 w-3.5" />
              Abrir carpeta
            </button>
          ) : (
            <button
              type="button"
              onClick={() => onRelocate(project)}
              className="inline-flex items-center gap-1.5 rounded-lg bg-amber-600 px-3 py-1.5 text-xs font-medium text-white hover:bg-amber-700"
            >
              <FolderSearch className="h-3.5 w-3.5" />
              Relocalizar carpeta
            </button>
          )}
        </div>

        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={() => onEdit(project)}
            title="Editar proyecto"
            className="inline-flex items-center gap-1 rounded-lg px-2.5 py-1.5 text-xs font-medium text-slate-600 hover:bg-slate-100 hover:text-slate-900"
          >
            <Pencil className="h-3.5 w-3.5" />
            Editar
          </button>

          <button
            type="button"
            onClick={() => onToggleArchive(project)}
            title={isArchived ? 'Restaurar proyecto' : 'Archivar proyecto'}
            className="inline-flex items-center gap-1 rounded-lg px-2.5 py-1.5 text-xs font-medium text-slate-600 hover:bg-slate-100 hover:text-slate-900"
          >
            {isArchived ? (
              <>
                <ArchiveRestore className="h-3.5 w-3.5" />
                Restaurar
              </>
            ) : (
              <>
                <Archive className="h-3.5 w-3.5" />
                Archivar
              </>
            )}
          </button>

          <button
            type="button"
            onClick={() => onDelete(project)}
            title="Eliminar proyecto"
            className="inline-flex items-center gap-1 rounded-lg px-2.5 py-1.5 text-xs font-medium text-red-600 hover:bg-red-50 hover:text-red-700"
          >
            <Trash2 className="h-3.5 w-3.5" />
            Eliminar
          </button>
        </div>
      </div>
    </article>
  );
}
