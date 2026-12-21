# Feature Specification: Tema Oscuro de la Aplicación

**Feature Branch**: `011-dark-mode`
**Status**: Implemented
**Input**: El usuario pidió poder poner Theme Studio en tema dark.

## Functional Requirements
- **FR-001**: Activar/desactivar modo oscuro desde el sidebar con botón accesible (Modo oscuro / Modo claro).
- **FR-002**: Aplicar clase `dark` en `<html>` y persistir la preferencia en `localStorage` (`theme-studio-theme`), con modo oscuro por defecto si no hay preferencia.
- **FR-003**: Tailwind v4 con `@custom-variant dark (&:where(.dark, .dark *))` y `color-scheme` dark.
- **FR-004**: Cubrir con variantes dark las superficies, textos, bordes, badges, alertas, botones, canvas de diseño, editor, diálogos y panel de agentes.
- **FR-005**: Prueba Vitest del toggle y persistencia visual (clase dark en html).
