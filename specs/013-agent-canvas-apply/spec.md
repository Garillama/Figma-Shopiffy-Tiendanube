# Feature Specification: Aplicación Confiable de Agentes al Lienzo

**Feature Branch**: `013-agent-canvas-apply`
**Status**: Implemented
**Input**: El usuario reportó que al mandar un brief a los agentes IA la propuesta no hacía nada en el lienzo.

## Diagnóstico
- La síntesis del agente devolvía Markdown sin el bloque JSON `theme-studio-design-document`, por lo que `document` quedaba en `null` y no aparecía la acción para aplicar al lienzo.
- La extracción solo aceptaba bloques cercados `json` con claves camelCase exactas.
- La selección por defecto activaba todos los especialistas en secuencia, haciendo la orquestación muy lenta.
- Aunque existiera documento, la aplicación al lienzo solo cambiaba el estado en memoria y no lo guardaba hasta pulsar otra vez **Guardar diseño**.

## Functional Requirements
- **FR-001**: Extracción tolerante del documento de diseño: bloques cercados o JSON sin cercas rodeado de texto, alias snake_case (`frame_id`, `font_size`, `layers`, etc.) y tipos alternativos.
- **FR-002**: Si la síntesis no incluye JSON válido, generar un documento de respaldo determinista con frames Desktop (1440×900) y Móvil (390×844), capas de hero, CTAs, imagen, confianza y copy extraído de la propuesta, usando la paleta y radios del contexto del proyecto.
- **FR-003**: La propuesta se aplica y guarda automáticamente en el documento de diseño del proyecto al terminar la orquestación; el panel muestra aviso y botón **Ver lienzo**.
- **FR-004**: Los especialistas quedan desactivados por defecto (Planner + síntesis); el usuario puede activarlos manualmente. Prompt con límite de extensión para respuestas más rápidas.
- **FR-005**: Errores de guardado se reportan al usuario sin marcar la propuesta como aplicada.
- **FR-006**: Pruebas Rust de extracción tolerante y documento de respaldo; Vitest de auto-aplicación, guardado y cierre del panel.

## Success Criteria
- Toda orquestación completada produce un documento aplicable y visible en el lienzo aunque el agente no siga el formato JSON.
- El lienzo queda actualizado y persistido al terminar, sin pasos extra obligatorios.
