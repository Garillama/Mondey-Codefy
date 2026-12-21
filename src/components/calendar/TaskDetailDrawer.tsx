import { useEffect, useRef, useState, type JSX } from 'react';
import { X } from 'lucide-react';

import { formatTimeRange, isTaskOverdue, validateTimeRange } from '../../lib/calendar-dates';
import { parseCommandError } from '../../lib/tauri';
import { ORCA_AGENT_OPTIONS, ORCA_AGENT_STATUS_LABELS, type OrcaAgentId } from '../../types/orca';
import type { ProjectDto } from '../../types/project';
import {
  TASK_PRIORITY_LABELS,
  TASK_PRIORITY_OPTIONS,
  TASK_STATUS_LABELS,
  TASK_STATUS_OPTIONS,
  type TaskDto,
  type TaskPriority,
  type TaskStatus,
  type UpdateTaskInput,
} from '../../types/task';

export interface TaskDetailDrawerProps {
  task: TaskDto | null;
  projects: ProjectDto[];
  onClose: () => void;
  onUpdate: (input: UpdateTaskInput) => Promise<void>;
  onStatusChange: (taskId: string, status: TaskStatus) => Promise<void>;
  onDelete: (taskId: string) => Promise<void>;
  onOpenFolder: (projectId: string) => Promise<void>;
  onRegisterInOrca?: (projectId: string) => Promise<void>;
  onCreateWorktree?: (taskId: string) => Promise<void>;
  onLaunchAgent?: (taskId: string, agent: OrcaAgentId) => Promise<void>;
  onRefreshOrcaLinks?: () => Promise<void>;
}

type Action = 'saving' | 'updatingStatus' | 'priority' | 'deleting' | 'opening'
  | 'orcaRegister' | 'orcaWorktree' | 'orcaLaunch' | 'orcaRefresh';

const orcaNotices: Partial<Record<Action, string>> = {
  orcaRegister: 'Proyecto registrado en Orca.',
  orcaWorktree: 'Worktree asegurado en Orca.',
  orcaLaunch: 'Orca abierto y agente lanzado en el worktree.',
  orcaRefresh: 'Estado de Orca actualizado.',
};

const fieldClass =
  'mt-1.5 block w-full rounded-lg border border-slate-300 bg-white px-3 py-2 font-normal text-slate-900 focus:border-blue-500 focus:ring-2 focus:ring-blue-500/20 focus:outline-none';
const quickClass =
  'rounded-lg border border-slate-200 px-2.5 py-1.5 text-xs font-medium hover:bg-slate-50 aria-pressed:border-blue-600 aria-pressed:bg-blue-50 aria-pressed:text-blue-800 disabled:opacity-60';
const primaryClass =
  'rounded-lg bg-blue-600 px-4 py-2 font-medium text-white hover:bg-blue-700 disabled:opacity-50';

function buildInput(task: UpdateTaskInput): UpdateTaskInput {
  return {
    id: task.id,
    projectId: task.projectId,
    title: task.title.trim(),
    ticket: task.ticket?.trim() || null,
    notes: task.notes?.trim() || null,
    status: task.status,
    priority: task.priority,
    scheduledDate: task.scheduledDate || null,
    startTime: task.scheduledDate ? task.startTime || null : null,
    endTime: task.scheduledDate ? task.endTime || null : null,
  };
}

export function TaskDetailDrawer(props: TaskDetailDrawerProps): JSX.Element | null {
  if (!props.task) return null;
  return <TaskPanel key={props.task.id} {...props} task={props.task} />;
}

function TaskPanel({
  task, projects, onClose, onUpdate, onStatusChange, onDelete, onOpenFolder,
  onRegisterInOrca, onCreateWorktree, onLaunchAgent, onRefreshOrcaLinks,
}: TaskDetailDrawerProps & { task: TaskDto }): JSX.Element {
  const link = task.orcaLink;
  const linkedAgent = ORCA_AGENT_OPTIONS.find(option => option.value === link?.agentName)?.value ?? 'claude';
  const [agent, setAgent] = useState<OrcaAgentId>(linkedAgent);
  const [orcaNotice, setOrcaNotice] = useState<string | null>(null);
  const [changes, setChanges] = useState<Partial<UpdateTaskInput>>({});
  const [pending, setPending] = useState<Action | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [confirming, setConfirming] = useState(false);
  const quickChange = useRef<Pick<UpdateTaskInput, 'status'> | Pick<UpdateTaskInput, 'priority'> | null>(null);
  const busy = pending !== null;
  const form = { ...task, ...changes };
  const available = task.projectFolderHealth === 'available';
  const choices = projects.filter(p => p.status === 'active' || p.id === task.projectId);

  useEffect(() => {
    // Una acción rápida solo reemplaza su propio campo en el borrador.
    const quick = quickChange.current;
    quickChange.current = null;
    if (quick && 'status' in quick && quick.status === task.status) {
      setChanges(({ status, ...rest }) => rest);
    } else if (quick && 'priority' in quick && quick.priority === task.priority) {
      setChanges(({ priority, ...rest }) => rest);
    } else {
      setChanges({});
    }
    setError(null);
    setConfirming(false);
    setAgent(linkedAgent);
    setOrcaNotice(null);
  }, [task.id, task.updatedAt]);

  async function run(action: Action, perform: () => Promise<void>) {
    if (busy) return;
    setPending(action);
    setError(null);
    setOrcaNotice(null);
    try {
      await perform();
      setOrcaNotice(orcaNotices[action] ?? null);
    } catch (cause) {
      quickChange.current = null;
      setError(parseCommandError(cause).message);
    } finally {
      setPending(null);
    }
  }

  function save() {
    quickChange.current = null;
    if (!form.title.trim()) return setError('El título de la tarea es obligatorio.');
    if (!form.scheduledDate && (form.startTime || form.endTime)) {
      return setError('Debes indicar una fecha para asignar un horario.');
    }
    const rangeError = validateTimeRange(form.startTime, form.endTime);
    if (rangeError) return setError(rangeError);
    void run('saving', () => onUpdate(buildInput(form)));
  }

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center overflow-y-auto bg-slate-900/50 p-4"
      onClick={event => {
        if (event.target === event.currentTarget && !busy) onClose();
      }}
    >
      <section
        role="dialog"
        aria-modal="true"
        aria-labelledby="task-detail-title"
        className="my-auto max-h-[90vh] w-full max-w-2xl overflow-y-auto rounded-2xl border border-slate-200 bg-white text-sm text-slate-700 shadow-2xl"
        onKeyDown={event => {
          if (event.key === 'Escape' && !busy) onClose();
        }}
      >
        <header className="sticky top-0 z-10 flex items-start justify-between gap-3 border-b border-slate-200 bg-white px-6 py-5">
          <div className="min-w-0 space-y-2">
            <p className="flex items-center gap-2 font-medium">
              <span className="size-3 shrink-0 rounded-full" style={{ backgroundColor: task.projectColor }} />
              <span className="truncate">{task.projectName}</span>
            </p>
            <h2 id="task-detail-title" className="text-xl font-semibold wrap-anywhere text-slate-900">
              {task.title}
            </h2>
            <div className="flex flex-wrap gap-2 text-xs font-medium">
              <span className="rounded bg-slate-100 px-2 py-1">{TASK_STATUS_LABELS[task.status]}</span>
              <span className="rounded bg-slate-100 px-2 py-1">Prioridad {TASK_PRIORITY_LABELS[task.priority]}</span>
              {isTaskOverdue(task) && <span className="rounded bg-red-100 px-2 py-1 text-red-800">Vencida</span>}
            </div>
            <p>{task.scheduledDate
              ? `${task.scheduledDate} · ${formatTimeRange(task.startTime, task.endTime) || 'Día completo'}`
              : 'Sin programar'}</p>
            {task.completedAt && (
              <p>Completada el <time dateTime={task.completedAt}>{new Date(task.completedAt).toLocaleString('es-MX')}</time></p>
            )}
          </div>
          <button type="button" autoFocus aria-label="Cerrar" disabled={busy} onClick={onClose}
            className="rounded-lg p-1.5 text-slate-500 hover:bg-slate-100">
            <X className="size-5" />
          </button>
        </header>

        {error && (
          <p role="alert" className="sticky top-0 z-10 border-b border-red-200 bg-red-50 px-6 py-3 text-red-800">
            {error}
          </p>
        )}

        <div className="space-y-6 px-6 py-5">
          <fieldset disabled={busy} className="flex flex-wrap gap-2">
            <legend className="mb-2 font-semibold">Cambiar estado</legend>
            {TASK_STATUS_OPTIONS.map(({ value, label }) => (
              <button key={value} type="button" aria-pressed={task.status === value} className={quickClass}
                onClick={() => run('updatingStatus', () => {
                  quickChange.current = { status: value };
                  return onStatusChange(task.id, value);
                })}>
                {label}
              </button>
            ))}
          </fieldset>
          <fieldset disabled={busy} className="flex flex-wrap gap-2">
            <legend className="mb-2 font-semibold">Cambiar prioridad</legend>
            {TASK_PRIORITY_OPTIONS.map(({ value, label }) => (
              <button key={value} type="button" aria-pressed={task.priority === value} className={quickClass}
                onClick={() => run('priority', () => {
                  quickChange.current = { priority: value };
                  return onUpdate({ ...buildInput(task), priority: value });
                })}>
                {label}
              </button>
            ))}
          </fieldset>

          <section className="space-y-2 rounded-xl border border-slate-200 bg-slate-50 p-4">
            <h3 className="font-semibold text-slate-900">Espacio de trabajo local</h3>
            <p className="wrap-anywhere">{task.projectName}</p>
            <p className="truncate font-mono text-xs" title={task.projectFolderPath}>{task.projectFolderPath}</p>
            {available ? (
              <p className="font-medium text-green-700">Carpeta disponible</p>
            ) : (
              <p className="font-medium text-amber-800">
                {task.projectFolderHealth === 'not_found'
                  ? 'La carpeta ya no existe en esta ubicación. Vuelve a localizarla desde Proyectos.'
                  : 'No tienes permisos de acceso a esta carpeta.'}
              </p>
            )}
            <button type="button" disabled={!available || busy} className={primaryClass}
              onClick={() => run('opening', () => onOpenFolder(task.projectId))}>
              {pending === 'opening' ? 'Abriendo...' : 'Abrir carpeta'}
            </button>
          </section>

          <section className="space-y-3 rounded-xl border border-slate-200 p-4">
            <h3 className="font-semibold text-slate-900">Orca</h3>
            {link ? (
              <div className="space-y-1 wrap-anywhere">
                <p data-orca-panel-status={link.agentStatus} className="font-medium">
                  {ORCA_AGENT_STATUS_LABELS[link.agentStatus]}
                </p>
                {link.worktreePath && <p className="font-mono text-xs">{link.worktreePath}</p>}
                {link.branch && <p>Rama: <code>{link.branch}</code></p>}
                {link.agentName && <p>Agente: {link.agentName}</p>}
              </div>
            ) : <p>Sin worktree vinculado</p>}
            <label htmlFor="task-orca-agent" className="block font-medium">Agente de Orca
              <select id="task-orca-agent" aria-label="Agente de Orca" className={fieldClass}
                value={agent} disabled={busy} onChange={e => setAgent(e.target.value as OrcaAgentId)}>
                {ORCA_AGENT_OPTIONS.map(({ value, label }) => <option key={value} value={value}>{label}</option>)}
              </select>
            </label>
            <div className="flex flex-wrap gap-2">
              <button type="button" className={quickClass} disabled={busy || !onRegisterInOrca}
                onClick={() => onRegisterInOrca && run('orcaRegister', () => onRegisterInOrca(task.projectId))}>
                {pending === 'orcaRegister' ? 'Registrando...' : 'Registrar en Orca'}
              </button>
              <button type="button" className={quickClass} disabled={busy || !onCreateWorktree}
                onClick={() => onCreateWorktree && run('orcaWorktree', () => onCreateWorktree(task.id))}>
                {pending === 'orcaWorktree' ? 'Creando...' : 'Crear worktree'}
              </button>
              <button type="button" className={primaryClass} disabled={busy || !onLaunchAgent}
                onClick={() => onLaunchAgent && run('orcaLaunch', () => onLaunchAgent(task.id, agent))}>
                {pending === 'orcaLaunch' ? 'Lanzando...' : link ? 'Retomar en Orca' : 'Trabajar en Orca'}
              </button>
              <button type="button" className={quickClass} disabled={busy || !onRefreshOrcaLinks}
                onClick={() => onRefreshOrcaLinks && run('orcaRefresh', onRefreshOrcaLinks)}>
                {pending === 'orcaRefresh' ? 'Actualizando...' : 'Actualizar estado'}
              </button>
            </div>
            {orcaNotice && <p role="status" className="font-medium text-green-700">{orcaNotice}</p>}
          </section>

          <form onSubmit={event => { event.preventDefault(); save(); }}>
            <fieldset disabled={busy} className="grid grid-cols-2 gap-4 font-medium">
              <legend className="mb-3 font-semibold text-slate-900">Editar tarea</legend>
              <label htmlFor="task-detail-project" className="min-w-0">Proyecto
                <select id="task-detail-project" className={fieldClass} value={form.projectId}
                  onChange={e => setChanges({ ...changes, projectId: e.target.value })}>
                  {!choices.some(p => p.id === task.projectId) && (
                    <option value={task.projectId}>{task.projectName}</option>
                  )}
                  {choices.map(p => <option key={p.id} value={p.id}>{p.name}</option>)}
                </select>
              </label>
              <label htmlFor="task-detail-ticket">Ticket
                <input id="task-detail-ticket" className={fieldClass} maxLength={40} value={form.ticket ?? ''}
                  onChange={e => setChanges({ ...changes, ticket: e.target.value })} />
              </label>
              <label htmlFor="task-detail-title-input" className="col-span-full">Título
                <input id="task-detail-title-input" className={fieldClass} required maxLength={160} value={form.title}
                  onChange={e => setChanges({ ...changes, title: e.target.value })} />
              </label>
              <label htmlFor="task-detail-status">Estado
                <select id="task-detail-status" className={fieldClass} value={form.status}
                  onChange={e => setChanges({ ...changes, status: e.target.value as TaskStatus })}>
                  {TASK_STATUS_OPTIONS.map(({ value, label }) => <option key={value} value={value}>{label}</option>)}
                </select>
              </label>
              <label htmlFor="task-detail-priority">Prioridad
                <select id="task-detail-priority" className={fieldClass} value={form.priority}
                  onChange={e => setChanges({ ...changes, priority: e.target.value as TaskPriority })}>
                  {TASK_PRIORITY_OPTIONS.map(({ value, label }) => <option key={value} value={value}>{label}</option>)}
                </select>
              </label>
              <label htmlFor="task-detail-date" className="col-span-full">Fecha programada
                <input id="task-detail-date" className={fieldClass} type="date" value={form.scheduledDate ?? ''}
                  onChange={e => setChanges(e.target.value
                    ? { ...changes, scheduledDate: e.target.value }
                    : { ...changes, scheduledDate: null, startTime: null, endTime: null })} />
              </label>
              <label htmlFor="task-detail-start-time">Hora de inicio
                <input id="task-detail-start-time" className={fieldClass} type="time" value={form.startTime ?? ''}
                  onChange={e => setChanges({ ...changes, startTime: e.target.value })} />
              </label>
              <label htmlFor="task-detail-end-time">Hora de fin
                <input id="task-detail-end-time" className={fieldClass} type="time" value={form.endTime ?? ''}
                  onChange={e => setChanges({ ...changes, endTime: e.target.value })} />
              </label>
              <label htmlFor="task-detail-notes" className="col-span-full">Notas
                <textarea id="task-detail-notes" className={fieldClass} rows={4} maxLength={4000} value={form.notes ?? ''}
                  onChange={e => setChanges({ ...changes, notes: e.target.value })} />
              </label>
              <div className="col-span-full flex justify-end">
                <button type="submit" className={primaryClass}>
                  {pending === 'saving' ? 'Guardando...' : 'Guardar cambios'}
                </button>
              </div>
            </fieldset>
          </form>

          <fieldset disabled={busy} className="border-t border-slate-200 pt-4">
            {confirming ? (
              <>
                <p className="mb-3 font-semibold">¿Eliminar esta tarea permanentemente?</p>
                <div className="flex gap-3">
                  <button type="button" className={quickClass} onClick={() => setConfirming(false)}>Cancelar</button>
                  <button type="button" className="rounded-lg bg-red-700 px-4 py-2 font-medium text-white disabled:opacity-50"
                    onClick={() => run('deleting', () => onDelete(task.id))}>
                    {pending === 'deleting' ? 'Eliminando...' : 'Sí, eliminar'}
                  </button>
                </div>
              </>
            ) : (
              <button type="button" className="font-medium text-red-700 hover:underline" onClick={() => setConfirming(true)}>
                Eliminar tarea
              </button>
            )}
          </fieldset>
        </div>
      </section>
    </div>
  );
}
