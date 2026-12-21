# Implementation Plan: 015-separate-ai-workspace
- `AppShell.tsx`: nueva sección `agents` con botón **IA / Terminales** debajo de **Editor visual**.
- `App.tsx`: render de `AgentTerminalWorkspace` y handler `handleOpenAgents`.
- `ProjectList.tsx` / `ProjectCard.tsx`: botón **Terminal IA**.
- `EditorWorkspace.tsx`: retirar `AgentTerminalPanel` y el wrapper extra.
- `AgentTerminalWorkspace.tsx`: cargar modelo/inspección/lienzo, selectores de template/sección, sesiones por agente, terminal xterm y listeners Tauri.
- Eliminar `AgentTerminalPanel.tsx`; actualizar Vitest.
