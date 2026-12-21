# Feature Specification: Aplicar el Modelo al Tema Real (Writeback + Live Edit)

**Feature Branch**: `008-theme-writeback-live-edit`
**Status**: Implemented
**Input**: El editor ya persistía el modelo y mostraba el tema real, pero los cambios del modelo no llegaban a los archivos del tema ni a la vista previa. Esta fase cierra el ciclo escribir -> previsualizar.

## User Scenarios & Testing
### User Story 1 - Guardar una sección actualiza el tema (P1)
Como usuario, tras editar propiedades de una sección y pulsar **Guardar sección**, quiero que el tema real en disco reciba los cambios compatibles (settings mapeados a los ids reales del schema dentro de la plantilla activa) y que la vista previa real se recargue.

### User Story 2 - Aplicar todo el modelo a la plantilla activa (P1)
Como usuario, quiero un botón **Aplicar al tema** que escriba los cambios del modelo (secciones, settings, tokens y manifiesto) sobre la plantilla/tema activo sin tocar otras plantillas.

### User Story 3 - Edición segura de campos genéricos (P1)
Como usuario, quiero que los campos vacíos no sobrescriban el tema y que los valores auto-sembrados antiguos se limpien para evitar cambios accidentales.

## Functional Requirements
- **FR-001**: Servicio Rust `theme_writeback` y comando Tauri `apply_theme_model_to_source({ projectId, templateId? })`.
- **FR-002**: Actualizar el `name` del schema de secciones solo si el nombre original no empieza con `t:` (preservar traducciones); registrar secciones actualizadas.
- **FR-003**: Parsear settings reales del schema de cada sección (`id`, `type`, `label`) y mapear los campos genéricos del modelo:
  - `heading`, `subheading`, `button_label` → settings de texto compatibles;
  - `background_color`, `text_color` → settings de color compatibles.
  - Si un campo está vacío, no se escribe.
- **FR-004**: Actualizar solo las instancias de secciones de la plantilla seleccionada (`templates/<templateId>.json` en Shopify y `templates/pages/home.json` en Tiendanube), preservando el resto de templates.
- **FR-005**: Escribir `assets/theme-studio-tokens.css` (Shopify) o `static/css/theme-studio-tokens.css` (Tiendanube) y `config/theme_studio.json`; en Shopify inyectar el `<link>` de tokens en `layout/theme.liquid` una sola vez.
- **FR-006**: La UI ejecuta el writeback automáticamente al guardar sección/tokens y también con el botón **Aplicar al tema**; recarga el iframe real y muestra resumen de archivos cambiados.
- **FR-007**: Seeds nuevos y reparación de BD dejan vacíos los settings genéricos auto-sembrados; el preview usa el nombre de la sección como fallback.
- **FR-008**: Pruebas Rust (Shopify + Tiendanube + plantilla inválida) y Vitest del flujo de aplicación.

## Success Criteria
- Guardar una sección modifica el JSON de la plantilla activa con los ids correctos y no toca otras plantillas.
- El tema sigue siendo válido y `shopify theme dev` recarga la vista previa al cambiar archivos.
- Gates en verde (`cargo check`, `cargo test`, `pnpm typecheck`, `pnpm test --run`, `pnpm build`).
