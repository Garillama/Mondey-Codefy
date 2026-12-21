import { useEffect, useState, type FormEvent } from 'react';
import { Folder, FolderSearch, GitBranch, X } from 'lucide-react';

import {
  inspectFolder,
  parseCommandError,
  pickProjectDirectory,
} from '../../lib/tauri';
import {
  PROJECT_COLOR_PALETTE,
  type FolderInspectionDto,
  type ProjectDto,
} from '../../types/project';

interface ProjectFormDialogProps {
  open: boolean;
  editingProject: ProjectDto | null;
  onClose: () => void;
  onSubmit: (values: {
    name: string;
    description: string;
    color: string;
    folderPath: string;
  }) => Promise<void>;
}

export function ProjectFormDialog({
  open,
  editingProject,
  onClose,
  onSubmit,
}: ProjectFormDialogProps) {
  const [name, setName] = useState('');
  const [description, setDescription] = useState('');
  const [color, setColor] = useState(PROJECT_COLOR_PALETTE[0].hex);
  const [folderPath, setFolderPath] = useState('');
  const [inspection, setInspection] = useState<FolderInspectionDto | null>(null);
  const [inspecting, setInspecting] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  useEffect(() => {
    if (!open) return;
    if (editingProject) {
      setName(editingProject.name);
      setDescription(editingProject.description ?? '');
      setColor(editingProject.color);
      setFolderPath(editingProject.folderPath);
      setErrorMsg(null);
      void runInspect(editingProject.folderPath, editingProject.id);
    } else {
      setName('');
      setDescription('');
      setColor(PROJECT_COLOR_PALETTE[0].hex);
      setFolderPath('');
      setInspection(null);
      setErrorMsg(null);
    }
  }, [open, editingProject]);

  async function runInspect(path: string, excludeId?: string) {
    if (!path.trim()) {
      setInspection(null);
      return;
    }
    setInspecting(true);
    setErrorMsg(null);
    try {
      const result = await inspectFolder(path, excludeId);
      setInspection(result);
    } catch (err) {
      setInspection(null);
      setErrorMsg(parseCommandError(err).message);
    } finally {
      setInspecting(false);
    }
  }

  async function handlePickFolder() {
    try {
      const chosen = await pickProjectDirectory(folderPath || undefined);
      if (!chosen) return;
      setFolderPath(chosen);
      await runInspect(chosen, editingProject?.id);
    } catch (err) {
      setErrorMsg(parseCommandError(err).message);
    }
  }

  async function handleSubmit(e: FormEvent) {
    e.preventDefault();
    if (!name.trim()) {
      setErrorMsg('El nombre del proyecto es obligatorio.');
      return;
    }
    if (!folderPath.trim()) {
      setErrorMsg('Debes seleccionar una carpeta local para el proyecto.');
      return;
    }

    setSubmitting(true);
    setErrorMsg(null);
    try {
      await onSubmit({
        name: name.trim(),
        description: description.trim(),
        color,
        folderPath: folderPath.trim(),
      });
      onClose();
    } catch (err) {
      setErrorMsg(parseCommandError(err).message);
    } finally {
      setSubmitting(false);
    }
  }

  if (!open) return null;

  const hasConflict = Boolean(inspection?.conflictingProjectName);

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/40 p-4"
      role="dialog"
      aria-modal="true"
      aria-labelledby="project-form-title"
    >
      <div className="w-full max-w-lg rounded-2xl border border-slate-200 bg-white shadow-xl">
        <div className="flex items-center justify-between border-b border-slate-200 px-6 py-4">
          <h2 id="project-form-title" className="text-lg font-semibold text-slate-900">
            {editingProject ? 'Editar proyecto' : 'Nuevo proyecto'}
          </h2>
          <button
            type="button"
            onClick={onClose}
            aria-label="Cerrar"
            className="rounded-lg p-1.5 text-slate-500 hover:bg-slate-100 hover:text-slate-700"
          >
            <X className="h-5 w-5" />
          </button>
        </div>

        <form onSubmit={handleSubmit} className="space-y-4 px-6 py-5">
          {errorMsg && (
            <div
              role="alert"
              className="rounded-lg border border-red-200 bg-red-50 px-3.5 py-2.5 text-sm text-red-700"
            >
              {errorMsg}
            </div>
          )}

          <div>
            <label htmlFor="project-name" className="block text-sm font-medium text-slate-700">
              Nombre del proyecto <span className="text-red-500">*</span>
            </label>
            <input
              id="project-name"
              type="text"
              maxLength={100}
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="Ej. Ah Kim Pech"
              className="mt-1.5 w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 focus:border-blue-500 focus:ring-2 focus:ring-blue-500/20 focus:outline-none"
            />
          </div>

          <div>
            <span className="block text-sm font-medium text-slate-700">Color identificador</span>
            <div className="mt-2 flex flex-wrap gap-2">
              {PROJECT_COLOR_PALETTE.map((option) => {
                const selected = color.toUpperCase() === option.hex;
                return (
                  <button
                    key={option.hex}
                    type="button"
                    aria-label={option.label}
                    aria-pressed={selected}
                    onClick={() => setColor(option.hex)}
                    className={`h-7 w-7 rounded-full border-2 transition ${
                      selected ? 'scale-110 border-slate-900' : 'border-transparent hover:scale-105'
                    }`}
                    style={{ backgroundColor: option.hex }}
                  />
                );
              })}
            </div>
          </div>

          <div>
            <span className="block text-sm font-medium text-slate-700">
              Carpeta local vinculada <span className="text-red-500">*</span>
            </span>
            <div className="mt-1.5 flex items-center gap-2">
              <div className="min-w-0 flex-1 rounded-lg border border-slate-300 bg-slate-50 px-3 py-2 font-mono text-xs text-slate-700 truncate">
                {folderPath || 'Ninguna carpeta seleccionada'}
              </div>
              <button
                type="button"
                onClick={handlePickFolder}
                className="inline-flex shrink-0 items-center gap-1.5 rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50"
              >
                <FolderSearch className="h-4 w-4" />
                Seleccionar carpeta
              </button>
            </div>

            {inspecting && (
              <p className="mt-2 text-xs text-slate-500">Verificando carpeta...</p>
            )}

            {!inspecting && inspection && (
              <div className="mt-2.5 rounded-lg border border-slate-200 bg-slate-50 p-3 text-xs">
                {inspection.folderKind === 'git_repo' ? (
                  <div className="flex items-center gap-1.5 font-medium text-indigo-700">
                    <GitBranch className="h-3.5 w-3.5" />
                    <span>
                      Repositorio Git ·{' '}
                      {inspection.gitHasCommits
                        ? inspection.gitBranch ?? 'HEAD'
                        : `${inspection.gitBranch ?? 'HEAD'} (Sin commits iniciales)`}
                    </span>
                  </div>
                ) : inspection.folderKind === 'standard_folder' ? (
                  <div className="flex items-center gap-1.5 font-medium text-slate-700">
                    <Folder className="h-3.5 w-3.5" />
                    <span>Carpeta estándar · Disponible</span>
                  </div>
                ) : (
                  <div className="font-medium text-amber-700">
                    La carpeta no se encuentra accesible en disco.
                  </div>
                )}

                {hasConflict && (
                  <p className="mt-1.5 font-medium text-red-700">
                    Esta carpeta ya está vinculada al proyecto activo &quot;
                    {inspection.conflictingProjectName}&quot;.
                  </p>
                )}
              </div>
            )}
          </div>

          <div>
            <label
              htmlFor="project-description"
              className="block text-sm font-medium text-slate-700"
            >
              Descripción (opcional)
            </label>
            <textarea
              id="project-description"
              rows={3}
              maxLength={500}
              value={description}
              onChange={(e) => setDescription(e.target.value)}
              placeholder="Notas breves sobre este frente de trabajo..."
              className="mt-1.5 w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 focus:border-blue-500 focus:ring-2 focus:ring-blue-500/20 focus:outline-none"
            />
          </div>

          <div className="flex items-center justify-end gap-2 border-t border-slate-200 pt-4">
            <button
              type="button"
              onClick={onClose}
              className="rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50"
            >
              Cancelar
            </button>
            <button
              type="submit"
              disabled={submitting || hasConflict}
              className="rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium text-white hover:bg-blue-700 disabled:cursor-not-allowed disabled:opacity-50"
            >
              {submitting
                ? 'Guardando...'
                : editingProject
                  ? 'Guardar cambios'
                  : 'Crear proyecto'}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
