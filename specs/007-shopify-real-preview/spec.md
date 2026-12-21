# Feature Specification: Vista Previa Real de Shopify (`shopify theme dev`)

**Feature Branch**: `007-shopify-real-preview`
**Status**: Implemented
**Input**: La vista previa del modelo no muestra el storefront real (Kalles/Liquid). Se requiere renderizar el tema real de Shopify dentro de la app mediante Shopify CLI.

## User Scenarios & Testing
### User Story 1 - Configurar tienda y arrancar preview real (P1)
Como usuario con un proyecto Shopify, quiero indicar mi tienda (y opcionalmente Theme ID/puerto), arrancar `shopify theme dev` y ver el storefront real dentro de la app en un iframe, sin modificar el tema live.

**Independent Test**: Abrir un proyecto Shopify, ver el formulario de conexión con tienda/theme sugeridos desde `.shopify/dev` (si existe), pulsar **Iniciar tienda real** y ver el iframe `http://127.0.0.1:<puerto>` cuando el servidor local esté listo.

### User Story 2 - Seguir el estado del proceso (P1)
Como usuario, quiero ver estados claros: iniciando, listo/en vivo, error si Shopify CLI falla o no está instalado, y poder detener/recargar la vista previa.

### User Story 3 - Conservar vista de modelo (P2)
Como usuario, quiero alternar entre **Tienda real** y **Modelo** para seguir usando la vista basada en el modelo de Theme Studio.

## Functional Requirements
- **FR-001**: Migración SQLite v4 con `project_preview_settings` (project_id FK cascade, shopify_store, shopify_theme_id, port, updated_at).
- **FR-002**: Resolver Shopify CLI vía `SHOPIFY_CLI_COMMAND` o `shopify` en PATH; error `SHOPIFY_CLI_NOT_FOUND` si falta.
- **FR-003**: Comandos Tauri `get_storefront_preview_state`, `start_storefront_preview`, `stop_storefront_preview` gestionando un proceso hijo con `PreviewManager` (Mutex) y logs temporales.
- **FR-004**: `start` valida proyecto Shopify/carpeta, normaliza tienda (acepta prefijo/dominio, sin esquema/ruta), Theme ID numérico opcional y puerto 1024–65535; detiene proceso previo y rechaza puerto ocupado; lanza `shopify theme dev --store ... --path ... --port ... --no-color --no-input --live-reload hot-reload [--theme ...]` sin shell.
- **FR-005**: `get state` reporta `running`, `ready` (puerto local abierto), `url`, `store`, `theme_id`, `port` y `message` (incluye cola del log si el proceso termina antes de iniciar).
- **FR-006**: Inferir tienda/theme sugeridos desde `.shopify/dev/theme-dev-<store>-<themeId>-*.jsonl` si no hay settings guardados.
- **FR-007**: UI en `EditorWorkspace` con pestañas **Tienda real** / **Modelo** para Shopify, formulario de inicio, polling de estado, iframe sandbox de la URL real, recargar y detener; Tiendanube conserva vista de modelo.
- **FR-009**: Proxy HTTP local en Rust entre la app y `shopify theme dev` que elimina `X-Frame-Options`/CSP de framing para permitir el iframe y reenvía contenido/cookies; si el puerto está ocupado busca el siguiente libre.
- **FR-008**: Probar con mocks IPC en Vitest y tests unitarios Rust (inferencia, normalización, resolución CLI, migración v4).

## Success Criteria
- La app puede iniciar/detener el preview real y mostrar el storefront real en el iframe.
- Los estados de error se muestran al usuario sin exponer secretos.
- Gates en verde (`cargo check`, `cargo test`, `pnpm typecheck`, `pnpm test --run`, `pnpm build`).
