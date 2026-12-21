# Implementation Plan: 009-design-canvas-foundation

## Constitution Check
- **I. Editor Visual**: Se agrega un lienzo de diseño de frames/capas sin romper el editor de secciones real. ✅
- **II. Modelo Común**: El documento de diseño es agnóstico de plataforma; el compilador a Shopify/Tiendanube será fase posterior. ✅
- **III. Local-First**: Persistencia SQLite local; sin red. ✅
- **IV. Tauri estricto**: Rust valida/persiste; React/TS estricto para canvas. ✅
- **V. Seguridad**: Validación de DTOs, URLs sin ejecución, sin shell. ✅
- **VI. Spec-Driven**: spec/plan/tasks, pruebas y gates. ✅

## Technical Context
- Migración `005_create_design_documents.sql` + `db/design_repo.rs`.
- Servicio `services/design_document.rs` + `commands/design.rs`.
- Frontend: `types/design.ts`, `lib/design-ipc.ts`, `components/design/DesignCanvasWorkspace.tsx`, integración en `AppShell`, `App`, `ProjectList`, `ProjectCard`.
- Pruebas Rust y Vitest.
