# Feature Specification: Lienzo de Diseño Tipo Figma (Fundación)

**Feature Branch**: `009-design-canvas-foundation`
**Status**: Implemented
**Input**: El usuario quiere un lienzo visual tipo Figma para maquetar páginas (Home Desktop/Mobile, PDP, Landings) con frames, capas, pan/zoom y propiedades, antes de compilarlas al tema.

## User Scenarios & Testing
### User Story 1 - Abrir un lienzo de diseño por proyecto (P1)
Como usuario, quiero entrar desde Proyectos → **Diseñar** a un workspace de diseño con frames iniciales de Escritorio (1440×900) y Móvil (390×844), pan/zoom y guardado local en SQLite.

### User Story 2 - Crear y organizar frames (P1)
Como usuario, quiero agregar frames Desktop/Mobile, renombrarlos, cambiar tamaño/fondo, duplicarlos y eliminarlos con confirmación lógica (siempre conservar al menos uno).

### User Story 3 - Insertar y editar capas (P1)
Como usuario, quiero insertar rectángulo, texto, botón, imagen y contenedor dentro del frame activo; seleccionarlos desde el canvas o desde Capas; moverlos y redimensionarlos con pointer events; editar propiedades (nombre, contenido, URL imagen, X/Y, ancho/alto, fondo, color, tipografía, radio, opacidad).

### User Story 4 - Historial y persistencia (P2)
Como usuario, quiero deshacer/rehacer operaciones de estructura/movimiento y guardar/cargar el documento de diseño.

## Functional Requirements
- **FR-001**: Migración SQLite v5 con tabla `design_documents` (project_id PK FK cascade, name, document_json, timestamps).
- **FR-002**: Servicio Rust `design_document` con DTOs `DesignDocumentDto`, `DesignFrameDto`, `DesignNodeDto`; documento default con frames Escritorio/Móvil; load/save/validación (ids únicos, frame referenciado, tipos soportados, dimensiones/posición/color/longitudes).
- **FR-003**: Comandos Tauri `load_design_document(projectId)` y `save_design_document(input)`.
- **FR-004**: Nuevo workspace **Diseño** accesible desde sidebar y botón **Diseñar** en cada proyecto.
- **FR-005**: Canvas HTML/CSS con transform pan/zoom (25%–200%), frames posicionados en canvas infinito, grilla de fondo, selección azul.
- **FR-006**: Panel izquierdo Páginas/Frames y Capas; toolbar de inserción (Contenedor, Texto, Botón, Rectángulo, Imagen); panel derecho de propiedades contextual frame/capa; botones Deshacer/Rehacer, zoom, Centrar, Guardar diseño.
- **FR-007**: Mover capas/frames y redimensionar capa con Pointer Events y conversión por zoom; historial en memoria; guardado explícito a SQLite.
- **FR-008**: Pruebas Rust (default, roundtrip, validaciones) y Vitest (abrir lienzo, insertar texto, editar contenido, agregar frame y guardar).

## Success Criteria
- Se abre el lienzo con 2 frames, se agregan capas/frames, se editan propiedades y se guarda en SQLite.
- Gates en verde (`cargo check`, `cargo test`, `pnpm typecheck`, `pnpm test --run`, `pnpm build`).
