# Implementation Plan: 001-foundation-editor

**Spec**: `specs/001-foundation-editor/spec.md`

## Constitution Check

- **I. Section-First Editor**: El editor muestra secciones de ejemplo y paneles de propiedades; no hay canvas libre. ✅
- **II. Modelo Común / Shopify First**: El modelo de proyecto soporta plataformas y Shopify es la opción por defecto; el shell está preparado para adaptar. ✅
- **III. Local-First**: SQLite local en `app_data_dir/theme_studio.db`; preview en iframe aislado. ✅
- **IV. Tauri v2 estricto**: Rust gestiona DB/archivos; React tipado sin `any`. ✅
- **V. Seguridad**: Sin credenciales ni shell expuesto; capabilities mínimas. ✅
- **VI. Spec-Driven**: Este plan deriva de `spec.md` y se ejecuta por `tasks.md`. ✅

## Technical Context

- Tauri v2 + Rust (`rusqlite`, `serde`, `uuid`, `chrono`, `thiserror`).
- React 19 + TypeScript strict + Vite + Tailwind v4 + lucide-react.
- Pruebas: `cargo test`, Vitest + Testing Library.
- DB: migración `001_create_projects.sql`.

## Estructura

- `src-tauri/src/db/mod.rs`, `db/projects_repo.rs`, `db/migrations/001_create_projects.sql`
- `src-tauri/src/services/project_service.rs`, `services/mod.rs`
- `src-tauri/src/commands/projects.rs`, `commands/mod.rs`, `error.rs`, `lib.rs`
- `src/types/project.ts`, `src/lib/tauri.ts`
- `src/components/layout/AppShell.tsx`, `src/components/projects/*`, `src/components/editor/*`
- `src/App.tsx`, `src/__tests__/foundation.test.tsx`

## Comandos de verificación

```bash
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
pnpm typecheck
pnpm test --run
pnpm build
```
