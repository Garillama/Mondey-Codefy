import { useState } from 'react';
import { AlertTriangle, X } from 'lucide-react';

import type { ProjectDto } from '../../types/project';

interface DeleteProjectDialogProps {
  project: ProjectDto | null;
  onClose: () => void;
  onConfirm: (project: ProjectDto) => Promise<void>;
}

export function DeleteProjectDialog({
  project,
  onClose,
  onConfirm,
}: DeleteProjectDialogProps) {
  const [deleting, setDeleting] = useState(false);

  if (!project) return null;

  async function handleConfirm() {
    if (!project) return;
    setDeleting(true);
    try {
      await onConfirm(project);
      onClose();
    } finally {
      setDeleting(false);
    }
  }

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/40 p-4"
      role="dialog"
      aria-modal="true"
      aria-labelledby="delete-project-title"
    >
      <div className="w-full max-w-md rounded-2xl border border-slate-200 bg-white shadow-xl">
        <div className="flex items-center justify-between border-b border-slate-200 px-6 py-4">
          <div className="flex items-center gap-2 text-red-600">
            <AlertTriangle className="h-5 w-5" />
            <h2 id="delete-project-title" className="text-base font-semibold text-slate-900">
              Eliminar proyecto
            </h2>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Cerrar"
            className="rounded-lg p-1.5 text-slate-500 hover:bg-slate-100"
          >
            <X className="h-5 w-5" />
          </button>
        </div>

        <div className="space-y-3 px-6 py-5 text-sm text-slate-600">
          <p>
            ¿Seguro que deseas eliminar{' '}
            <span className="font-semibold text-slate-900">{project.name}</span>?
          </p>
          <p className="rounded-lg border border-slate-200 bg-slate-50 p-3 text-xs text-slate-700">
            Esta acción solo eliminará el proyecto dentro de Mondey-Codefy. Ningún
            archivo ni carpeta en tu disco será borrado ni modificado.
          </p>
        </div>

        <div className="flex items-center justify-end gap-2 border-t border-slate-200 px-6 py-4">
          <button
            type="button"
            onClick={onClose}
            className="rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50"
          >
            Cancelar
          </button>
          <button
            type="button"
            disabled={deleting}
            onClick={handleConfirm}
            className="rounded-lg bg-red-600 px-4 py-2 text-sm font-medium text-white hover:bg-red-700 disabled:opacity-50"
          >
            {deleting ? 'Eliminando...' : 'Sí, eliminar'}
          </button>
        </div>
      </div>
    </div>
  );
}
