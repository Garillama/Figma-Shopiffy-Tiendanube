# Feature Specification: Modelo de Tema y Vista Previa Persistente

**Feature Branch**: `003-theme-model-preview`
**Status**: Implemented
**Input**: Del roadmap aprobado: modelo común de páginas/secciones/bloques/tokens, preview desde el modelo y edición visual persistente.

## User Scenarios & Testing
### User Story 1 - Cargar el modelo de tema desde Shopify (P1)
Como usuario, quiero que al abrir un proyecto Shopify se genere/lea un modelo local con sus páginas (templates), secciones y tokens de diseño, para editarlo sin tocar aún los archivos del tema.

**Independent Test**: Abrir un proyecto Shopify con un tema local; el panel izquierdo muestra las secciones del modelo persistido, la vista previa se construye desde el modelo y el panel derecho muestra los tokens.

### User Story 2 - Editar y guardar secciones (P1)
Como usuario, quiero editar nombre, visibilidad, título, subtítulo, texto de botón y colores de una sección y guardarlos en SQLite para que la vista previa y futuras exportaciones los conserven.

**Independent Test**: Cambiar el nombre/título de una sección por el editor, guardar, recargar la app y confirmar que los cambios persisten y la vista previa los refleja.

### User Story 3 - Editar y guardar tokens de diseño (P2)
Como usuario, quiero cambiar los tokens de color/radio y guardarlos para que la vista previa del tema use esos valores.

## Functional Requirements
- **FR-001**: Migración SQLite v2 con `theme_pages`, `theme_sections` y `design_tokens` (FK cascade a proyectos, unicidad por proyecto/clave).
- **FR-002**: Comandos Tauri `load_theme_model`, `update_theme_section`, `update_design_token`.
- **FR-003**: Al cargar un proyecto Shopify sin modelo, sembrar páginas desde `templates`, secciones desde `inspect_shopify_theme` y tokens por defecto; no duplicar ni sobrescribir ediciones en cargas posteriores.
- **FR-004**: Validar nombre de sección, longitudes de settings/tokens y errores controlados en español.
- **FR-005**: El editor muestra el modelo real, permite editar y guardar sección y tokens, muestra avisos de guardado/error y genera el iframe de vista previa desde el modelo (omitiendo secciones ocultas y usando tokens).
- **FR-006**: Si el tema no es válido o no hay modelo, mantener el fallback de vista de ejemplo sin romper la UI.

## Success Criteria
- Gates en verde (`cargo check`, `cargo test`, `pnpm typecheck`, `pnpm test --run`, `pnpm build`).
- Editar una sección y un token se refleja en SQLite y en la UI tras guardar.
- Sin secretos ni escritura en archivos del tema en esta fase.
