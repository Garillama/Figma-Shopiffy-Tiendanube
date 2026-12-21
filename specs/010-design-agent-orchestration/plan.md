# Implementation Plan: 010-design-agent-orchestration

## Constitution Check
- **I. Editor Visual**: La orquestación produce un documento aplicable al lienzo tipo Figma. ✅
- **II. Modelo Común**: Los agentes reciben contexto de proyecto/lienzo/modelo sin acoplarse a una plataforma. ✅
- **III. Local-First**: Historial en SQLite; los CLIs se ejecutan localmente. ✅
- **IV. Tauri estricto**: Rust orquesta procesos/parseo/persistencia; React solo UI tipada. ✅
- **V. Seguridad**: Sin shell, cwd temporal, timeouts, sin secretos en prompts/DB; validación de documento. ✅
- **VI. Spec-Driven**: spec/plan/tasks, pruebas y gates. ✅

## Technical Context
- Migración `006_create_design_agent_runs.sql` + `db/design_agent_repo.rs`.
- Servicio `services/design_agents.rs` + `commands/design_agents.rs`.
- Frontend: `types/design-agents.ts`, `lib/design-agents-ipc.ts`, `components/design/DesignAgentsPanel.tsx`, integración en `DesignCanvasWorkspace.tsx`.
- Pruebas Rust con runner falso y Vitest mock IPC.
