CREATE TABLE IF NOT EXISTS project_design_context (
  project_id TEXT PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
  context_json TEXT NOT NULL,
  notes TEXT,
  updated_at TEXT NOT NULL
);
