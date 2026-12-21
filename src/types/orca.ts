import type { FolderKind } from './project';

export type OrcaAgentId = 'claude' | 'codex' | 'opencode';
export type OrcaAgentStatus = 'idle' | 'running' | 'waiting' | 'done' | 'failed' | 'unknown';

export interface TaskOrcaLinkDto {
  id: string;
  taskId: string;
  projectId: string;
  worktreeId: string | null;
  worktreePath: string | null;
  branch: string | null;
  agentName: string | null;
  agentStatus: OrcaAgentStatus;
  terminalHandle: string | null;
  lastActivityAt: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface OrcaProjectLinkDto {
  projectId: string;
  projectName: string;
  canonicalPath: string;
  folderKind: FolderKind;
  registered: boolean;
  repoId: string | null;
}

export interface CreateTaskWorktreeInput {
  taskId: string;
  referenceUrl?: string | null;
}

export interface LaunchTaskAgentInput {
  taskId: string;
  agent: OrcaAgentId;
  prompt?: string | null;
}

export interface RefreshTaskLinksInput {
  taskId?: string | null;
}

export const ORCA_AGENT_OPTIONS: readonly { value: OrcaAgentId; label: string }[] = [
  { value: 'claude', label: 'Claude' },
  { value: 'codex', label: 'Codex' },
  { value: 'opencode', label: 'OpenCode' },
];

export const ORCA_AGENT_STATUS_LABELS: Record<OrcaAgentStatus, string> = {
  idle: 'Inactivo',
  running: 'En ejecución',
  waiting: 'Esperando',
  done: 'Completado',
  failed: 'Falló',
  unknown: 'Desconocido',
};
