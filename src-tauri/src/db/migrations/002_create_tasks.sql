CREATE TABLE IF NOT EXISTS tasks (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  title TEXT NOT NULL,
  ticket TEXT,
  notes TEXT,
  status TEXT NOT NULL CHECK (
    status IN ('todo', 'in_progress', 'in_review', 'done', 'blocked', 'missing_material', 'cancelled')
  ),
  priority TEXT NOT NULL CHECK (
    priority IN ('critical', 'high', 'medium', 'low')
  ),
  scheduled_date TEXT,
  start_time TEXT,
  end_time TEXT,
  external_source TEXT,
  external_id TEXT,
  completed_at TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  CHECK (
    (start_time IS NULL AND end_time IS NULL)
    OR (scheduled_date IS NOT NULL AND start_time IS NOT NULL AND end_time IS NOT NULL AND end_time > start_time)
  )
);

CREATE INDEX IF NOT EXISTS idx_tasks_scheduled_date
  ON tasks(scheduled_date, start_time);

CREATE INDEX IF NOT EXISTS idx_tasks_project_id
  ON tasks(project_id);

CREATE INDEX IF NOT EXISTS idx_tasks_status_priority
  ON tasks(status, priority);

CREATE UNIQUE INDEX IF NOT EXISTS idx_tasks_external_ref
  ON tasks(external_source, external_id)
  WHERE external_source IS NOT NULL AND external_id IS NOT NULL;
