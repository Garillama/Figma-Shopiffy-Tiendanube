# Implementation Plan: 004-shopify-export

## Constitution Check
- **I. Section-First**: La exportación respeta secciones/tokens del modelo. ✅
- **II. Shopify Primero**: Fase dedicada a cerrar el flujo Shopify antes de Tiendanube. ✅
- **III. Local-First**: Exportación local a carpeta; sin red ni secretos. ✅
- **IV. Tauri estricto**: Rust copia/escribe/valida; React solo invoca comandos tipados. ✅
- **V. Seguridad**: No se toca la fuente, se excluyen carpetas pesadas/sensibles y no hay shell. ✅
- **VI. Spec-Driven**: `spec.md`, `plan.md`, `tasks.md`, pruebas y gates. ✅

## Technical Context
- Servicio Rust `src-tauri/src/services/shopify_export.rs`.
- Comando `export_shopify_theme` en `commands/shopify.rs` y registro en `lib.rs`.
- Tipos TS `ShopifyThemeExportDto`, wrapper `exportShopifyTheme`, picker `pickExportDirectory`.
- Botón **Exportar tema** y panel de resultado en `EditorWorkspace.tsx`.
- Pruebas Rust con fixture temporal + Vitest mockeando IPC.
