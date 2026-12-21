CREATE TABLE IF NOT EXISTS projects (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  description TEXT,
  platform TEXT NOT NULL CHECK (platform IN ('shopify', 'tiendanube')),
  theme_path TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_projects_theme_path
  ON projects(theme_path);

CREATE INDEX IF NOT EXISTS idx_projects_platform
  ON projects(platform);
