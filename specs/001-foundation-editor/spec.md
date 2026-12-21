# Feature Specification: Fundación del Editor Visual (Shopify First)

**Feature Branch**: `001-foundation-editor`

**Status**: Approved
**Input**: Aplicación de escritorio local-first para crear/editar visualmente temas de Shopify y Tiendanube, comenzando por Shopify.

## User Scenarios & Testing

### User Story 1 - Gestionar proyectos de temas locales (P1)
Como diseñador/desarrollador, quiero crear proyectos de tema con plataforma (Shopify primero), carpeta local permitida y descripción, para organizar mis temas antes de editarlos.

**Independent Test**: Crear un proyecto Shopify con una carpeta existente, verlo en la lista, editarlo, abrir la carpeta en el explorador y eliminarlo; la base SQLite conserva solo los proyectos existentes.

**Acceptance Scenarios**:
1. Dado una app recién abierta, cuando no hay proyectos, veo un estado vacío con botón para crear el primero.
2. Dado el formulario de proyecto, cuando selecciono plataforma Shopify, nombre y carpeta válida, se guarda y aparece en la lista con badge Shopify y ruta.
3. Dado un proyecto existente, puedo editar nombre/descripción/plataforma/ruta o eliminarlo con confirmación.
4. Dado una carpeta inexistente, se muestra error controlado en español sin crear el proyecto.

### User Story 2 - Abrir el shell del editor visual (P2)
Como usuario, quiero abrir un proyecto y ver un espacio de trabajo tipo Figma con paneles de páginas/capas, vista previa y propiedades, para iniciar el flujo de edición visual.

**Independent Test**: Pulsar “Abrir editor” en un proyecto y ver el shell con sidebar de navegación, panel izquierdo de estructuras, iframe de vista previa con mock de tienda y panel derecho de propiedades; poder volver a Proyectos.

**Acceptance Scenarios**:
1. Al abrir un proyecto, el topbar muestra nombre, plataforma y carpeta, y el canvas muestra una vista previa de tienda de ejemplo aislada en iframe.
2. El panel izquierdo lista secciones del tema de ejemplo y permite seleccionarlas para resaltarlas.
3. El panel derecho muestra estado vacío/indicaciones de propiedades y tokens para la sección seleccionada.
4. El botón “Volver a proyectos” regresa a la lista sin perder datos.

## Functional Requirements
- **FR-001**: Backend Rust con SQLite `projects` (id, name, description, platform `shopify|tiendanube`, theme_path, created_at, updated_at), migración v1 y validación de carpeta existente.
- **FR-002**: Comandos Tauri `list_projects`, `create_project`, `update_project`, `delete_project`, `open_project_folder` y `pick` vía plugin dialog.
- **FR-003**: UI React estricta con shell de navegación, lista de proyectos, alta/edición/eliminación, y editor con paneles + preview iframe sandbox.
- **FR-004**: Errores tipados en español (proyecto no encontrado, carpeta inválida, validación).
- **FR-005**: Sin secretos, sin shell arbitrario al frontend; `capabilities` mínimas.
- **FR-006**: Pruebas Rust y Vitest cubriendo CRUD/validaciones y flujo de UI del editor.

## Key Entities
- **Project**: proyecto de tema con plataforma, carpeta local y metadatos.
- **EditorPreview**: maqueta visual local de tienda de ejemplo para validar el shell.

## Success Criteria
- Un usuario crea, edita, abre y elimina un proyecto en < 30 s sin errores.
- El editor abre en < 2 s con sidebar, preview y panel de propiedades.
- Gates: `cargo check`, `cargo test`, `pnpm typecheck`, `pnpm test --run`, `pnpm build` en verde.
