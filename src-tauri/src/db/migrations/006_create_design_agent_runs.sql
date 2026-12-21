CREATE TABLE IF NOT EXISTS design_agent_runs (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  brief TEXT NOT NULL,
  coordinator TEXT NOT NULL,
  specialists_json TEXT NOT NULL,
  status TEXT NOT NULL,
  result_markdown TEXT,
  document_json TEXT,
  stages_json TEXT NOT NULL,
  error TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_design_agent_runs_project
  ON design_agent_runs(project_id, created_at DESC);
