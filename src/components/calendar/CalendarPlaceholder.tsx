import { CalendarDays, FolderKanban } from 'lucide-react';

interface CalendarPlaceholderProps {
  activeProjectsCount: number;
  onGoToProjects: () => void;
}

export function CalendarPlaceholder({
  activeProjectsCount,
  onGoToProjects,
}: CalendarPlaceholderProps) {
  return (
    <div className="mx-auto flex h-full max-w-3xl flex-col items-center justify-center px-6 py-16 text-center">
      <div className="mb-4 flex h-14 w-14 items-center justify-center rounded-2xl bg-blue-50 text-blue-600">
        <CalendarDays className="h-7 w-7" />
      </div>
      <h2 className="text-xl font-semibold text-slate-900">
        Calendario de tareas (Fase 2)
      </h2>
      <p className="mt-2 max-w-xl text-sm text-slate-600">
        El calendario interactivo con vistas de Mes, Semana, Día, Agenda y
        reprogramación por arrastrar y soltar se habilitará en la siguiente entrega
        (<code className="rounded bg-slate-100 px-1.5 py-0.5 text-xs">002-calendar-task-manager</code>).
      </p>
      <p className="mt-3 text-sm font-medium text-slate-700">
        Actualmente tienes{' '}
        <span className="text-blue-700">{activeProjectsCount}</span>{' '}
        {activeProjectsCount === 1 ? 'proyecto activo' : 'proyectos activos'} listos
        para recibir tareas y vincularse con MCP y Orca.
      </p>
      <button
        type="button"
        onClick={onGoToProjects}
        className="mt-6 inline-flex items-center gap-2 rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium text-white hover:bg-blue-700"
      >
        <FolderKanban className="h-4 w-4" />
        Ir a Proyectos
      </button>
    </div>
  );
}
