# Implementation Plan: 008-theme-writeback-live-edit

## Constitution Check
- **I. Section-First**: El writeback mapea secciones/settings reales del tema. ✅
- **II. Modelo Común**: Implementación sirve Shopify y Tiendanube con rutas/extensiones propias. ✅
- **III. Local-First**: Escribe archivos locales del tema; sin red ni secretos. ✅
- **IV. Tauri estricto**: Rust hace todo el filesystem/JSON; React solo invoca comandos tipados. ✅
- **V. Seguridad**: Sin shell; se preservan claves de traducción; campos vacíos no sobrescriben. ✅
- **VI. Spec-Driven**: spec/plan/tasks, pruebas y gates. ✅

## Technical Context
- `services/theme_writeback.rs` + `commands/theme_writeback.rs`.
- Tipos TS `theme-writeback.ts` y wrapper IPC.
- Integración en `EditorWorkspace`: botón **Aplicar al tema**, writeback tras guardar, recarga del iframe real y resumen de cambios.
- Ajuste en `theme_model` (seeds/reparación de settings vacíos).
