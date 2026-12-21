import { useEffect, useState, type FormEvent, type JSX } from 'react';
import { X } from 'lucide-react';

import { isValidTimeString, pad2, validateTimeRange } from '../../lib/calendar-dates';
import { parseCommandError } from '../../lib/tauri';
import type { ProjectDto } from '../../types/project';
import {
  TASK_PRIORITY_OPTIONS,
  TASK_STATUS_OPTIONS,
  type CreateTaskInput,
  type TaskPriority,
  type TaskStatus,
} from '../../types/task';

export interface TaskFormDialogProps {
  open: boolean;
  projects: ProjectDto[];
  initialDate?: string | null;
  initialStartTime?: string | null;
  onClose: () => void;
  onSubmit: (input: CreateTaskInput) => Promise<void>;
  onGoToProjects: () => void;
}

type DateMode = 'none' | 'all_day' | 'timed';

function defaultEndTime(start: string): string {
  if (!isValidTimeString(start)) return '';
  const [hour, minute] = start.split(':');
  return hour === '23' ? '23:59' : `${pad2(Number(hour) + 1)}:${minute}`;
}

const fieldClass =
  'mt-1.5 block w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm font-normal text-slate-900 focus:border-blue-500 focus:ring-2 focus:ring-blue-500/20 focus:outline-none';
const primaryClass =
  'rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium text-white hover:bg-blue-700 disabled:cursor-not-allowed disabled:opacity-50';
const footerClass = 'flex justify-end gap-2 border-t border-slate-200 pt-4';

export function TaskFormDialog({
  open,
  projects,
  initialDate,
  initialStartTime,
  onClose,
  onSubmit,
  onGoToProjects,
}: TaskFormDialogProps): JSX.Element | null {
  const activeProjects = projects.filter((project) => project.status === 'active');
  const firstProjectId = activeProjects[0]?.id ?? '';
  const activeProjectIds = JSON.stringify(activeProjects.map((project) => project.id));
  const [projectId, setProjectId] = useState(firstProjectId);
  const [title, setTitle] = useState('');
  const [ticket, setTicket] = useState('');
  const [status, setStatus] = useState<TaskStatus>('todo');
  const [priority, setPriority] = useState<TaskPriority>('medium');
  const [mode, setMode] = useState<DateMode>('none');
  const [date, setDate] = useState('');
  const [start, setStart] = useState('');
  const [end, setEnd] = useState('');
  const [notes, setNotes] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);

  useEffect(() => {
    if (!open) return;
    const initialStart = initialDate && initialStartTime ? initialStartTime : '';
    setProjectId(firstProjectId);
    setTitle('');
    setTicket('');
    setStatus('todo');
    setPriority('medium');
    setMode(initialStart ? 'timed' : initialDate ? 'all_day' : 'none');
    setDate(initialDate ?? '');
    setStart(initialStart);
    setEnd(defaultEndTime(initialStart));
    setNotes('');
    setError(null);
  }, [open, initialDate, initialStartTime, firstProjectId, activeProjectIds]);

  if (!open) return null;

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (submitting) return;
    if (!title.trim()) return setError('El título de la tarea es obligatorio.');
    if (!activeProjects.some((project) => project.id === projectId)) {
      return setError('Debes seleccionar un proyecto activo.');
    }
    if (mode !== 'none' && !date) return setError('Debes indicar la fecha.');
    if (mode === 'timed') {
      const rangeError = validateTimeRange(start, end);
      if (rangeError) return setError(rangeError);
      if (!start && !end) return setError('Debes indicar hora de inicio y hora de fin.');
    }

    setError(null);
    setSubmitting(true);
    try {
      await onSubmit({
        projectId,
        title: title.trim(),
        ticket: ticket.trim() || null,
        notes: notes.trim() || null,
        status,
        priority,
        scheduledDate: mode === 'none' ? null : date,
        startTime: mode === 'timed' ? start : null,
        endTime: mode === 'timed' ? end : null,
      });
      onClose();
    } catch (err) {
      setError(parseCommandError(err).message);
    } finally {
      setSubmitting(false);
    }
  }

  const cancelButton = (
    <button
      type="button"
      onClick={onClose}
      className="rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50"
    >
      Cancelar
    </button>
  );

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-labelledby="task-form-title"
      className="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/40 p-4"
      onKeyDown={(event) => {
        if (event.key === 'Escape') onClose();
      }}
    >
      <div className="max-h-full w-full max-w-lg overflow-y-auto rounded-2xl border border-slate-200 bg-white shadow-xl">
        <div className="flex items-center justify-between border-b border-slate-200 px-6 py-4">
          <h2 id="task-form-title" className="text-lg font-semibold text-slate-900">
            Nueva tarea
          </h2>
          <button
            type="button"
            aria-label="Cerrar"
            onClick={onClose}
            className="rounded-lg p-1.5 text-slate-500 hover:bg-slate-100 hover:text-slate-700"
          >
            <X className="h-5 w-5" />
          </button>
        </div>

        {activeProjects.length === 0 ? (
          <div className="space-y-4 px-6 py-5 text-sm text-slate-700">
            <p>Para crear una tarea primero necesitas un proyecto activo vinculado a una carpeta.</p>
            <div className={footerClass}>
              {cancelButton}
              <button
                type="button"
                autoFocus
                className={primaryClass}
                onClick={() => {
                  onClose();
                  onGoToProjects();
                }}
              >
                Ir a Proyectos
              </button>
            </div>
          </div>
        ) : (
          <form
            noValidate
            onSubmit={handleSubmit}
            className="grid grid-cols-1 gap-4 px-6 py-5 text-sm font-medium text-slate-700 sm:grid-cols-2"
          >
            <div>
              <label htmlFor="task-project">Proyecto</label>
              <select
                id="task-project"
                required
                className={fieldClass}
                value={projectId}
                onChange={(e) => setProjectId(e.target.value)}
              >
                {activeProjects.map((project) => (
                  <option key={project.id} value={project.id}>{project.name}</option>
                ))}
              </select>
            </div>
            <div>
              <label htmlFor="task-ticket">Ticket (opcional)</label>
              <input
                id="task-ticket"
                maxLength={40}
                className={fieldClass}
                value={ticket}
                onChange={(e) => setTicket(e.target.value)}
              />
            </div>
            <div className="col-span-full">
              <label htmlFor="task-title">Título</label>
              <input
                id="task-title"
                required
                autoFocus
                maxLength={160}
                className={fieldClass}
                value={title}
                onChange={(e) => setTitle(e.target.value)}
              />
            </div>
            <div>
              <label htmlFor="task-status">Estado</label>
              <select
                id="task-status"
                className={fieldClass}
                value={status}
                onChange={(e) => setStatus(e.target.value as TaskStatus)}
              >
                {TASK_STATUS_OPTIONS.map(({ value, label }) => (
                  <option key={value} value={value}>{label}</option>
                ))}
              </select>
            </div>
            <div>
              <label htmlFor="task-priority">Prioridad</label>
              <select
                id="task-priority"
                className={fieldClass}
                value={priority}
                onChange={(e) => setPriority(e.target.value as TaskPriority)}
              >
                {TASK_PRIORITY_OPTIONS.map(({ value, label }) => (
                  <option key={value} value={value}>{label}</option>
                ))}
              </select>
            </div>
            <div className={mode === 'none' ? 'col-span-full' : undefined}>
              <label htmlFor="task-date-mode">Modalidad de fecha</label>
              <select
                id="task-date-mode"
                className={fieldClass}
                value={mode}
                onChange={(e) => {
                  setMode(e.target.value as DateMode);
                  setError(null);
                }}
              >
                <option value="none">Sin fecha</option>
                <option value="all_day">Día completo</option>
                <option value="timed">Bloque horario</option>
              </select>
            </div>
            {mode !== 'none' && (
              <div>
                <label htmlFor="task-date">Fecha</label>
                <input
                  id="task-date"
                  type="date"
                  required
                  className={fieldClass}
                  value={date}
                  onChange={(e) => setDate(e.target.value)}
                />
              </div>
            )}
            {mode === 'timed' && (
              <>
                <div>
                  <label htmlFor="task-start-time">Hora de inicio</label>
                  <input
                    id="task-start-time"
                    type="time"
                    required
                    className={fieldClass}
                    value={start}
                    onChange={(e) => setStart(e.target.value)}
                  />
                </div>
                <div>
                  <label htmlFor="task-end-time">Hora de fin</label>
                  <input
                    id="task-end-time"
                    type="time"
                    required
                    className={fieldClass}
                    value={end}
                    onChange={(e) => setEnd(e.target.value)}
                  />
                </div>
              </>
            )}
            <div className="col-span-full">
              <label htmlFor="task-notes">Notas y entregables (opcional)</label>
              <textarea
                id="task-notes"
                rows={3}
                maxLength={4000}
                className={fieldClass}
                value={notes}
                onChange={(e) => setNotes(e.target.value)}
              />
            </div>
            {error && (
              <div
                role="alert"
                className="col-span-full rounded-lg border border-red-200 bg-red-50 px-3 py-2 text-red-700"
              >
                {error}
              </div>
            )}
            <div className={`col-span-full ${footerClass}`}>
              {cancelButton}
              <button type="submit" disabled={submitting} className={primaryClass}>
                {submitting ? 'Guardando...' : 'Crear tarea'}
              </button>
            </div>
          </form>
        )}
      </div>
    </div>
  );
}
