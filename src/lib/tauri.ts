import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';

import type {
  CommandErrorDto,
  CreateProjectInput,
  FolderInspectionDto,
  ListProjectsFilter,
  ProjectDto,
  ProjectStatus,
  UpdateProjectInput,
} from '../types/project';

export async function pickProjectDirectory(defaultPath?: string): Promise<string | null> {
  const selected = await open({
    directory: true,
    multiple: false,
    defaultPath,
    title: 'Seleccionar carpeta del proyecto',
  });
  return typeof selected === 'string' ? selected : null;
}

export function inspectFolder(
  path: string,
  excludeProjectId?: string
): Promise<FolderInspectionDto> {
  return invoke<FolderInspectionDto>('inspect_folder', {
    path,
    excludeProjectId,
  });
}

export function listProjects(filter?: ListProjectsFilter): Promise<ProjectDto[]> {
  return invoke<ProjectDto[]>('list_projects', { filter });
}

export function createProject(input: CreateProjectInput): Promise<ProjectDto> {
  return invoke<ProjectDto>('create_project', { input });
}

export function updateProject(input: UpdateProjectInput): Promise<ProjectDto> {
  return invoke<ProjectDto>('update_project', { input });
}

export function relocateProjectFolder(id: string, newPath: string): Promise<ProjectDto> {
  return invoke<ProjectDto>('relocate_project_folder', { id, newPath });
}

export function setProjectStatus(id: string, status: ProjectStatus): Promise<ProjectDto> {
  return invoke<ProjectDto>('set_project_status', { id, status });
}

export function deleteProject(id: string): Promise<void> {
  return invoke<void>('delete_project', { id });
}

export function revalidateProjects(id?: string): Promise<ProjectDto[]> {
  return invoke<ProjectDto[]>('revalidate_projects', { id });
}

export function openProjectFolder(id: string): Promise<void> {
  return invoke<void>('open_project_folder', { id });
}

export function parseCommandError(error: unknown): CommandErrorDto {
  if (typeof error === 'object' && error !== null) {
    const candidate = error as Partial<CommandErrorDto>;
    if (typeof candidate.code === 'string' && typeof candidate.message === 'string') {
      return {
        code: candidate.code as CommandErrorDto['code'],
        message: candidate.message,
        conflictingProjectName: candidate.conflictingProjectName ?? null,
      };
    }
  }

  if (error instanceof Error && error.message.trim().length > 0) {
    return {
      code: 'STORAGE_ERROR',
      message: error.message,
      conflictingProjectName: null,
    };
  }

  if (typeof error === 'string' && error.trim().length > 0) {
    return {
      code: 'STORAGE_ERROR',
      message: error,
      conflictingProjectName: null,
    };
  }

  return {
    code: 'STORAGE_ERROR',
    message: 'Ocurrió un error inesperado al comunicarse con el sistema local.',
    conflictingProjectName: null,
  };
}
