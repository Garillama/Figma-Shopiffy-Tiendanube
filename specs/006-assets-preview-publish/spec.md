# Feature Specification: Assets, Versiones, Preview en Vivo y Publicación Controlada

**Feature Branch**: `006-assets-preview-publish`
**Status**: Implemented
**Input**: Cerrar el roadmap con gestión de assets, historial de versiones, preview en vivo y validación previa a publicación + exportación ZIP.

## User Scenarios & Testing
### User Story 1 - Ver assets locales del tema (P1)
Como usuario, quiero ver los assets locales del proyecto (Shopify `assets/`, Tiendanube `static/`) con su tipo y tamaño para conocer qué recursos acompañan al tema.

### User Story 2 - Guardar y restaurar versiones del modelo (P1)
Como usuario, quiero guardar una versión con etiqueta del estado actual del modelo (páginas, secciones, tokens) y restaurarla después para deshacer cambios de edición.

### User Story 3 - Preview en vivo del borrador (P1)
Como usuario, quiero que la vista previa refleje en tiempo real los cambios de sección y tokens mientras los edito, antes de guardarlos.

### User Story 4 - Validación de publicación y exportación ZIP (P2)
Como usuario, quiero ejecutar una validación previa a publicación con checks claros y exportar el tema como archivo `.zip` listo para compartir/subir.

## Functional Requirements
- **FR-001**: Migración SQLite v3 con `theme_versions` (id, project_id FK cascade, label, snapshot_json, created_at) e índice por proyecto/fecha.
- **FR-002**: Comandos Tauri `list_theme_assets`, `create_theme_version`, `list_theme_versions`, `restore_theme_version`, `validate_theme_for_publish`, `export_theme_zip`.
- **FR-003**: Assets: listar recursivamente con `path`, `name`, `kind` (`css|js|image|font|other`) y `sizeBytes`; Shopify usa `assets/`, Tiendanube `static/`.
- **FR-004**: Versiones: guardar snapshot `ThemeModelDto`, listar resúmenes con conteos, restaurar transaccionalmente reemplazando páginas/secciones/tokens del proyecto.
- **FR-005**: Preview en vivo: usar `sectionDraft` y `tokenDrafts` sin guardar para renderizar el iframe; escape de HTML.
- **FR-006**: Publicación controlada: checklist de estructura, modelo, schemas y tokens; devolver `ready` y checks.
- **FR-007**: Exportación ZIP: generar `<slug>-export.zip` a partir de la exportación adaptada del proyecto (Shopify o Tiendanube) con escritor ZIP propio sin dependencias externas, validar y limpiar temporales.
- **FR-008**: UI en editor: botón Exportar ZIP, panel de Publicación, panel de Versiones con guardar/restaurar y lista de Assets.

## Success Criteria
- Guardar una versión, cambiar el modelo, restaurar y recuperar el estado original.
- Exportar ZIP crea un archivo con firmas ZIP válidas, entradas y CRC correctos para los archivos del tema.
- La validación de publicación devuelve checks correctos para temas válidos e inválidos.
- Gates en verde (`cargo check`, `cargo test`, `pnpm typecheck`, `pnpm test --run`, `pnpm build`).
