# Feature Specification: Adaptador Shopify (Importación y Estructura)

**Feature Branch**: `002-shopify-adapter`
**Status**: Ready for implementation
**Input**: Importar y analizar un tema local de Shopify para alimentar el editor visual con secciones, templates y assets reales, sin modificar archivos todavía.

## User Scenarios & Testing
### User Story 1 - Inspeccionar un tema Shopify local (P1)
Como usuario con un proyecto Shopify, quiero que el editor lea su carpeta y muestre la estructura real del tema (secciones, templates, assets y configuración) en lugar de datos de ejemplo.

**Independent Test**: Con una carpeta de tema Shopify mínima (`layout/theme.liquid`, `sections/hero.liquid` con `{% schema %}`, `templates/index.json`, `assets/theme.css`), abrir el proyecto y ver el nombre del tema, secciones extraídas, templates y conteo de assets.

### User Story 2 - Validar errores de estructura (P2)
Como usuario, quiero mensajes claros si la carpeta no parece un tema Shopify o le faltan archivos base, sin modificar nada en disco.

## Functional Requirements
- **FR-001**: Comando Tauri `inspect_shopify_theme(projectId)` solo lectura; valida que el proyecto sea Shopify y la carpeta exista.
- **FR-002**: Detectar `layout/theme.liquid` (o `layout.liquid`) y contar `sections/*.liquid`, `templates/*.json|liquid`, `snippets/*.liquid`, `assets/*` y `config/settings_schema.json`.
- **FR-003**: Extraer secciones de `sections/*.liquid` parseando `{% schema %}` JSON con `name` y `settings` si está disponible; ignorar secciones inválidas sin romper.
- **FR-004**: Extraer templates con su nombre e id desde `templates/` (priorizar JSON templates).
- **FR-005**: Editor visual muestra la estructura real del tema en el panel izquierdo y el resumen en el panel derecho; fallback a estado claro si el tema no es válido.
- **FR-006**: Sin modificar archivos del tema, sin secretos, sin ejecutar shell.

## Success Criteria
- Un tema Dawn local muestra sus secciones/templates reales en menos de 1 s.
- Errores de carpeta inexistente o tema inválido se muestran en español.
- Gates en verde (`cargo check`, `cargo test`, `pnpm typecheck`, `pnpm test --run`, `pnpm build`).
