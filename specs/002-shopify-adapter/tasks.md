# Tasks: 002-shopify-adapter

- [ ] T001 (Claude) Implement `inspect_shopify_theme(path)` service in `src-tauri/src/services/shopify_theme.rs`: detect theme root, sections with schema name, templates, snippets/assets counts and settings schema presence; unit tests with temp Shopify fixture.
- [ ] T002 (Claude) Expose Tauri command `inspect_shopify_theme(projectId)` in `commands/shopify.rs`, register in `lib.rs`, validate project/platform/folder and map errors.
- [ ] T003 (Codex) Add TS types and IPC wrapper in `src/types/shopify.ts` and `src/lib/shopify-ipc.ts`.
- [ ] T004 (Codex) Integrate inspection into `EditorWorkspace`: real section list, template list/count and theme summary; loading/error states; preserve mock preview and existing layout.
- [ ] T005 (Codex) Add frontend tests for valid Shopify inspection rendering and invalid-theme fallback.
- [ ] T006 (Planner) Run full gates, mark tasks, commit and push.
