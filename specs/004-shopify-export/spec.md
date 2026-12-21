# Feature Specification: Exportación de Tema Shopify

**Feature Branch**: `004-shopify-export`
**Status**: Implemented
**Input**: Cerrar el flujo Shopify antes de pasar a Tiendanube: exportar una copia real del tema aplicando el modelo editado, sin tocar el tema fuente.

## User Scenarios & Testing
### User Story 1 - Exportar tema Shopify con cambios del modelo (P1)
Como usuario, quiero elegir una carpeta de destino y exportar una copia completa de mi tema Shopify con los nombres de secciones actualizados, los tokens de diseño en CSS y el manifiesto del modelo, para continuar el flujo hacia Shopify sin modificar mi carpeta original.

**Independent Test**: Crear un proyecto Shopify, editar el nombre de una sección, exportar a una carpeta temporal y verificar que:
- se copian los archivos del tema (excepto `.git`, `node_modules`, `dist`, `target`);
- la sección exportada tiene el nuevo nombre en su `{% schema %}`;
- la sección original permanece intacta;
- existe `assets/theme-studio-tokens.css` y `config/theme_studio.json`;
- el tema exportado pasa la inspección Shopify.

### User Story 2 - Errores claros de exportación (P2)
Como usuario, quiero que la app me avise si el destino ya contiene una exportación, si la carpeta de destino no existe o si el proyecto no es Shopify.

## Functional Requirements
- **FR-001**: Comando Tauri `export_shopify_theme(projectId, destinationPath)` que devuelve `ShopifyThemeExportDto` con `outputPath`, `filesCopied`, `sectionsUpdated`, `tokensCssPath`, `manifestPath`, `valid` y `warnings`.
- **FR-002**: Solo lectura del tema fuente; la exportación se escribe en `<destino>/<slug-proyecto>-export`; si ya existe se devuelve error de validación.
- **FR-003**: Copiar recursivamente el tema ignorando `.git`, `node_modules`, `dist`, `target` y `.DS_Store`.
- **FR-004**: Reescribir el `name` dentro del bloque `{% schema %}` de cada sección exportada que corresponda al modelo, preservando el resto del archivo.
- **FR-005**: Generar `assets/theme-studio-tokens.css` con variables `--ts-<token>` y `config/theme_studio.json` con el modelo serializado.
- **FR-006**: Validar el tema exportado con el inspector Shopify y devolver `valid` y advertencias.
- **FR-007**: Botón **Exportar tema** en el editor Shopify con selector de carpeta de destino, estado de carga, resultado visible y errores controlados.

## Success Criteria
- Exportar un tema fixture copia todos los archivos y aplica el nombre editado sin tocar el original.
- Gates en verde (`cargo check`, `cargo test`, `pnpm typecheck`, `pnpm test --run`, `pnpm build`).
- Sin credenciales ni llamadas de red; publicación remota queda fuera de esta fase.
