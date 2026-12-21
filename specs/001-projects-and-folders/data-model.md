# Data Model: Gestión de Proyectos y Vínculo con Carpetas Locales

**Feature**: `001-projects-and-folders`
**Storage Engine**: SQLite local embebido (`mondey_codefy.db` en el directorio `app_data_dir` del sistema operativo)

## 1. Esquema Relacional (`projects`)

Dado que la relación entre `Project` y su `FolderBinding` principal es `1:1` (según `spec.md`), ambos conceptos se persisten de forma atómica en la tabla `projects` (preparada para ser referenciada mediante clave foránea `project_id` por `tasks` en Fase 2, `mcp_sources` en Fase 3 y `orca_workspaces` en Fase 4).

| Columna | Tipo SQLite | Nulo | Descripción y Reglas |
| :--- | :--- | :--- | :--- |
| `id` | `TEXT PRIMARY KEY` | No | UUID v4 generado en Rust. |
| `name` | `TEXT NOT NULL` | No | Nombre visible del proyecto (`trim()`, longitud `1..=100`). |
| `description` | `TEXT` | Sí | Descripción opcional (longitud `<= 500`, `NULL` si vacío). |
| `color` | `TEXT NOT NULL` | No | Color hexadecimal `#RRGGBB` de la paleta del sistema (por defecto `#2563EB`). |
| `status` | `TEXT NOT NULL` | No | `'active'` o `'archived'` (`CHECK (status IN ('active', 'archived'))`). |
| `folder_path` | `TEXT NOT NULL` | No | Ruta absoluta normalizada legible seleccionada por el usuario. |
| `canonical_path` | `TEXT NOT NULL` | No | Ruta real resuelta con `fs::canonicalize` en la última validación exitosa. |
| `folder_kind` | `TEXT NOT NULL` | No | `'git_repo'` o `'standard_folder'` (`CHECK (folder_kind IN ('git_repo', 'standard_folder'))`). |
| `git_branch` | `TEXT` | Sí | Nombre de rama activa (ej. `'main'`), `'HEAD@<sha7>'` si está desacoplado, o `NULL` si es `'standard_folder'`. |
| `git_has_commits` | `INTEGER NOT NULL` | No | `1` si el repositorio Git tiene al menos un commit resuelto; `0` si está vacío o es carpeta estándar. |
| `folder_health` | `TEXT NOT NULL` | No | `'available'`, `'not_found'` o `'access_denied'`. |
| `last_verified_at` | `TEXT NOT NULL` | No | Marca de tiempo UTC ISO-8601 (`YYYY-MM-DDTHH:MM:SSZ`) de la última inspección en disco. |
| `created_at` | `TEXT NOT NULL` | No | Marca de tiempo UTC ISO-8601 de creación. |
| `updated_at` | `TEXT NOT NULL` | No | Marca de tiempo UTC ISO-8601 de última edición de metadatos o carpeta. |

### Índices y Restricciones

```sql
CREATE UNIQUE INDEX IF NOT EXISTS idx_projects_active_canonical_path
  ON projects(canonical_path)
  WHERE status = 'active';

CREATE INDEX IF NOT EXISTS idx_projects_status_updated
  ON projects(status, updated_at DESC);
```

---

## 2. Reglas de Validación de Dominio (Rust)

1. **`name`**: Se aplica `.trim()`. Si queda vacío o supera 100 caracteres Unicode (`.chars().count()`), falla con `VALIDATION_ERROR`.
2. **`description`**: Se aplica `.trim()`. Si queda vacío se almacena como `None` (`NULL`); si supera 500 caracteres falla con `VALIDATION_ERROR`.
3. **`color`**: Debe coincidir con formato `#RRGGBB` válido (insensible a mayúsculas/minúsculas, normalizado a mayúsculas); paleta sugerida en UI: `#2563EB` (Azul), `#16A34A` (Verde), `#D97706` (Ámbar), `#DC2626` (Rojo), `#9333EA` (Violeta), `#0891B2` (Cian), `#4F46E5` (Índigo), `#DB2777` (Rosa).
4. **Vínculo de carpeta al crear / editar / relocalizar**:
   - La ruta debe existir en el momento de vincularla (`FOLDER_NOT_FOUND` si no existe).
   - Debe ser un directorio (`NOT_A_DIRECTORY` si apunta a un archivo) y permitir lectura (`FOLDER_ACCESS_DENIED` si el SO deniega permisos).
   - Si el proyecto está (o pasa a estar) en estado `active`, ningún otro proyecto `active` con distinto `id` puede tener el mismo `canonical_path` (`DUPLICATE_ACTIVE_FOLDER`, incluyendo `conflicting_project_name`).

---

## 3. Transiciones de Estado

### Ciclo de Vida del Proyecto (`ProjectStatus`)
- **`active` → `archived`**: Siempre permitido. Libera la restricción de unicidad activa sobre `canonical_path`.
- **`archived` → `active` (Restaurar)**: Verifica antes de actualizar que ningún otro proyecto `active` use actualmente ese `canonical_path`. Si hay colisión, rechaza la restauración con `DUPLICATE_ACTIVE_FOLDER` indicando qué proyecto activo ocupa la carpeta.
- **`active | archived` → Eliminado**: Elimina únicamente la fila en `projects` tras confirmación del usuario en UI. Nunca modifica el sistema de archivos.

### Salud de la Carpeta (`FolderHealth`)
- Al iniciar la app o ejecutar `revalidate_projects`:
  - Si la carpeta sigue accesible: `folder_health = 'available'`, actualiza `canonical_path`, `folder_kind`, `git_branch`, `git_has_commits` y `last_verified_at`.
  - Si la carpeta desapareció: `folder_health = 'not_found'`, conserva el último `canonical_path` y `folder_kind` conocidos, y actualiza `last_verified_at`.
  - Si perdió permisos o fue reemplazada por un archivo: `folder_health = 'access_denied'`, conserva `canonical_path` y actualiza `last_verified_at`.
