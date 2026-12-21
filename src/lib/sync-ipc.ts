import { invoke } from '@tauri-apps/api/core';

import type {
  McpServerCheckDto,
  McpServerSummaryDto,
  ProjectSyncBindingDto,
  SaveSyncBindingInput,
  SyncProjectInput,
  SyncRunSummaryDto,
} from '../types/sync';

export function listMcpServers(): Promise<McpServerSummaryDto[]> {
  return invoke<McpServerSummaryDto[]>('list_mcp_servers');
}

export function checkMcpServer(serverName: string): Promise<McpServerCheckDto> {
  return invoke<McpServerCheckDto>('check_mcp_server', { serverName });
}

export function listProjectBindings(): Promise<ProjectSyncBindingDto[]> {
  return invoke<ProjectSyncBindingDto[]>('list_project_bindings');
}

export function saveProjectBinding(input: SaveSyncBindingInput): Promise<ProjectSyncBindingDto> {
  return invoke<ProjectSyncBindingDto>('save_project_binding', { input });
}

export function deleteProjectBinding(projectId: string): Promise<void> {
  return invoke<void>('delete_project_binding', { projectId });
}

export function syncProjectTasks(input: SyncProjectInput): Promise<SyncRunSummaryDto> {
  return invoke<SyncRunSummaryDto>('sync_project_tasks', { input });
}

export function listSyncRuns(projectId?: string): Promise<SyncRunSummaryDto[]> {
  return invoke<SyncRunSummaryDto[]>('list_sync_runs', { projectId });
}
