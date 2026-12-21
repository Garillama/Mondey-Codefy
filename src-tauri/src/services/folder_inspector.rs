use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatus {
    Active,
    Archived,
}

impl ProjectStatus {
    pub fn as_db(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Archived => "archived",
        }
    }

    pub fn from_db(value: &str) -> Option<Self> {
        match value {
            "active" => Some(Self::Active),
            "archived" => Some(Self::Archived),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FolderKind {
    GitRepo,
    StandardFolder,
}

impl FolderKind {
    pub fn as_db(self) -> &'static str {
        match self {
            Self::GitRepo => "git_repo",
            Self::StandardFolder => "standard_folder",
        }
    }

    pub fn from_db(value: &str) -> Option<Self> {
        match value {
            "git_repo" => Some(Self::GitRepo),
            "standard_folder" => Some(Self::StandardFolder),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FolderHealth {
    Available,
    NotFound,
    AccessDenied,
}

impl FolderHealth {
    pub fn as_db(self) -> &'static str {
        match self {
            Self::Available => "available",
            Self::NotFound => "not_found",
            Self::AccessDenied => "access_denied",
        }
    }

    pub fn from_db(value: &str) -> Option<Self> {
        match value {
            "available" => Some(Self::Available),
            "not_found" => Some(Self::NotFound),
            "access_denied" => Some(Self::AccessDenied),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct VerifiedFolder {
    pub display_path: String,
    pub canonical_path: String,
    pub folder_kind: FolderKind,
    pub git_branch: Option<String>,
    pub git_has_commits: bool,
}

#[derive(Debug, Clone)]
pub struct RawFolderPreview {
    pub display_path: String,
    pub canonical_path: Option<String>,
    pub folder_kind: Option<FolderKind>,
    pub git_branch: Option<String>,
    pub git_has_commits: bool,
    pub folder_health: FolderHealth,
}

#[derive(Debug, Clone)]
pub struct ExistingFolderCheck {
    pub folder_health: FolderHealth,
    pub canonical_path: Option<String>,
    pub folder_kind: Option<FolderKind>,
    pub git_branch: Option<String>,
    pub git_has_commits: bool,
}

/// Normaliza la ruta legible preservando raíz `/` o letras de unidad.
pub fn clean_display_path(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed == "/" {
        return "/".to_string();
    }
    let without_trailing = trimmed.trim_end_matches(['/', '\\']);
    if without_trailing.is_empty() {
        "/".to_string()
    } else {
        without_trailing.to_string()
    }
}

pub fn inspect_for_binding(raw_path: &str) -> Result<VerifiedFolder, AppError> {
    let display_path = clean_display_path(raw_path);
    if display_path.is_empty() {
        return Err(AppError::validation(
            "La ruta de la carpeta del proyecto es obligatoria.",
        ));
    }

    let path = Path::new(&display_path);
    let meta = match fs::metadata(path) {
        Ok(m) => m,
        Err(err) => {
            return Err(match err.kind() {
                ErrorKind::NotFound => {
                    AppError::folder_not_found("La carpeta seleccionada no existe en el equipo.")
                }
                ErrorKind::PermissionDenied => AppError::folder_access_denied(
                    "No hay permisos de lectura para la carpeta seleccionada.",
                ),
                _ => {
                    AppError::folder_access_denied("No se pudo acceder a la carpeta seleccionada.")
                }
            });
        }
    };

    if !meta.is_dir() {
        return Err(AppError::not_a_directory(
            "La ruta seleccionada apunta a un archivo, no a una carpeta.",
        ));
    }

    if let Err(err) = fs::read_dir(path) {
        return Err(match err.kind() {
            ErrorKind::PermissionDenied => AppError::folder_access_denied(
                "No hay permisos de lectura sobre el contenido de la carpeta.",
            ),
            _ => AppError::folder_access_denied(
                "No se pudo leer el contenido de la carpeta seleccionada.",
            ),
        });
    }

    let canonical = fs::canonicalize(path).map_err(|err| match err.kind() {
        ErrorKind::NotFound => AppError::folder_not_found("La carpeta seleccionada no existe."),
        ErrorKind::PermissionDenied => {
            AppError::folder_access_denied("No hay permisos para resolver la carpeta.")
        }
        _ => AppError::folder_access_denied("No se pudo normalizar la ruta de la carpeta."),
    })?;

    let (folder_kind, git_branch, git_has_commits) = classify_git(&canonical);

    Ok(VerifiedFolder {
        display_path,
        canonical_path: canonical.to_string_lossy().into_owned(),
        folder_kind,
        git_branch,
        git_has_commits,
    })
}

pub fn inspect_preview(raw_path: &str) -> Result<RawFolderPreview, AppError> {
    let display_path = clean_display_path(raw_path);
    if display_path.is_empty() {
        return Err(AppError::validation(
            "La ruta de la carpeta del proyecto es obligatoria.",
        ));
    }

    let path = Path::new(&display_path);
    let meta = match fs::metadata(path) {
        Ok(m) => m,
        Err(err) => {
            let folder_health = match err.kind() {
                ErrorKind::NotFound => FolderHealth::NotFound,
                _ => FolderHealth::AccessDenied,
            };
            return Ok(RawFolderPreview {
                display_path,
                canonical_path: None,
                folder_kind: None,
                git_branch: None,
                git_has_commits: false,
                folder_health,
            });
        }
    };

    if !meta.is_dir() {
        return Err(AppError::not_a_directory(
            "La ruta seleccionada apunta a un archivo, no a una carpeta.",
        ));
    }

    if fs::read_dir(path).is_err() {
        return Ok(RawFolderPreview {
            display_path,
            canonical_path: None,
            folder_kind: None,
            git_branch: None,
            git_has_commits: false,
            folder_health: FolderHealth::AccessDenied,
        });
    }

    let Ok(canonical) = fs::canonicalize(path) else {
        return Ok(RawFolderPreview {
            display_path,
            canonical_path: None,
            folder_kind: None,
            git_branch: None,
            git_has_commits: false,
            folder_health: FolderHealth::AccessDenied,
        });
    };

    let (folder_kind, git_branch, git_has_commits) = classify_git(&canonical);
    Ok(RawFolderPreview {
        display_path,
        canonical_path: Some(canonical.to_string_lossy().into_owned()),
        folder_kind: Some(folder_kind),
        git_branch,
        git_has_commits,
        folder_health: FolderHealth::Available,
    })
}

pub fn check_existing_health(folder_path: &str) -> ExistingFolderCheck {
    let path = Path::new(folder_path);
    let meta = match fs::metadata(path) {
        Ok(m) => m,
        Err(err) => {
            let folder_health = match err.kind() {
                ErrorKind::NotFound => FolderHealth::NotFound,
                _ => FolderHealth::AccessDenied,
            };
            return ExistingFolderCheck {
                folder_health,
                canonical_path: None,
                folder_kind: None,
                git_branch: None,
                git_has_commits: false,
            };
        }
    };

    if !meta.is_dir() || fs::read_dir(path).is_err() {
        return ExistingFolderCheck {
            folder_health: FolderHealth::AccessDenied,
            canonical_path: None,
            folder_kind: None,
            git_branch: None,
            git_has_commits: false,
        };
    }

    let Ok(canonical) = fs::canonicalize(path) else {
        return ExistingFolderCheck {
            folder_health: FolderHealth::AccessDenied,
            canonical_path: None,
            folder_kind: None,
            git_branch: None,
            git_has_commits: false,
        };
    };

    let (folder_kind, git_branch, git_has_commits) = classify_git(&canonical);
    ExistingFolderCheck {
        folder_health: FolderHealth::Available,
        canonical_path: Some(canonical.to_string_lossy().into_owned()),
        folder_kind: Some(folder_kind),
        git_branch,
        git_has_commits,
    }
}

/// Detecta si `dir` es un repositorio Git estándar o un worktree (`gitdir:`) sin lanzar subprocesos.
pub fn classify_git(dir: &Path) -> (FolderKind, Option<String>, bool) {
    let dot_git = dir.join(".git");
    let git_dir = if dot_git.is_dir() {
        dot_git
    } else if dot_git.is_file() {
        match resolve_gitdir_file(&dot_git, dir) {
            Some(resolved) if resolved.is_dir() => resolved,
            _ => return (FolderKind::StandardFolder, None, false),
        }
    } else {
        return (FolderKind::StandardFolder, None, false);
    };

    let head_path = git_dir.join("HEAD");
    let Ok(head_raw) = fs::read_to_string(&head_path) else {
        return (FolderKind::GitRepo, None, false);
    };

    let head = head_raw.trim();
    if let Some(ref_path) = head.strip_prefix("ref:") {
        let ref_rel = ref_path.trim();
        let branch = ref_rel
            .strip_prefix("refs/heads/")
            .unwrap_or(ref_rel)
            .to_string();
        let common_dir = resolve_common_dir(&git_dir);
        let has_commits = ref_exists(&git_dir, &common_dir, ref_rel);
        return (FolderKind::GitRepo, Some(branch), has_commits);
    }

    if head.len() >= 7 && head.chars().all(|c| c.is_ascii_hexdigit()) {
        let short_sha = &head[..7];
        return (FolderKind::GitRepo, Some(format!("HEAD@{short_sha}")), true);
    }

    (FolderKind::GitRepo, None, false)
}

fn resolve_gitdir_file(dot_git_file: &Path, worktree_dir: &Path) -> Option<PathBuf> {
    let content = fs::read_to_string(dot_git_file).ok()?;
    let target = content.trim().strip_prefix("gitdir:")?.trim();
    if target.is_empty() {
        return None;
    }
    let path = Path::new(target);
    if path.is_absolute() {
        Some(path.to_path_buf())
    } else {
        Some(worktree_dir.join(path))
    }
}

fn resolve_common_dir(git_dir: &Path) -> PathBuf {
    let commondir_file = git_dir.join("commondir");
    if let Ok(raw) = fs::read_to_string(commondir_file) {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            let candidate = Path::new(trimmed);
            if candidate.is_absolute() {
                return candidate.to_path_buf();
            }
            return git_dir.join(candidate);
        }
    }
    git_dir.to_path_buf()
}

fn ref_exists(git_dir: &Path, common_dir: &Path, ref_rel: &str) -> bool {
    if git_dir.join(ref_rel).is_file() || common_dir.join(ref_rel).is_file() {
        return true;
    }

    for base in [git_dir, common_dir] {
        let packed = base.join("packed-refs");
        if let Ok(contents) = fs::read_to_string(packed) {
            for line in contents.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') || line.starts_with('^') {
                    continue;
                }
                if let Some((_sha, name)) = line.split_once(' ') {
                    if name.trim() == ref_rel {
                        return true;
                    }
                }
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::Write;
    use tempfile::tempdir;

    #[test]
    fn detects_standard_folder() {
        let dir = tempdir().unwrap();
        let verified = inspect_for_binding(dir.path().to_str().unwrap()).unwrap();
        assert_eq!(verified.folder_kind, FolderKind::StandardFolder);
        assert_eq!(verified.git_branch, None);
        assert!(!verified.git_has_commits);
    }

    #[test]
    fn detects_git_repo_without_commits() {
        let dir = tempdir().unwrap();
        let git_dir = dir.path().join(".git");
        fs::create_dir_all(git_dir.join("refs/heads")).unwrap();
        fs::write(git_dir.join("HEAD"), "ref: refs/heads/main\n").unwrap();

        let verified = inspect_for_binding(dir.path().to_str().unwrap()).unwrap();
        assert_eq!(verified.folder_kind, FolderKind::GitRepo);
        assert_eq!(verified.git_branch.as_deref(), Some("main"));
        assert!(!verified.git_has_commits);
    }

    #[test]
    fn detects_git_repo_with_commits() {
        let dir = tempdir().unwrap();
        let git_dir = dir.path().join(".git");
        fs::create_dir_all(git_dir.join("refs/heads")).unwrap();
        fs::write(git_dir.join("HEAD"), "ref: refs/heads/main\n").unwrap();
        fs::write(
            git_dir.join("refs/heads/main"),
            "0123456789abcdef0123456789abcdef01234567\n",
        )
        .unwrap();

        let verified = inspect_for_binding(dir.path().to_str().unwrap()).unwrap();
        assert_eq!(verified.folder_kind, FolderKind::GitRepo);
        assert_eq!(verified.git_branch.as_deref(), Some("main"));
        assert!(verified.git_has_commits);
    }

    #[test]
    fn detects_worktree_gitdir_file() {
        let root = tempdir().unwrap();
        let main_git = root.path().join("repo/.git");
        let wt_git = main_git.join("worktrees/feat-cal");
        let wt_dir = root.path().join("wt-feat-cal");

        fs::create_dir_all(main_git.join("refs/heads/feat")).unwrap();
        fs::create_dir_all(&wt_git).unwrap();
        fs::create_dir_all(&wt_dir).unwrap();

        fs::write(wt_git.join("HEAD"), "ref: refs/heads/feat/calendario\n").unwrap();
        fs::write(wt_git.join("commondir"), "../..\n").unwrap();
        fs::write(
            main_git.join("refs/heads/feat/calendario"),
            "abcdef0123456789abcdef0123456789abcdef01\n",
        )
        .unwrap();
        fs::write(
            wt_dir.join(".git"),
            format!("gitdir: {}\n", wt_git.to_string_lossy()),
        )
        .unwrap();

        let verified = inspect_for_binding(wt_dir.to_str().unwrap()).unwrap();
        assert_eq!(verified.folder_kind, FolderKind::GitRepo);
        assert_eq!(verified.git_branch.as_deref(), Some("feat/calendario"));
        assert!(verified.git_has_commits);
    }

    #[test]
    fn detects_detached_head() {
        let dir = tempdir().unwrap();
        let git_dir = dir.path().join(".git");
        fs::create_dir_all(&git_dir).unwrap();
        fs::write(
            git_dir.join("HEAD"),
            "89abcdef0123456789abcdef0123456789abcdef\n",
        )
        .unwrap();

        let verified = inspect_for_binding(dir.path().to_str().unwrap()).unwrap();
        assert_eq!(verified.folder_kind, FolderKind::GitRepo);
        assert_eq!(verified.git_branch.as_deref(), Some("HEAD@89abcde"));
        assert!(verified.git_has_commits);
    }

    #[test]
    fn rejects_file_and_missing_path() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("archivo.txt");
        let mut f = File::create(&file_path).unwrap();
        writeln!(f, "hola").unwrap();

        let err_file = inspect_for_binding(file_path.to_str().unwrap()).unwrap_err();
        assert!(matches!(err_file, AppError::NotADirectory(_)));

        let missing = dir.path().join("no-existe");
        let err_missing = inspect_for_binding(missing.to_str().unwrap()).unwrap_err();
        assert!(matches!(err_missing, AppError::FolderNotFound(_)));
    }
}
