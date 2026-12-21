CREATE TABLE IF NOT EXISTS project_sync_bindings (
  project_id TEXT PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
  provider TEXT NOT NULL CHECK (provider IN ('teable')),
  server_name TEXT NOT NULL,
  remote_base_id TEXT,
  remote_table_id TEXT,
  remote_view_id TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_project_sync_bindings_server
  ON project_sync_bindings(server_name);

CREATE TABLE IF NOT EXISTS sync_runs (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  provider TEXT NOT NULL,
  direction TEXT NOT NULL CHECK (direction IN ('pull', 'push', 'both')),
  status TEXT NOT NULL CHECK (status IN ('success', 'partial', 'error')),
  pulled INTEGER NOT NULL DEFAULT 0,
  pushed INTEGER NOT NULL DEFAULT 0,
  created_remote INTEGER NOT NULL DEFAULT 0,
  updated_remote INTEGER NOT NULL DEFAULT 0,
  created_local INTEGER NOT NULL DEFAULT 0,
  updated_local INTEGER NOT NULL DEFAULT 0,
  skipped INTEGER NOT NULL DEFAULT 0,
  error_count INTEGER NOT NULL DEFAULT 0,
  error_summary TEXT,
  started_at TEXT NOT NULL,
  finished_at TEXT
);

CREATE INDEX IF NOT EXISTS idx_sync_runs_project_started
  ON sync_runs(project_id, started_at DESC);
