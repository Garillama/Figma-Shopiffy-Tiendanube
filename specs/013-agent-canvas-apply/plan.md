# Implementation Plan: 013-agent-canvas-apply
- `design_agents.rs`: extracción de JSON sin cercas/alias, normalización tolerante, documento de respaldo con paleta del proyecto, prompts concisos y timeout de 180 s.
- `DesignAgentsPanel.tsx`: especialistas vacíos por defecto, auto-aplicación al terminar, aviso con **Ver lienzo** y manejo de errores de guardado.
- `DesignCanvasWorkspace.tsx`: aplicar propuesta y guardar automáticamente vía `saveDesignDocument`.
- Pruebas Rust y Vitest.
