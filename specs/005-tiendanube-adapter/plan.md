# Implementation Plan: 005-tiendanube-adapter

## Constitution Check
- **I. Section-First**: Secciones y schema del tema Tiendanube alimentan el panel de estructura y el modelo. ✅
- **II. Modelo Común**: Usa las mismas tablas/editor que Shopify con adaptador aislado. ✅
- **III. Local-First**: Inspección/exportación local; sin red ni credenciales. ✅
- **IV. Tauri estricto**: Rust lee/escribe; React tipado sin `any`. ✅
- **V. Seguridad**: Solo lectura de la fuente; exportación a copia; sin shell. ✅
- **VI. Spec-Driven**: `spec.md`, `plan.md`, `tasks.md`, fixtures y gates. ✅

## Technical Context
- `src-tauri/src/services/tiendanube_theme.rs` y `tiendanube_export.rs`.
- Comandos `inspect_tiendanube_theme` y `export_tiendanube_theme` en `commands/tiendanube.rs`.
- Siembra en `theme_model.rs` para proyectos Tiendanube.
- Frontend: `types/tiendanube.ts`, `lib/tiendanube-ipc.ts`, adaptación de `EditorWorkspace`.
- Pruebas: fixtures seccionable/clásico, exportación y Vitest de flujo Tiendanube.
