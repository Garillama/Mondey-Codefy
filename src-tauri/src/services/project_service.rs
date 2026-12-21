use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::projects_repo::{self, ProjectDto};
use crate::db::AppDatabase;
use crate::error::AppError;
use crate::services::folder_inspector::{
    self, FolderHealth, FolderKind, ProjectStatus,
};

const DEFAULT_COLOR: &str = "#2563EB";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderInspectionDto {
    pub input_path: String,
    pub canonical_path: Option<String>,
    pub folder_kind: Option<FolderKind>,
    pub git_branch: Option<String>,
    pub git_has_commits: bool,
    pub folder_health: FolderHealth,
    pub conflicting_project_id: Option<String>,
    pub conflicting_project_name: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectInput {
    pub name: String,
    pub description: Option<String>,
    pub color: Option<String>,
    pub folder_path: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProjectInput {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub color: String,
    pub folder_path: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListProjectsFilter {
    pub status: Option<String>,
    pub query: Option<String>,
    pub revalidate: Option<bool>,
}

fn now_utc_iso() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

fn validate_name(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if len == 0 {
        return Err(AppError::validation(
            "El nombre del proyecto es obligatorio.",
        ));
    }
    if len > 100 {
        return Err(AppError::validation(
            "El nombre del proyecto no puede superar los 100 caracteres.",
        ));
    }
    Ok(trimmed.to_string())
}

fn validate_description(raw: Option<String>) -> Result<Option<String>, AppError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > 500 {
        return Err(AppError::validation(
            "La descripción no puede superar los 500 caracteres.",
        ));
    }
    Ok(Some(trimmed.to_string()))
}

fn validate_color(raw: Option<&str>) -> Result<String, AppError> {
    let candidate = raw.unwrap_or(DEFAULT_COLOR).trim();
    let bytes = candidate.as_bytes();
    if bytes.len() == 7
        && bytes[0] == b'#'
        && bytes[1..].iter().all(|b| b.is_ascii_hexdigit())
    {
        return Ok(candidate.to_uppercase());
    }
    Err(AppError::validation(
        "El color debe tener un formato hexadecimal válido (#RRGGBB).",
    ))
}

pub fn inspect_folder(
    db: &AppDatabase,
    path: &str,
    exclude_project_id: Option<&str>,
) -> Result<FolderInspectionDto, AppError> {
    let preview = folder_inspector::inspect_preview(path)?;
    let (conflicting_project_id, conflicting_project_name) =
        if let Some(canonical) = preview.canonical_path.as_deref() {
            db.with_conn(|conn| {
                projects_repo::find_active_conflict(conn, canonical, exclude_project_id)
            })?
            .map(|(id, name)| (Some(id), Some(name)))
            .unwrap_or((None, None))
        } else {
            (None, None)
        };

    Ok(FolderInspectionDto {
        input_path: preview.display_path,
        canonical_path: preview.canonical_path,
        folder_kind: preview.folder_kind,
        git_branch: preview.git_branch,
        git_has_commits: preview.git_has_commits,
        folder_health: preview.folder_health,
        conflicting_project_id,
        conflicting_project_name,
    })
}

pub fn create_project(
    db: &AppDatabase,
    input: CreateProjectInput,
) -> Result<ProjectDto, AppError> {
    let name = validate_name(&input.name)?;
    let description = validate_description(input.description)?;
    let color = validate_color(input.color.as_deref())?;
    let verified = folder_inspector::inspect_for_binding(&input.folder_path)?;

    let now = now_utc_iso();
    let project = ProjectDto {
        id: Uuid::new_v4().to_string(),
        name,
        description,
        color,
        status: ProjectStatus::Active,
        folder_path: verified.display_path,
        canonical_path: verified.canonical_path,
        folder_kind: verified.folder_kind,
        git_branch: verified.git_branch,
        git_has_commits: verified.git_has_commits,
        folder_health: FolderHealth::Available,
        last_verified_at: now.clone(),
        created_at: now.clone(),
        updated_at: now,
    };

    db.with_conn(|conn| {
        if let Some((_id, conflicting_project_name)) =
            projects_repo::find_active_conflict(conn, &project.canonical_path, None)?
        {
            return Err(AppError::DuplicateActiveFolder {
                conflicting_project_name,
            });
        }
        projects_repo::insert_project(conn, &project)?;
        Ok(project)
    })
}

pub fn list_projects(
    db: &AppDatabase,
    filter: Option<ListProjectsFilter>,
) -> Result<Vec<ProjectDto>, AppError> {
    let filter = filter.unwrap_or_default();
    if filter.revalidate == Some(true) {
        let _ = revalidate_projects(db, None)?;
    }

    let status_filter = filter.status.as_deref().unwrap_or("active");
    db.with_conn(|conn| {
        projects_repo::list_projects(conn, status_filter, filter.query.as_deref())
    })
}

pub fn update_project(
    db: &AppDatabase,
    input: UpdateProjectInput,
) -> Result<ProjectDto, AppError> {
    let name = validate_name(&input.name)?;
    let description = validate_description(input.description)?;
    let color = validate_color(Some(&input.color))?;
    let verified = folder_inspector::inspect_for_binding(&input.folder_path)?;
    let now = now_utc_iso();

    db.with_conn(|conn| {
        let existing = projects_repo::find_by_id(conn, &input.id)?
            .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto a editar."))?;

        if existing.status == ProjectStatus::Active {
            if let Some((_id, conflicting_project_name)) = projects_repo::find_active_conflict(
                conn,
                &verified.canonical_path,
                Some(&existing.id),
            )? {
                return Err(AppError::DuplicateActiveFolder {
                    conflicting_project_name,
                });
            }
        }

        let updated = ProjectDto {
            id: existing.id,
            name,
            description,
            color,
            status: existing.status,
            folder_path: verified.display_path,
            canonical_path: verified.canonical_path,
            folder_kind: verified.folder_kind,
            git_branch: verified.git_branch,
            git_has_commits: verified.git_has_commits,
            folder_health: FolderHealth::Available,
            last_verified_at: now.clone(),
            created_at: existing.created_at,
            updated_at: now,
        };

        projects_repo::update_project(conn, &updated)?;
        Ok(updated)
    })
}

pub fn relocate_project_folder(
    db: &AppDatabase,
    id: &str,
    new_path: &str,
) -> Result<ProjectDto, AppError> {
    let verified = folder_inspector::inspect_for_binding(new_path)?;
    let now = now_utc_iso();

    db.with_conn(|conn| {
        let existing = projects_repo::find_by_id(conn, id)?
            .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))?;

        if existing.status == ProjectStatus::Active {
            if let Some((_cid, conflicting_project_name)) = projects_repo::find_active_conflict(
                conn,
                &verified.canonical_path,
                Some(&existing.id),
            )? {
                return Err(AppError::DuplicateActiveFolder {
                    conflicting_project_name,
                });
            }
        }

        let updated = ProjectDto {
            id: existing.id,
            name: existing.name,
            description: existing.description,
            color: existing.color,
            status: existing.status,
            folder_path: verified.display_path,
            canonical_path: verified.canonical_path,
            folder_kind: verified.folder_kind,
            git_branch: verified.git_branch,
            git_has_commits: verified.git_has_commits,
            folder_health: FolderHealth::Available,
            last_verified_at: now.clone(),
            created_at: existing.created_at,
            updated_at: now,
        };

        projects_repo::update_project(conn, &updated)?;
        Ok(updated)
    })
}

pub fn set_project_status(
    db: &AppDatabase,
    id: &str,
    status: ProjectStatus,
) -> Result<ProjectDto, AppError> {
    let now = now_utc_iso();
    db.with_conn(|conn| {
        let existing = projects_repo::find_by_id(conn, id)?
            .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))?;

        if status == ProjectStatus::Active && existing.status != ProjectStatus::Active {
            if let Some((_cid, conflicting_project_name)) = projects_repo::find_active_conflict(
                conn,
                &existing.canonical_path,
                Some(&existing.id),
            )? {
                return Err(AppError::DuplicateActiveFolder {
                    conflicting_project_name,
                });
            }
        }

        projects_repo::update_status(conn, id, status, &now)?;
        projects_repo::find_by_id(conn, id)?
            .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))
    })
}

pub fn delete_project(db: &AppDatabase, id: &str) -> Result<(), AppError> {
    let deleted = db.with_conn(|conn| projects_repo::delete_project(conn, id))?;
    if !deleted {
        return Err(AppError::project_not_found("No se encontró el proyecto."));
    }
    Ok(())
}

pub fn revalidate_projects(
    db: &AppDatabase,
    id: Option<&str>,
) -> Result<Vec<ProjectDto>, AppError> {
    let now = now_utc_iso();
    db.with_conn(|conn| {
        let targets = match id {
            Some(project_id) => {
                let one = projects_repo::find_by_id(conn, project_id)?
                    .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))?;
                vec![one]
            }
            None => projects_repo::list_projects(conn, "all", None)?,
        };

        let mut updated_list = Vec::with_capacity(targets.len());
        for mut project in targets {
            let check = folder_inspector::check_existing_health(&project.folder_path);
            match check.folder_health {
                FolderHealth::Available => {
                    let canonical = check
                        .canonical_path
                        .unwrap_or_else(|| project.canonical_path.clone());
                    let kind = check.folder_kind.unwrap_or(project.folder_kind);
                    projects_repo::update_health_check(
                        conn,
                        &project.id,
                        &canonical,
                        kind,
                        check.git_branch.as_deref(),
                        check.git_has_commits,
                        FolderHealth::Available,
                        &now,
                    )?;
                    project.canonical_path = canonical;
                    project.folder_kind = kind;
                    project.git_branch = check.git_branch;
                    project.git_has_commits = check.git_has_commits;
                    project.folder_health = FolderHealth::Available;
                    project.last_verified_at = now.clone();
                }
                degraded => {
                    // Conserva el último canonical_path y folder_kind conocidos según data-model.md.
                    projects_repo::update_health_check(
                        conn,
                        &project.id,
                        &project.canonical_path,
                        project.folder_kind,
                        project.git_branch.as_deref(),
                        project.git_has_commits,
                        degraded,
                        &now,
                    )?;
                    project.folder_health = degraded;
                    project.last_verified_at = now.clone();
                }
            }
            updated_list.push(project);
        }

        Ok(updated_list)
    })
}

pub fn prepare_folder_to_open(db: &AppDatabase, id: &str) -> Result<String, AppError> {
    let revalidated = revalidate_projects(db, Some(id))?;
    let project = revalidated
        .into_iter()
        .next()
        .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))?;

    match project.folder_health {
        FolderHealth::Available => Ok(project.canonical_path),
        FolderHealth::NotFound => Err(AppError::folder_not_found(
            "La carpeta vinculada ya no existe en esa ubicación. Usa \"Relocalizar carpeta\".",
        )),
        FolderHealth::AccessDenied => Err(AppError::folder_access_denied(
            "No hay permisos de acceso a la carpeta vinculada.",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn creates_and_rejects_duplicate_active_folder() {
        let db = AppDatabase::open_in_memory().unwrap();
        let dir = tempdir().unwrap();

        let created = create_project(
            &db,
            CreateProjectInput {
                name: "Ah Kim Pech".to_string(),
                description: Some("Tienda Shopify".to_string()),
                color: None,
                folder_path: format!("{}/", dir.path().to_string_lossy()),
            },
        )
        .unwrap();

        assert_eq!(created.color, "#2563EB");
        assert_eq!(created.status, ProjectStatus::Active);

        let err = create_project(
            &db,
            CreateProjectInput {
                name: "Duplicado".to_string(),
                description: None,
                color: Some("#16a34a".to_string()),
                folder_path: dir.path().to_string_lossy().into_owned(),
            },
        )
        .unwrap_err();

        assert!(matches!(
            err,
            AppError::DuplicateActiveFolder {
                conflicting_project_name
            } if conflicting_project_name == "Ah Kim Pech"
        ));
    }

    #[test]
    fn archives_blocks_restore_conflict_and_deletes_without_touching_disk() {
        let db = AppDatabase::open_in_memory().unwrap();
        let dir = tempdir().unwrap();
        let marker = dir.path().join("README.md");
        fs::write(&marker, "# Intacto").unwrap();

        let first = create_project(
            &db,
            CreateProjectInput {
                name: "Proyecto A".to_string(),
                description: None,
                color: None,
                folder_path: dir.path().to_string_lossy().into_owned(),
            },
        )
        .unwrap();

        let archived = set_project_status(&db, &first.id, ProjectStatus::Archived).unwrap();
        assert_eq!(archived.status, ProjectStatus::Archived);

        let second = create_project(
            &db,
            CreateProjectInput {
                name: "Proyecto B".to_string(),
                description: None,
                color: None,
                folder_path: dir.path().to_string_lossy().into_owned(),
            },
        )
        .unwrap();

        let restore_err = set_project_status(&db, &first.id, ProjectStatus::Active).unwrap_err();
        assert!(matches!(
            restore_err,
            AppError::DuplicateActiveFolder {
                conflicting_project_name
            } if conflicting_project_name == "Proyecto B"
        ));

        delete_project(&db, &second.id).unwrap();
        assert!(marker.exists(), "delete_project must never touch disk files");

        let restored = set_project_status(&db, &first.id, ProjectStatus::Active).unwrap();
        assert_eq!(restored.status, ProjectStatus::Active);
    }

    #[test]
    fn detects_missing_folder_and_relocates() {
        let db = AppDatabase::open_in_memory().unwrap();
        let root = tempdir().unwrap();
        let folder_a = root.path().join("carpeta-a");
        let folder_b = root.path().join("carpeta-b");
        fs::create_dir_all(&folder_a).unwrap();

        let created = create_project(
            &db,
            CreateProjectInput {
                name: "Mondey".to_string(),
                description: None,
                color: None,
                folder_path: folder_a.to_string_lossy().into_owned(),
            },
        )
        .unwrap();

        fs::rename(&folder_a, &folder_b).unwrap();

        let checked = revalidate_projects(&db, Some(&created.id)).unwrap();
        assert_eq!(checked[0].folder_health, FolderHealth::NotFound);

        let relocated =
            relocate_project_folder(&db, &created.id, folder_b.to_str().unwrap()).unwrap();
        assert_eq!(relocated.folder_health, FolderHealth::Available);
        assert_eq!(relocated.folder_path, folder_b.to_string_lossy());
    }
}
