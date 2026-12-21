CREATE TABLE IF NOT EXISTS project_preview_settings (
  project_id TEXT PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
  shopify_store TEXT NOT NULL,
  shopify_theme_id TEXT,
  port INTEGER NOT NULL DEFAULT 9292,
  updated_at TEXT NOT NULL
);
