# Figma-Shopiffy-Tiendanube Constitution

## Core Principles

### I. Editor Visual Basado en Secciones (Section-First Editor)
El editor DEBE construir temas mediante secciones, bloques y componentes reutilizables (hero, grid de productos, banners, footer, etc.) sobre una vista previa real; no será un lienzo libre pixel por pixel. Cada cambio visual debe corresponder a una estructura exportable y editable del tema.
- **Racional:** Un tema de e-commerce debe seguir siendo código mantenible y compatible con la plataforma; la edición visual debe mapear a secciones reales, no a HTML desconectado.

### II. Modelo Común con Adaptadores por Plataforma (Shopify Primero)
El sistema DEBE modelar Página → Sección → Bloque → Props/Estilos/Responsive en un núcleo común independiente de la plataforma, y traducir mediante adaptadores. La primera plataforma implementada DEBE ser **Shopify** (Liquid + JSON templates + schemas); Tiendanube se integrará después reutilizando el modelo común sin acoplar el núcleo.
- **Racional:** Las estructuras conceptuales se parecen, pero la sintaxis, APIs y validaciones difieren; una capa común evita duplicar el editor.

### III. Local-First y Código del Tema como Fuente de Verdad
Los proyectos, temas, versiones y metadatos viven en SQLite local gestionado por Rust, y el tema en disco/Git es la fuente de verdad. La app DEBE funcionar sin nube y permitir importar/exportar temas locales. La vista previa usa un iframe aislado y datos simulados o locales antes de conectar APIs remotas.
- **Racional:** Editar temas requiere rapidez, control de archivos y trabajo offline; publicar debe ser una acción explícita.

### IV. Frontera Estricta Tauri v2: Rust Seguro y React Tipado
El backend Rust es el único responsable de SQLite, archivos, Git, validaciones, secretos y subprocesos (CLI/API de Shopify y Tiendanube). El frontend React usa TypeScript `strict: true` sin `any` injustificado y solo se comunica mediante comandos Tauri tipados y capacidades mínimas (`core:default`, `dialog:allow-open` y las estrictamente necesarias).
- **Racional:** Mantener seguridad y bajo consumo, evitando exponer shell o sistema de archivos al frontend.

### V. Seguridad de Credenciales y Aislamiento de Secretos (NON-NEGOTIABLE)
Ningún token, API key, cookie de sesión o secreto de Shopify/Tiendanube puede estar en el repo, en el frontend ni en logs. Las credenciales se leen solo en Rust desde configuración local fuera de Git o llavero del sistema, y los errores se redactan. El HTML/JS de temas importados se renderiza en iframe sandbox sin acceso a Node/Tauri.
- **Racional:** Los temas y apps manejan acceso de escritura a tiendas de producción y código de terceros.

### VI. Entrega Incremental Guiada por Especificación y Verificación (NON-NEGOTIABLE)
Ningún módulo se construye fuera del flujo Spec-Driven Development (Spec-Kit: `Specify → Plan → Tasks → Implement`). Cada fase tiene `spec.md`, `plan.md` y `tasks.md` en `specs/NNN-nombre/`, con Constitution Check I–VI, y se cierra solo con `cargo check`, `cargo test`, `pnpm typecheck`, `pnpm test --run` y `pnpm build` en verde.
- **Racional:** Mantener control del alcance en un producto con dos plataformas y un editor visual complejo.

## Stack Tecnológico

- **Escritorio/Backend:** Tauri v2 + Rust, SQLite con migraciones versionadas (`rusqlite`), `serde`, `tokio` cuando haga falta concurrencia.
- **Frontend:** React 19 + TypeScript `strict: true` + Vite + Tailwind CSS v4 + `lucide-react`; pruebas con Vitest + Testing Library.
- **Preview:** iframe sandbox con HTML/CSS/JS del tema y datos mock; más adelante motores Liquid/Twig y datos reales.
- **Integraciones:** Shopify CLI/Admin API/Theme Check y API de Tiendanube aisladas en adaptadores Rust; nunca comandos shell arbitrarios desde el frontend.
- **Idioma:** UI, docs Spec-Kit y commits en español (Conventional Commits); identificadores de código y SQL en inglés.

## Hoja de Ruta Incremental

1. **`001-foundation-editor`:** App Tauri v2 base, SQLite de proyectos, shell del editor visual y gestión local de proyectos (enfocado a Shopify).
2. **`002-shopify-adapter`:** Inspección de temas Shopify locales: estructura (layout, templates, sections, snippets, assets, config), schemas de secciones y validaciones.
3. **`003-theme-model-preview`:** Modelo común de secciones/bloques/tokens, preview con iframe y edición visual persistente.
4. **`004-shopify-export`:** Exportación real de una copia del tema Shopify aplicando el modelo editado, tokens CSS y manifiesto, sin tocar la fuente.
5. **`005-tiendanube-adapter`:** Adaptador Tiendanube sobre el modelo común.
6. **`006-assets-preview-publish`:** Gestión de assets, versiones, publicación controlada y validaciones finales.
7. **`007-shopify-real-preview`:** Vista previa real del storefront Shopify mediante Shopify CLI `theme dev` integrada en iframe.
8. **`008-theme-writeback-live-edit`:** Aplicar el modelo (settings, nombres, tokens, manifiesto) a los archivos reales del tema y refrescar la vista previa.
9. **`009-design-canvas-foundation`:** Lienzo tipo Figma con frames Desktop/Mobile, capas, pan/zoom, inserción/movimiento/redimensionado, propiedades y guardado SQLite.
10. **`010-design-agent-orchestration`:** Orquestación multi-agente estilo Orca (Claude, ChatGPT/Codex, OpenCode Go, Antigravity) con planner, especialistas en paralelo, síntesis, contexto de diseño y documento aplicable al lienzo.
11. **`011-dark-mode`:** Tema oscuro de la aplicación con toggle persistente y cobertura visual completa.
12. **`012-project-design-context`:** Contexto visual exclusivo por proyecto (colores, tipografía, bordes, spacing, sombras, notas) extraído de su tema y usado por los agentes IA sin compartirse entre proyectos.
13. **`013-agent-canvas-apply`:** Aplicación confiable de las propuestas de agentes al lienzo: extracción tolerante, documento de respaldo, auto-aplicación y guardado.
14. **`014-agent-terminal-gsap`:** Terminal IA embebida por proyecto con contexto de página (template, sección, tokens, contexto visual, lienzo y GSAP) y preview de página animado con GSAP.
15. **`015-separate-ai-workspace`:** Espacio de IA separado estilo Orca (sección **IA / Terminales** debajo de **Editor visual**), con sesiones PTY independientes por agente y contexto de página seleccionable.
16. **`016-persist-agent-sessions`:** Las sesiones PTY y el buffer de las terminales IA se conservan al salir y volver al espacio de IA del mismo proyecto.

## Governance

Esta Constitución tiene precedencia sobre decisiones ad-hoc. Toda fase requiere documentos revisados antes de implementar. Los cambios de gobernanza o stack deben actualizar este archivo con versionado semántico y justificación.

**Version**: 1.11.0 | **Ratified**: 2026-12-21 | **Last Amended**: 2026-12-21
