# Tasks: 001-foundation-editor

## Phase 1: Backend Rust y SQLite

- [X] T001 (Claude) Create SQLite migration v1 `projects` in `src-tauri/src/db/migrations/001_create_projects.sql` and wire `AppDatabase` version 1.
- [X] T002 (Claude) Implement `ProjectDto`, repo CRUD and validation in `src-tauri/src/db/projects_repo.rs` and `src-tauri/src/services/project_service.rs` with Rust tests.
- [X] T003 (Claude) Expose Tauri commands `list_projects`, `create_project`, `update_project`, `delete_project`, `open_project_folder` in `commands/projects.rs`, `commands/mod.rs`, `lib.rs` and typed errors in `error.rs`.

## Phase 2: Frontend Foundation

- [X] T004 (Codex) Create TS types and IPC wrappers in `src/types/project.ts` and `src/lib/tauri.ts`.
- [X] T005 (Codex) Build `AppShell`, project list/cards/form/delete dialog in `src/components/layout` and `src/components/projects`.
- [X] T006 (Codex) Build `EditorWorkspace` shell with section layers, sandboxed storefront preview iframe and properties panel in `src/components/editor`.
- [X] T007 (Codex) Wire `src/App.tsx` for project CRUD and navigation to editor; add Vitest integration tests.
- [X] T008 (Planner) Run full gates (`cargo check`, `cargo test`, `pnpm typecheck`, `pnpm test --run`, `pnpm build`), mark tasks, commit and push.
