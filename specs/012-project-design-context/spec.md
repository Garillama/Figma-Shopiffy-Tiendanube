# Feature Specification: Contexto de Diseño Exclusivo por Proyecto

**Feature Branch**: `012-project-design-context`
**Status**: Implemented
**Input**: El usuario pidió que el contexto no se comparta entre proyectos: cada proyecto debe tener sus propios colores globales, bordes/radios, tipografía y definiciones generales extraídas de su tema, para que los agentes sepan cómo diseñar sin mezclar estilos ajenos.

## Functional Requirements
- **FR-001**: Migración SQLite v7 con tabla `project_design_context` (project_id PK FK cascade, context_json, notes, updated_at).
- **FR-002**: Servicio Rust `design_context` con DTOs de tokens agrupados: `colors`, `typography`, `borders`, `spacing`, `shadows`, `other`, `notes`, `source`, `updated_at`.
- **FR-003**: Extracción exclusiva por proyecto desde SU carpeta de tema:
  - Shopify: `config/settings_data.json`, variables CSS de `assets/*.css|scss|tpl`.
  - Tiendanube: `config/settings_data.json`, `config/settings_schema.json`, `config/defaults.txt`, `static/**/*.css|scss|tpl`, `layouts/resources/style-tokens.tpl`.
  - Clasificación por color/hex, tipografía, radio/borde, espaciado, sombra y layout/componentes.
- **FR-004**: Persistencia por `project_id`; lecturas/ediciones/refresh de un proyecto no afectan a otro.
- **FR-005**: Comandos Tauri `get_project_design_context`, `refresh_project_design_context`, `update_project_design_context_notes`.
- **FR-006**: El prompt de orquestación de agentes incluye una sección **CONTEXTO DE DISEÑO EXCLUSIVO DE ESTE PROYECTO** con tokens y notas del proyecto, indicando explícitamente no usar tokens de otros proyectos.
- **FR-007**: Panel **Contexto del proyecto** en el lienzo de diseño: muestra swatches y tokens por grupo, fuente, notas editables, guardar notas y **Re-extraer del tema**.
- **FR-008**: Tests Rust de extracción Shopify/Tiendanube, aislamiento entre dos proyectos, persistencia de notas y prompt de agentes sin fuga de contexto entre proyectos; Vitest del panel.

## Success Criteria
- Dos proyectos con temas distintos obtienen contextos distintos y los prompts de cada uno contienen solo su paleta/tipografía.
- Gates en verde (`cargo check`, `cargo test`, `pnpm typecheck`, `pnpm test --run`, `pnpm build`).
