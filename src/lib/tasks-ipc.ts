import { invoke } from '@tauri-apps/api/core';

import type {
  CreateTaskInput,
  ListTasksFilter,
  ScheduleTaskInput,
  TaskDto,
  TaskStatus,
  UpdateTaskInput,
} from '../types/task';

export function listTasks(filter?: ListTasksFilter): Promise<TaskDto[]> {
  return invoke<TaskDto[]>('list_tasks', { filter });
}

export function getTask(id: string): Promise<TaskDto> {
  return invoke<TaskDto>('get_task', { id });
}

export function createTask(input: CreateTaskInput): Promise<TaskDto> {
  return invoke<TaskDto>('create_task', { input });
}

export function updateTask(input: UpdateTaskInput): Promise<TaskDto> {
  return invoke<TaskDto>('update_task', { input });
}

export function scheduleTask(input: ScheduleTaskInput): Promise<TaskDto> {
  return invoke<TaskDto>('schedule_task', { input });
}

export function setTaskStatus(id: string, status: TaskStatus): Promise<TaskDto> {
  return invoke<TaskDto>('set_task_status', { id, status });
}

export function deleteTask(id: string): Promise<void> {
  return invoke<void>('delete_task', { id });
}

export function countProjectTasks(projectId: string): Promise<number> {
  return invoke<number>('count_project_tasks', { projectId });
}
