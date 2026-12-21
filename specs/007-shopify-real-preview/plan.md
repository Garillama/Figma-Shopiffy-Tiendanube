# Implementation Plan: 007-shopify-real-preview

## Constitution Check
- **I. Section-First / Preview**: La vista real usa el storefront Liquid; la vista de modelo sigue disponible. ✅
- **II. Shopify Primero**: Integración aislada a Shopify CLI; no afecta Tiendanube. ✅
- **III. Local-First**: Settings en SQLite local; servidor local `127.0.0.1`; requiere red solo para Shopify CLI. ✅
- **IV. Tauri estricto**: Rust lanza/gestiona el proceso; React solo consume DTOs tipados. ✅
- **V. Seguridad**: Sin shell, args en array, sin exponer tokens; iframe con sandbox; logs temporales. ✅
- **VI. Spec-Driven**: spec/plan/tasks, pruebas y gates. ✅

## Technical Context
- Migración `004_create_preview_settings.sql` + `db/preview_repo.rs`.
- Servicio `services/shopify_preview.rs` con `PreviewManager` (proceso hijo, estado y log).
- Comandos `commands/shopify_preview.rs`; registro en `lib.rs` y `.manage(PreviewManager::default())`.
- Frontend: `types/shopify-preview.ts`, `lib/shopify-preview-ipc.ts`, pestañas y formulario en `EditorWorkspace.tsx`.
- Pruebas Rust y Vitest.
