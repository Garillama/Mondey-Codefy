import { invoke } from '@tauri-apps/api/core';

import type {
  CreateTaskWorktreeInput,
  LaunchTaskAgentInput,
  OrcaProjectLinkDto,
  RefreshTaskLinksInput,
  TaskOrcaLinkDto,
} from '../types/orca';

export function registerProjectFolderInOrca(projectId: string): Promise<OrcaProjectLinkDto> {
  return invoke<OrcaProjectLinkDto>('orca_register_project_folder', { projectId });
}

export function createTaskWorktree(input: CreateTaskWorktreeInput): Promise<TaskOrcaLinkDto> {
  return invoke<TaskOrcaLinkDto>('orca_create_task_worktree', { input });
}

export function launchTaskAgent(input: LaunchTaskAgentInput): Promise<TaskOrcaLinkDto> {
  return invoke<TaskOrcaLinkDto>('orca_launch_task_agent', { input });
}

export function refreshTaskOrcaLinks(input?: RefreshTaskLinksInput): Promise<TaskOrcaLinkDto[]> {
  return invoke<TaskOrcaLinkDto[]>('orca_refresh_task_links', { input });
}
