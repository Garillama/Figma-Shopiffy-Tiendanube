# Feature Specification: Orquestación de Agentes de Diseño (estilo Orca)

**Feature Branch**: `010-design-agent-orchestration`
**Status**: Implemented
**Input**: El usuario quiere trabajar dentro de Theme Studio con varios agentes IA (Claude, ChatGPT/Codex, OpenCode Go, Antigravity) coordinados tipo Orca: un planner, especialistas en paralelo y una síntesis, todos con contexto completo de diseño y criterio propio inspirado en `@figma-motion-design`.

## User Scenarios & Testing
### User Story 1 - Detectar agentes disponibles (P1)
Como usuario, quiero ver en el panel **Agentes IA** qué CLIs de agentes están instalados (Claude, ChatGPT/Codex, OpenCode Go, Antigravity) y elegir un coordinador y hasta 3 especialistas.

### User Story 2 - Orquestar un brief de diseño (P1)
Como usuario, quiero escribir un brief y lanzar una orquestación que:
1. El coordinador planifica (FASE 1).
2. Los especialistas trabajan en paralelo con roles de Páginas/UX, Sistema de diseño/Visual y Motion/CRO/Crítica.
3. El coordinador sintetiza una propuesta final (FASE FINAL) y un documento de diseño aplicable al lienzo.
Todo con contexto del proyecto, lienzo actual, modelo del tema y guía anti-slop.

### User Story 3 - Aplicar la propuesta al lienzo y conservar historial (P1)
Como usuario, quiero ver el resultado por etapas, aplicar el documento generado al lienzo actual con un botón y consultar el historial de orquestaciones del proyecto.

## Functional Requirements
- **FR-001**: Migración SQLite v6 con `design_agent_runs` (brief, coordinator, specialists, stages_json, result_markdown, document_json, status, error, timestamps).
- **FR-002**: Servicio Rust `design_agents` con:
  - `DesignAgentDto` y detección de binarios (`claude`, `codex`, `opencode`, `agy/antigravity`) con overrides `THEME_STUDIO_*_CLI`.
  - `DesignAgentRunner` trait; `SystemCliRunner` ejecuta cada CLI sin shell, con timeout 240 s, cwd temporal, salida a archivos temporales y errores controlados.
  - Pipeline `Planner → especialistas en paralelo → síntesis`, context builder con proyecto + JSON del lienzo + modelo del tema + brief + guía de diseño anti-slop; inspiración en figma-motion-design.
  - Extracción y validación del bloque ```json `theme-studio-design-document` generado por la síntesis.
- **FR-003**: Comandos Tauri `list_design_agents`, `run_design_orchestration`, `list_design_agent_runs`.
- **FR-004**: Panel `DesignAgentsPanel` en el lienzo de Diseño:
  - tarjetas de agentes con disponibilidad/modelo;
  - selector de coordinador y checkboxes de especialistas;
  - textarea de brief y botón **Orquestar diseño**;
  - etapas colapsables, propuesta final, estado y botón **Aplicar propuesta al lienzo**;
  - historial de corridas.
- **FR-005**: Botón **Agentes IA** en `DesignCanvasWorkspace`; aplicar documento reemplaza el documento del lienzo conservando undo y permite guardar.
- **FR-006**: La orquestación corre en un hilo separado (`#[tauri::command(async)]`) para no bloquear el hilo principal ni congelar la UI mientras los agentes trabajan.
- **FR-007**: Pruebas Rust con `FakeRunner` (plan, especialistas, síntesis, documento, persistencia, validaciones, detección) y Vitest del panel flujo completo.
- **FR-007**: Los agentes se ejecutan como procesos locales independientes de Theme Studio, directos (sin Orca): se limpian variables de entorno `ORCA_*`, `OPENCODE*`, `CLAUDE_CODE_*`, `CODEX_*`, `AI_AGENT`; no se abre terminal ni integración con Orca. Por defecto los especialistas corren en secuencia para ahorrar RAM, con opción explícita de paralelismo.

## Success Criteria
- Una corrida de prueba produce 5 etapas, propuesta final y documento válido aplicado al lienzo.
- Los prompts incluyen brief, proyecto, guía anti-slop y contexto del lienzo/tema.
- Gates en verde (`cargo check`, `cargo test`, `pnpm typecheck`, `pnpm test --run`, `pnpm build`).
