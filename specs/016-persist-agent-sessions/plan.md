# Implementation Plan: 016-persist-agent-sessions
- `App.tsx`: estado `agentsMounted` + render persistente de `AgentTerminalWorkspace` con `key={project.id}` y visibilidad por sección.
- `AgentTerminalWorkspace.tsx` / `TerminalViewport.tsx`: prop `visible` para ajustar/enfocar xterm al volver.
- Vitest: verificar persistencia de pestañas y ausencia de llamadas de cierre al navegar.
