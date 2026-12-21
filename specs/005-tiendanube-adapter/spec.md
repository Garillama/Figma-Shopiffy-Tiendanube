# Feature Specification: Adaptador Tiendanube

**Feature Branch**: `005-tiendanube-adapter`
**Status**: Implemented
**Input**: Adaptar el modelo común de Theme Studio a temas locales de Tiendanube, cubriendo el modelo seccionable moderno (Twig + JSON templates + schemas) y el modelo clásico (`.tpl` + `snipplets`).

## User Scenarios & Testing
### User Story 1 - Inspeccionar un tema Tiendanube local (P1)
Como usuario con un proyecto Tiendanube, quiero que el editor lea su carpeta y detecte si es un tema seccionable o clásico, mostrando layouts, secciones, templates, bloques, snippets, assets y configuración.

**Independent Test**: Abrir un proyecto Tiendanube con una carpeta que contiene `layouts/layout.tpl`, `sections/hero.tpl` con `{% schema %}`, `templates/pages/home.json`, `blocks/`, `snippets/`, `static/` y `config/settings_schema.json`; el editor muestra la estructura y el resumen del tema.

### User Story 2 - Modelo común y edición para Tiendanube (P1)
Como usuario, quiero que las secciones y templates del tema Tiendanube se siembren en el modelo común (páginas, secciones, tokens) para editarlos desde el mismo editor y persistirlos en SQLite.

### User Story 3 - Exportar una copia del tema Tiendanube (P2)
Como usuario, quiero exportar una copia del tema Tiendanube a una carpeta destino aplicando nombres de secciones editados, tokens CSS y manifiesto, sin tocar el tema original.

## Functional Requirements
- **FR-001**: Servicio Rust `tiendanube_theme` de solo lectura: detecta layout válido, modo `sectionable|classic`, parsea `sections/*.tpl` con schema, templates recursivos (`templates/**/*.json|tpl`), bloques, snippets/snipplets, assets y archivos de configuración.
- **FR-002**: Comando Tauri `inspect_tiendanube_theme(projectId)`; solo proyectos Tiendanube; errores controlados en español.
- **FR-003**: Sembrar `theme_pages` y `theme_sections` desde la inspección Tiendanube al cargar el modelo por primera vez, con tokens por defecto (`Primario #2563eb`) y sin sobrescribir ediciones.
- **FR-004**: Comando Tauri `export_tiendanube_theme(projectId, destinationPath)` que copia el tema a `<destino>/<slug>-export`, ignora `.git/node_modules/dist/target`, actualiza `name` en schemas de secciones exportadas, genera `static/css/theme-studio-tokens.css` y `config/theme_studio.json`, re-inspecciona y devuelve validez/advertencias.
- **FR-005**: El editor reconoce proyectos Tiendanube: inspecciona con el adaptador correcto, muestra resumen/modo del tema, permite editar/guardar secciones y tokens, y exporta con el mismo botón **Exportar tema**.
- **FR-006**: Pruebas Rust con fixtures seccionable y clásico + exportación; prueba frontend de apertura/inspección/exportación Tiendanube.

## Success Criteria
- Fixture seccionable: secciones/templates/bloques/snippets/assets contados correctamente y exportación válida sin modificar la fuente.
- Fixture clásico: detectado como `classic`, templates `.tpl` recursivos y `snipplets` contados.
- Gates en verde (`cargo check`, `cargo test`, `pnpm typecheck`, `pnpm test --run`, `pnpm build`).
