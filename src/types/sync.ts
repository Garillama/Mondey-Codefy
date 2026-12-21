export type McpTransportKind = 'stdio' | 'http';

export interface McpServerSummaryDto {
  serverName: string;
  transport: McpTransportKind;
  configured: boolean;
  command: string | null; // ejecutable/comando, sin args ni env
  url: string | null;     // URL sin credenciales embebidas
  envKeys: string[];      // solo nombres de variables de entorno, nunca valores
}

export interface McpToolSummaryDto {
  name: string;
  description: string | null;
}

export interface McpServerCheckDto {
  serverName: string;
  connected: boolean;
  protocolVersion: string | null;
  serverInfoName: string | null;
  toolCount: number;
  tools: McpToolSummaryDto[];
  message: string | null; // error/success redactado
}

export type SyncProvider = 'teable';
export type SyncDirection = 'pull' | 'push' | 'both';
export type SyncRunStatus = 'success' | 'partial' | 'error';

export interface ProjectSyncBindingDto {
  projectId: string;
  projectName: string;
  provider: SyncProvider;
  serverName: string;
  remoteBaseId: string | null;
  remoteTableId: string | null;
  remoteViewId: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface SaveSyncBindingInput {
  projectId: string;
  provider: SyncProvider;
  serverName: string;
  remoteBaseId?: string | null;
  remoteTableId?: string | null;
  remoteViewId?: string | null;
}

export interface SyncProjectInput {
  projectId: string;
  direction: SyncDirection;
}

export interface SyncRunSummaryDto {
  id: string;
  projectId: string;
  provider: SyncProvider;
  direction: SyncDirection;
  status: SyncRunStatus;
  pulled: number;
  pushed: number;
  createdRemote: number;
  updatedRemote: number;
  createdLocal: number;
  updatedLocal: number;
  skipped: number;
  errorCount: number;
  errors: string[];
  startedAt: string;
  finishedAt: string | null;
}
