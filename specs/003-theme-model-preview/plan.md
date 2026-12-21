# Implementation Plan: 003-theme-model-preview

## Constitution Check
- **I. Section-First**: El editor trabaja sobre secciones y tokens persistidos; preview refleja el modelo. ✅
- **II. Modelo Común / Shopify Primero**: Modelo común de tema + siembra desde el adaptador Shopify. ✅
- **III. Local-First**: SQLite local; vista previa en iframe sandbox; sin red. ✅
- **IV. Tauri estricto**: Rust persiste; React tipado sin `any`. ✅
- **V. Seguridad**: Sin secretos, sin shell, escape de HTML en el preview. ✅
- **VI. Spec-Driven**: `spec.md`, `plan.md` y `tasks.md` para la fase. ✅

## Technical Context
- Migración `002_create_theme_model.sql` y repositorio `src-tauri/src/db/theme_model_repo.rs`.
- Servicio `src-tauri/src/services/theme_model.rs` con siembra desde `shopify_theme` y validaciones.
- Comandos en `commands/theme_model.rs`; registro en `lib.rs`.
- Frontend: `src/types/theme-model.ts`, `src/lib/theme-model-ipc.ts`, integración en `EditorWorkspace.tsx`.
- Tests Rust (migración, siembra, updates, validaciones) y Vitest (edición/guardado de sección y tokens).
