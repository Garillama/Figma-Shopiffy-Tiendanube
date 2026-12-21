# Tasks: 004-shopify-export

- [X] T001 (Claude) Implement `export_shopify_theme` service: validate project/destination, copy theme excluding ignored dirs, update section schema names, generate tokens CSS and manifest, re-inspect output; Rust tests.
- [X] T002 (Claude) Expose Tauri command `export_shopify_theme` and register in `lib.rs`.
- [X] T003 (Codex) Add `ShopifyThemeExportDto`, `exportShopifyTheme` IPC wrapper and `pickExportDirectory`.
- [X] T004 (Codex) Add **Exportar tema** button, result panel and error handling in `EditorWorkspace`.
- [X] T005 (Codex) Add frontend test for export flow with mocked dialogs/IPC.
- [X] T006 (Planner) Run full gates, mark tasks, update roadmap constitution, commit and push.
