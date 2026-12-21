# Implementation Plan: 012-project-design-context
- Migración `007_create_project_design_context.sql` + `db/design_context_repo.rs`.
- Servicio `services/design_context.rs` (extracción tolerante JSON/CSS, clasificación, persistencia y fallback sin compartir).
- Integración en `design_agents::build_shared_context` con sección exclusiva del proyecto.
- Comandos en `commands/design_context.rs`.
- Frontend: `types/design-context.ts`, `lib/design-context-ipc.ts`, `components/design/DesignContextPanel.tsx`, botón **Contexto del proyecto** en `DesignCanvasWorkspace`.
- Pruebas Rust y Vitest.
