export type ProjectStatus = 'active' | 'archived';
export type FolderKind = 'git_repo' | 'standard_folder';
export type FolderHealth = 'available' | 'not_found' | 'access_denied';

export interface ProjectDto {
  id: string;
  name: string;
  description: string | null;
  color: string;
  status: ProjectStatus;
  folderPath: string;
  canonicalPath: string;
  folderKind: FolderKind;
  gitBranch: string | null;
  gitHasCommits: boolean;
  folderHealth: FolderHealth;
  lastVerifiedAt: string;
  createdAt: string;
  updatedAt: string;
}

export interface FolderInspectionDto {
  inputPath: string;
  canonicalPath: string | null;
  folderKind: FolderKind | null;
  gitBranch: string | null;
  gitHasCommits: boolean;
  folderHealth: FolderHealth;
  conflictingProjectId: string | null;
  conflictingProjectName: string | null;
}

export interface CreateProjectInput {
  name: string;
  description?: string | null;
  color?: string;
  folderPath: string;
}

export interface UpdateProjectInput {
  id: string;
  name: string;
  description?: string | null;
  color: string;
  folderPath: string;
}

export interface ListProjectsFilter {
  status?: 'active' | 'archived' | 'all';
  query?: string;
  revalidate?: boolean;
}

export type CommandErrorCode =
  | 'VALIDATION_ERROR'
  | 'DUPLICATE_ACTIVE_FOLDER'
  | 'FOLDER_NOT_FOUND'
  | 'FOLDER_ACCESS_DENIED'
  | 'NOT_A_DIRECTORY'
  | 'PROJECT_NOT_FOUND'
  | 'TASK_NOT_FOUND'
  | 'PROJECT_ARCHIVED'
  | 'STORAGE_ERROR'
  | 'OS_OPEN_ERROR'
  | 'MCP_CONFIG_ERROR'
  | 'MCP_CONNECTION_ERROR'
  | 'MCP_PROTOCOL_ERROR'
  | 'SYNC_BINDING_NOT_FOUND'
  | 'SYNC_ERROR'
  | 'ORCA_CLI_NOT_FOUND'
  | 'ORCA_COMMAND_ERROR'
  | 'ORCA_INVALID_OUTPUT'
  | 'ORCA_TASK_LINK_NOT_FOUND';

export interface CommandErrorDto {
  code: CommandErrorCode;
  message: string;
  conflictingProjectName?: string | null;
}

export interface ProjectColorOption {
  hex: string;
  label: string;
}

export const PROJECT_COLOR_PALETTE: ProjectColorOption[] = [
  { hex: '#2563EB', label: 'Azul' },
  { hex: '#16A34A', label: 'Verde' },
  { hex: '#D97706', label: 'Ámbar' },
  { hex: '#DC2626', label: 'Rojo' },
  { hex: '#9333EA', label: 'Violeta' },
  { hex: '#0891B2', label: 'Cian' },
  { hex: '#4F46E5', label: 'Índigo' },
  { hex: '#DB2777', label: 'Rosa' },
];
