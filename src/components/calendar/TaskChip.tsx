import type { DragEvent, JSX } from 'react';

import { formatTimeRange, isTaskOverdue } from '../../lib/calendar-dates';
import { ORCA_AGENT_STATUS_LABELS, type OrcaAgentStatus } from '../../types/orca';
import {
  TASK_DRAG_MIME,
  TASK_PRIORITY_LABELS,
  TASK_STATUS_LABELS,
  isCompletedTaskStatus,
  type TaskDto,
} from '../../types/task';

const ORCA_STATUS_COLORS: Record<OrcaAgentStatus, string> = {
  idle: 'bg-slate-100 text-slate-700',
  running: 'bg-indigo-100 text-indigo-800',
  waiting: 'bg-amber-100 text-amber-800',
  done: 'bg-green-100 text-green-800',
  failed: 'bg-red-100 text-red-800',
  unknown: 'bg-slate-100 text-slate-700',
};

export interface TaskChipProps {
  task: TaskDto;
  onClick?: (task: TaskDto) => void;
  onDragStart?: (event: DragEvent<HTMLElement>, task: TaskDto) => void;
  compact?: boolean;
  draggable?: boolean;
  className?: string;
}

export function TaskChip({
  task,
  onClick,
  onDragStart,
  compact = false,
  draggable = true,
  className = '',
}: TaskChipProps): JSX.Element {
  const status = TASK_STATUS_LABELS[task.status];
  const priority = TASK_PRIORITY_LABELS[task.priority];
  const overdue = isTaskOverdue(task);
  const time = task.startTime ? formatTimeRange(task.startTime, task.endTime) : null;
  const { orcaLink } = task;
  const orcaLabel = orcaLink && `Orca · ${ORCA_AGENT_STATUS_LABELS[orcaLink.agentStatus]}`;
  const label = [task.title, status, `Prioridad ${priority}`, overdue && 'Vencida', time, task.ticket, orcaLabel]
    .filter(Boolean)
    .join(' · ');

  return (
    <div
      role="button"
      tabIndex={0}
      draggable={draggable}
      data-task-id={task.id}
      aria-label={label}
      title={task.title}
      style={{ borderLeftColor: task.projectColor }}
      className={`flex min-w-0 cursor-pointer flex-col rounded-lg border border-l-4 border-slate-200 bg-white text-left text-slate-600 shadow-xs transition hover:bg-blue-50 focus-visible:ring-2 focus-visible:ring-blue-500 focus-visible:outline-none ${
        compact ? 'gap-0.5 px-1.5 py-1 text-[11px]' : 'gap-1 px-3 py-2 text-xs'
      } ${isCompletedTaskStatus(task.status) ? 'opacity-65' : ''} ${className}`}
      onClick={(event) => {
        event.stopPropagation();
        onClick?.(task);
      }}
      onKeyDown={(event) => {
        if (event.key === 'Enter' || event.key === ' ') {
          event.preventDefault();
          event.stopPropagation();
          onClick?.(task);
        }
      }}
      onDragStart={(event) => {
        if (event.dataTransfer) {
          event.dataTransfer.setData(TASK_DRAG_MIME, task.id);
          event.dataTransfer.effectAllowed = 'move';
        }
        onDragStart?.(event, task);
      }}
    >
      {(time || task.ticket) && (
        <div className="flex flex-wrap items-center gap-x-2">
          {time && <span className="tabular-nums">{time}</span>}
          {task.ticket && <span className="truncate font-mono">{task.ticket}</span>}
        </div>
      )}
      <span
        className={`font-semibold text-slate-900 ${compact ? 'truncate text-xs' : 'text-sm wrap-anywhere'} ${
          task.status === 'done' ? 'line-through decoration-slate-400' : ''
        }`}
      >
        {task.title}
      </span>
      <div className="flex flex-wrap items-center gap-1">
        <span>{status}</span>
        <span
          data-priority={task.priority}
          className="rounded bg-slate-100 px-1 font-medium data-[priority=critical]:bg-red-50 data-[priority=critical]:text-red-800 data-[priority=high]:bg-amber-50 data-[priority=high]:text-amber-800"
        >
          {priority}
        </span>
        {overdue && (
          <span className="rounded bg-red-100 px-1 font-semibold text-red-800">Vencida</span>
        )}
        {orcaLink && (
          <span
            data-orca-status={orcaLink.agentStatus}
            title={[orcaLabel, orcaLink.agentName, orcaLink.branch, orcaLink.worktreePath]
              .filter(Boolean)
              .join(' · ')}
            className={`rounded px-1 font-medium ${ORCA_STATUS_COLORS[orcaLink.agentStatus]}`}
          >
            {orcaLabel}
          </span>
        )}
      </div>
    </div>
  );
}
