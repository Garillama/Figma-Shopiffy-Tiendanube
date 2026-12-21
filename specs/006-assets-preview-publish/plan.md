# Implementation Plan: 006-assets-preview-publish

## Constitution Check
- **I. Section-First**: Versiones, assets y preview trabajan sobre el modelo de secciones/tokens. ✅
- **II. Modelo Común**: Assets y versiones sirven a Shopify y Tiendanube por igual. ✅
- **III. Local-First**: SQLite + archivos locales; ZIP local; sin red. ✅
- **IV. Tauri estricto**: Rust gestiona DB, archivos y ZIP; React tipado sin `any`. ✅
- **V. Seguridad**: Sin secretos, sin shell, escape HTML en preview. ✅
- **VI. Spec-Driven**: `spec.md`, `plan.md`, `tasks.md` y gates. ✅

## Technical Context
- Migración `003_create_theme_versions.sql` y `db/theme_versions_repo.rs`.
- Servicios: `theme_assets.rs`, `theme_versions.rs`, `theme_publish.rs`, `zip_writer.rs`, `theme_zip_export.rs`.
- Comandos en `commands/theme_tools.rs` y registro en `lib.rs`.
- Frontend: `types/theme-tools.ts`, `lib/theme-tools-ipc.ts`, integración en `EditorWorkspace.tsx`.
- Pruebas Rust (assets, versiones, publish, zip) y Vitest (versiones, publish, zip, preview en vivo).
