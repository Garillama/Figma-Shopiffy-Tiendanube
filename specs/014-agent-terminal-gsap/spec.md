# Feature Specification: Terminal IA por proyecto con contexto de página y movimiento GSAP

**Feature Branch**: `014-agent-terminal-gsap`
**Status**: Implemented
**Input**: El usuario pidió mejorar el editor visual/lienzo para que "sepa lo que está haciendo", usar GSAP para animaciones de la página y añadir un bloque debajo del editor visual para trabajar con CLIs de IA por separado (Claude, Codex, Antigravity, OpenCode Go) abriendo una terminal con todo el contexto de la página.

## Functional Requirements
- **FR-001**: Bloque **IA del proyecto · Terminal con contexto** debajo del editor visual (`EditorWorkspace`), colapsable y con pestañas independientes para Claude, ChatGPT (Codex), Antigravity y OpenCode Go.
- **FR-002**: Cada agente corre en su propio PTY dentro de Theme Studio (no en terminales externas ni Orca); se pueden abrir varias sesiones, cambiar de pestaña sin cerrar las demás y cerrar/reabrir cada una por separado.
- **FR-003**: Al abrir una sesión se genera un archivo de contexto por sesión (en `app_data_dir/agent-context/<projectId>/<sessionId>.md`) con: proyecto y plataforma, ruta del tema, template activo, secciones de la plantilla, sección seleccionada y sus ajustes, modelo del tema y tokens, contexto visual exclusivo del proyecto (colores, tipografía, bordes, spacing, sombras, notas), frames/capas del lienzo de diseño, reglas de movimiento con GSAP y reglas de trabajo.
- **FR-004**: El CLI se inicia en la carpeta real del tema con variables `THEME_STUDIO_CONTEXT_FILE`, `THEME_STUDIO_PROJECT_ID` y `THEME_STUDIO_AGENT_ID`, y un prompt inicial que indica leer el archivo de contexto; los flags se adaptan a cada CLI (`--append-system-prompt` + prompt en Claude, prompt posicional en Codex, `--prompt` en OpenCode, `--prompt-interactive` en Antigravity). Se limpian variables de hosts externos (`ORCA_*`, `OPENCODE*`, etc.).
- **FR-005**: Terminal embebida con `@xterm/xterm` + `@xterm/addon-fit`, salida en streaming por eventos Tauri (`agent-terminal-output`, `agent-terminal-exit`), entrada del usuario y redimensionado hacia el PTY.
- **FR-006**: Preview de página en `EditorWorkspace` con animaciones GSAP (timeline de entrada sobria para header/secciones con stagger y `clearProps`), control **GSAP** para activar/desactivar y botón **Reproducir**; respeta `prefers-reduced-motion`. El iframe del modelo usa `sandbox="allow-scripts"` sin mismo origen.
- **FR-007**: El contexto de página y la guía de agentes indican usar GSAP como librería de movimiento de la página.
- **FR-008**: Pruebas Rust del contexto de página, archivo por sesión y comandos por CLI; Vitest del bloque de terminal, apertura de sesiones independientes por agente y cambio de pestañas.

## Success Criteria
- El editor visual muestra debajo el bloque de terminal IA y cada agente se abre de forma independiente con su contexto de página.
- El preview de la página reproduce una animación GSAP al cargar o pulsar **Reproducir**, respetando accesibilidad.
- Gates en verde (`cargo check`, `cargo test`, `pnpm typecheck`, `pnpm test --run`, `pnpm build`).
