CREATE TABLE IF NOT EXISTS task_orca_links (
  id TEXT PRIMARY KEY,
  task_id TEXT NOT NULL UNIQUE REFERENCES tasks(id) ON DELETE CASCADE,
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  worktree_id TEXT,
  worktree_path TEXT,
  branch TEXT,
  agent_name TEXT,
  agent_status TEXT NOT NULL DEFAULT 'idle' CHECK (
    agent_status IN ('idle', 'running', 'waiting', 'done', 'failed', 'unknown')
  ),
  terminal_handle TEXT,
  last_activity_at TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_task_orca_links_project_id
  ON task_orca_links(project_id);
