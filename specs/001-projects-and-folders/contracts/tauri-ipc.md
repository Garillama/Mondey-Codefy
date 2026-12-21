# Contract: Tauri v2 IPC Commands (`001-projects-and-folders`)

Toda comunicación entre el frontend React (`src/`) y el backend Rust (`src-tauri/`) se realiza exclusivamente mediante `invoke` de `@tauri-apps/api/core` con serialización JSON en `camelCase`.

## 1. Tipos Compartidos (DTOs)

```ts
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
  | 'STORAGE_ERROR'
  | 'OS_OPEN_ERROR';

export interface CommandErrorDto {
  code: CommandErrorCode;
  message: string; // Mensaje listo para mostrar en español, sin secretos ni trazas internas crudas
  conflictingProjectName?: string | null;
}
```

---

## 2. Comandos Expuestos por `src-tauri`

| Comando Tauri | Argumentos (`camelCase`) | Retorno | Propósito y Reglas |
| :--- | :--- | :--- | :--- |
| `inspect_folder` | `{ path: string, excludeProjectId?: string }` | `FolderInspectionDto` | Previsualiza en el formulario si la ruta seleccionada es Git o carpeta estándar y si colisiona con otro proyecto activo antes de guardar. |
| `list_projects` | `{ filter?: ListProjectsFilter }` | `ProjectDto[]` | Lista proyectos filtrados por `status` (por defecto `'active'`) y búsqueda `query` sobre `name` o `folder_path`. Si `revalidate: true`, revalida salud en disco antes de devolver. |
| `create_project` | `{ input: CreateProjectInput }` | `ProjectDto` | Valida campos y carpeta, verifica unicidad activa de `canonical_path`, inserta en SQLite y devuelve el proyecto creado (`FR-002`, `FR-004`, `FR-005`). |
| `update_project` | `{ input: UpdateProjectInput }` | `ProjectDto` | Actualiza metadatos y/o carpeta vinculada reejecutando inspección y unicidad (`FR-009`). |
| `relocate_project_folder` | `{ id: string, newPath: string }` | `ProjectDto` | Acción rápida para relocalizar un proyecto cuya carpeta estaba en `'not_found'` o `'access_denied'` (`US3`). |
| `set_project_status` | `{ id: string, status: ProjectStatus }` | `ProjectDto` | Archiva o restaura un proyecto. Al pasar a `'active'`, verifica que `canonical_path` no esté ocupado por otro proyecto activo (`FR-010`). |
| `delete_project` | `{ id: string }` | `void` (`null`) | Elimina únicamente el registro en SQLite; jamás borra archivos en disco (`FR-010`). |
| `revalidate_projects` | `{ id?: string }` | `ProjectDto[]` | Reinspecciona en disco todos los proyectos (o uno específico) actualizando `folder_health`, `git_branch` y `last_verified_at` (`FR-011`). |
| `open_project_folder` | `{ id: string }` | `void` (`null`) | Busca el proyecto por `id` en Rust, confirma `folder_health == 'available'` y abre su directorio en el administrador de archivos del SO (`FR-012`). |

---

## 3. Frontera de Seguridad (`src-tauri/capabilities/default.json`)

Permisos autorizados para la ventana `main`:
- `core:default`
- `dialog:allow-open` *(únicamente para invocar el selector nativo de carpetas)*

Permisos explícitamente **prohibidos** para el WebView:
- Sin `shell:*`
- Sin `fs:allow-read*` / `fs:allow-write*` / `fs:allow-remove*`
- Sin `opener:allow-open-path` ni `opener:allow-open-url` directos desde JavaScript
