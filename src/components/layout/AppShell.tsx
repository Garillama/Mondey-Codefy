import type { ReactNode } from 'react';
import { CalendarDays, FolderKanban, AlertTriangle, RefreshCw } from 'lucide-react';

export type ActiveSection = 'projects' | 'calendar' | 'sync';

interface AppShellProps {
  activeSection: ActiveSection;
  onSelectSection: (section: ActiveSection) => void;
  unscheduledTasksCount?: number;
  activeProjectsCount: number;
  degradedProjectsCount: number;
  children: ReactNode;
}

export function AppShell({
  activeSection,
  onSelectSection,
  unscheduledTasksCount = 0,
  activeProjectsCount,
  degradedProjectsCount,
  children,
}: AppShellProps) {
  return (
    <div className="flex h-full min-h-screen bg-slate-50 text-slate-900">
      <aside className="flex w-64 shrink-0 flex-col border-r border-slate-200 bg-white">
        <div className="border-b border-slate-200 px-5 py-4">
          <div className="flex items-center gap-2.5">
            <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-blue-600 text-sm font-bold text-white">
              M
            </div>
            <div>
              <h1 className="text-sm font-semibold tracking-tight text-slate-900">
                Mondey-Codefy
              </h1>
              <p className="text-xs text-slate-500">Espacio local + Orca</p>
            </div>
          </div>
        </div>

        <nav className="flex-1 space-y-1 p-3" aria-label="Navegación principal">
          <button
            type="button"
            onClick={() => onSelectSection('calendar')}
            className={`flex w-full items-center justify-between rounded-lg px-3 py-2 text-sm font-medium transition ${
              activeSection === 'calendar'
                ? 'bg-blue-50 text-blue-700'
                : 'text-slate-600 hover:bg-slate-100 hover:text-slate-900'
            }`}
          >
            <span className="flex items-center gap-2.5">
              <CalendarDays className="h-4 w-4" />
              Calendario
            </span>
            <span
              className="rounded-full bg-amber-50 px-2 py-0.5 text-xs font-semibold text-amber-700"
              title={`Tareas sin programar: ${unscheduledTasksCount}`}
            >
              <span className="sr-only">Tareas sin programar: </span>
              {unscheduledTasksCount}
            </span>
          </button>

          <button
            type="button"
            onClick={() => onSelectSection('projects')}
            className={`flex w-full items-center justify-between rounded-lg px-3 py-2 text-sm font-medium transition ${
              activeSection === 'projects'
                ? 'bg-blue-50 text-blue-700'
                : 'text-slate-600 hover:bg-slate-100 hover:text-slate-900'
            }`}
          >
            <span className="flex items-center gap-2.5">
              <FolderKanban className="h-4 w-4" />
              Proyectos
            </span>
            <span className="rounded-full bg-slate-100 px-2 py-0.5 text-xs font-semibold text-slate-700">
              {activeProjectsCount}
            </span>
          </button>

          <button
            type="button"
            onClick={() => onSelectSection('sync')}
            className={`flex w-full items-center gap-2.5 rounded-lg px-3 py-2 text-sm font-medium transition ${
              activeSection === 'sync'
                ? 'bg-blue-50 text-blue-700'
                : 'text-slate-600 hover:bg-slate-100 hover:text-slate-900'
            }`}
          >
            <RefreshCw aria-hidden="true" className="h-4 w-4" />
            Sincronización
          </button>
        </nav>

        <div className="border-t border-slate-200 p-4 text-xs text-slate-500">
          {degradedProjectsCount > 0 ? (
            <div className="flex items-start gap-2 rounded-lg border border-amber-200 bg-amber-50 p-2.5 text-amber-800">
              <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0" />
              <span>
                {degradedProjectsCount}{' '}
                {degradedProjectsCount === 1
                  ? 'carpeta requiere revisión'
                  : 'carpetas requieren revisión'}
              </span>
            </div>
          ) : (
            <p>Todas las carpetas activas están verificadas localmente.</p>
          )}
        </div>
      </aside>

      <main className="flex-1 overflow-y-auto">{children}</main>
    </div>
  );
}
