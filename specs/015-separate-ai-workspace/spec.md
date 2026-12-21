# Feature Specification: Espacio de IA separado estilo Orca

**Feature Branch**: `015-separate-ai-workspace`
**Status**: Implemented
**Input**: El usuario aclaró que la terminal IA no debe vivir dentro del editor visual, sino como un espacio aparte debajo de "Editor visual" en la navegación, con una interfaz tipo Orca.

## Functional Requirements
- **FR-001**: Nueva sección de navegación **IA / Terminales** en el sidebar, debajo de **Editor visual**, habilitada cuando hay proyecto seleccionado; también botón **Terminal IA** en la tarjeta del proyecto.
- **FR-002**: La terminal IA se elimina por completo de `EditorWorkspace`; el editor visual queda solo con su preview/estructura/propiedades y GSAP.
- **FR-003**: Nuevo espacio dedicado `AgentTerminalWorkspace` con interfaz estilo Orca:
  - sidebar izquierdo con sesiones IA por agente (Claude, Codex, Antigravity, OpenCode Go), estado disponible/activa/finalizó y contexto de página;
  - selector de template/página y sección para la sesión;
  - resumen de tokens y frames/capas del lienzo;
  - área principal de terminal oscura con pestañas de sesiones abiertas, botones nueva sesión/cierre y barra de estado con `cwd` y archivo de contexto.
- **FR-004**: Cada agente conserva su propia sesión PTY independiente al cambiar de pestaña; se puede abrir y alternar entre varios agentes sin cerrar los demás.
- **FR-005**: El contexto enviado a cada sesión usa el template y la sección elegidos en el espacio de IA, además de todo el contexto del proyecto, modelo, lienzo, GSAP y reglas de trabajo.
- **FR-006**: Pruebas Vitest actualizadas: el editor visual no contiene la terminal; navegación por sidebar y botón de tarjeta abre el espacio separado; apertura de sesiones Claude/Codex independientes y cambio de pestañas con contexto correcto.

## Success Criteria
- El bloque IA ya no aparece dentro del editor visual.
- Existe una interfaz separada, tipo Orca, accesible desde **IA / Terminales** debajo de **Editor visual** y desde **Terminal IA** en la tarjeta del proyecto.
- Gates en verde.
