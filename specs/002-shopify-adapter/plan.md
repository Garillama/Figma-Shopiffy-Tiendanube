# Implementation Plan: 002-shopify-adapter

## Constitution Check
- **I. Section-First**: Las secciones reales extraídas alimentan el panel de estructura del editor. ✅
- **II. Shopify Primero**: Adaptador aislado en `services/shopify_theme.rs`. ✅
- **III. Local-First**: Lectura directa de carpeta local; sin red. ✅
- **IV. Tauri estricto**: Rust lee archivos; React solo renderiza DTOs tipados. ✅
- **V. Seguridad**: Solo lectura; sin shell ni secretos. ✅
- **VI. Spec-Driven**: Este plan y `tasks.md` derivan de `spec.md`. ✅

## Technical Context
- `src-tauri/src/services/shopify_theme.rs` con parser de schema (`{% schema %} ... {% endschema %}`) y recorrido de directorios con `std::fs`.
- Comando `inspect_shopify_theme` en `commands/shopify.rs` y registro en `lib.rs`.
- Tipos TS `ShopifyThemeInspectionDto` en `src/types/shopify.ts`, wrapper en `src/lib/shopify-ipc.ts`.
- `EditorWorkspace` carga la inspección al abrir un proyecto Shopify y muestra secciones/templates reales; conserva mock si falla.
- Tests Rust con fixture temporal; tests frontend con IPC mockeado.
