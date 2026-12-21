# Feature Specification: Conservar sesiones IA al salir y volver al espacio de terminales

**Feature Branch**: `016-persist-agent-sessions`
**Status**: Implemented
**Input**: El usuario reportó que al salir del bloque IA y volver a entrar, su terminal se cerraba.

## Functional Requirements
- **FR-001**: El espacio `AgentTerminalWorkspace` se mantiene montado (oculto) al navegar a Proyectos, Editor visual o Diseño, para el mismo proyecto seleccionado, de modo que no se destruyan los PTY ni el buffer de xterm.
- **FR-002**: Las sesiones solo se cierran cuando cambia el proyecto seleccionado, se elimina el proyecto, se cierra la app o el usuario pulsa **Cerrar** en una pestaña.
- **FR-003**: Al volver a **IA / Terminales** o **Terminal IA** del mismo proyecto, las pestañas abiertas, el agente activo, la salida de la terminal y los procesos siguen vivos; la terminal se reajusta y enfoca al hacerse visible.
- **FR-004**: Prueba Vitest que verifica que salir a Proyectos y volver conserva las sesiones de Claude y Codex, no llama a `close_agent_terminal` y no vuelve a iniciar sesiones.

## Success Criteria
- Salir del espacio IA y volver al mismo proyecto no cierra ninguna terminal.
- Gates en verde.
