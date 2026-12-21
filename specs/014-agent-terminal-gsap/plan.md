# Implementation Plan: 014-agent-terminal-gsap
- `Cargo.toml`: dependencia `portable-pty`; `package.json`: `gsap`, `@xterm/xterm`, `@xterm/addon-fit`.
- Backend `services/agent_terminal.rs`: contexto de página por proyecto, archivo por sesión, comandos por CLI, gestor de PTYs, hilo lector con eventos Tauri, comandos `start/write/resize/close_agent_terminal`.
- Frontend `AgentTerminalPanel.tsx` + `TerminalViewport.tsx` + `agent-terminal-ipc.ts` + tipos.
- `EditorWorkspace.tsx`: bloque de terminal debajo del grid visual y preview con GSAP inline (respetando reduced motion) y controles GSAP/Reproducir.
- Pruebas Rust y Vitest.
