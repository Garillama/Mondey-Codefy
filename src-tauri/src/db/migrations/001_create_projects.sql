CREATE TABLE IF NOT EXISTS projects (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  description TEXT,
  color TEXT NOT NULL,
  status TEXT NOT NULL CHECK (status IN ('active', 'archived')),
  folder_path TEXT NOT NULL,
  canonical_path TEXT NOT NULL,
  folder_kind TEXT NOT NULL CHECK (folder_kind IN ('git_repo', 'standard_folder')),
  git_branch TEXT,
  git_has_commits INTEGER NOT NULL CHECK (git_has_commits IN (0, 1)),
  folder_health TEXT NOT NULL CHECK (folder_health IN ('available', 'not_found', 'access_denied')),
  last_verified_at TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_projects_active_canonical_path
  ON projects(canonical_path)
  WHERE status = 'active';

CREATE INDEX IF NOT EXISTS idx_projects_status_updated
  ON projects(status, updated_at DESC);
