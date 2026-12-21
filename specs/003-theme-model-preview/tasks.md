# Tasks: 003-theme-model-preview

- [X] T001 (Claude) Create migration v2 (`theme_pages`, `theme_sections`, `design_tokens`) and repo DTO/CRUD in `db/theme_model_repo.rs`; update DB tests.
- [X] T002 (Claude) Implement `theme_model` service: load/seed from Shopify inspection, update section, update token, validations and Rust tests.
- [X] T003 (Claude) Expose Tauri commands `load_theme_model`, `update_theme_section`, `update_design_token` and register them.
- [X] T004 (Codex) Add TS types and IPC wrapper for theme model.
- [X] T005 (Codex) Integrate model into `EditorWorkspace`: persist sections/tokens forms, preview from model, notices and error states.
- [X] T006 (Codex) Add frontend tests for model loading and saving section/token edits.
- [X] T007 (Planner) Run full gates, mark tasks, commit and push.
