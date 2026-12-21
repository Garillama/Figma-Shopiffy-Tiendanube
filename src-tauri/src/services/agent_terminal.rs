//! Terminales IA embebidas por proyecto/página. Cada agente corre como proceso
//! PTY independiente dentro de Theme Studio y recibe un archivo de contexto con
//! la página activa, sección seleccionada, tokens, lienzo y reglas de movimiento.

use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::thread;

use portable_pty::{native_pty_system, ChildKiller, CommandBuilder, MasterPty, PtySize};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use uuid::Uuid;

use crate::db::projects_repo::{self, Platform, ProjectDto};
use crate::db::AppDatabase;
use crate::error::AppError;
use crate::services::{design_agents, design_context, design_document, theme_model};

const MAX_SECTIONS_IN_CONTEXT: usize = 120;
const MAX_CANVAS_NODES_IN_CONTEXT: usize = 80;
const CONTEXT_EVENT_OUTPUT: &str = "agent-terminal-output";
const CONTEXT_EVENT_EXIT: &str = "agent-terminal-exit";

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartAgentTerminalInput {
    pub project_id: String,
    pub agent_id: String,
    #[serde(default)]
    pub template_id: Option<String>,
    #[serde(default)]
    pub section_id: Option<String>,
    #[serde(default)]
    pub section_key: Option<String>,
    #[serde(default)]
    pub section_label: Option<String>,
    #[serde(default)]
    pub template_section_keys: Vec<String>,
    #[serde(default)]
    pub device: Option<String>,
    #[serde(default)]
    pub view_mode: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AgentTerminalSessionDto {
    pub session_id: String,
    pub agent_id: String,
    pub agent_name: String,
    pub project_id: String,
    pub context_path: String,
    pub working_directory: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentTerminalOutputEvent {
    pub session_id: String,
    pub data: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentTerminalExitEvent {
    pub session_id: String,
    pub reason: String,
}

struct TerminalSession {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    killer: Box<dyn ChildKiller + Send + Sync>,
}

#[derive(Default)]
pub struct TerminalManager {
    sessions: Mutex<HashMap<String, TerminalSession>>,
}

impl TerminalManager {
    fn insert(&self, session_id: String, session: TerminalSession) -> Result<(), AppError> {
        let mut guard = self.sessions.lock().map_err(|_| {
            AppError::terminal_failed("El gestor de terminales no está disponible.")
        })?;
        guard.insert(session_id, session);
        Ok(())
    }

    pub fn write(&self, session_id: &str, data: &str) -> Result<(), AppError> {
        let mut guard = self.sessions.lock().map_err(|_| {
            AppError::terminal_failed("El gestor de terminales no está disponible.")
        })?;
        let session = guard.get_mut(session_id).ok_or_else(|| {
            AppError::terminal_failed("La sesión de terminal no existe o ya terminó.")
        })?;
        session
            .writer
            .write_all(data.as_bytes())
            .map_err(|_| AppError::terminal_failed("No se pudo escribir en la terminal."))?;
        session
            .writer
            .flush()
            .map_err(|_| AppError::terminal_failed("No se pudo escribir en la terminal."))?;
        Ok(())
    }

    pub fn resize(&self, session_id: &str, cols: u16, rows: u16) -> Result<(), AppError> {
        let guard = self.sessions.lock().map_err(|_| {
            AppError::terminal_failed("El gestor de terminales no está disponible.")
        })?;
        let session = guard.get(session_id).ok_or_else(|| {
            AppError::terminal_failed("La sesión de terminal no existe o ya terminó.")
        })?;
        session
            .master
            .resize(PtySize {
                rows: rows.max(1),
                cols: cols.max(1),
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|_| AppError::terminal_failed("No se pudo redimensionar la terminal."))?;
        Ok(())
    }

    pub fn close(&self, session_id: &str) -> Result<(), AppError> {
        let mut guard = self.sessions.lock().map_err(|_| {
            AppError::terminal_failed("El gestor de terminales no está disponible.")
        })?;
        if let Some(mut session) = guard.remove(session_id) {
            let _ = session.killer.kill();
        }
        Ok(())
    }

    pub fn close_all(&self) {
        if let Ok(mut guard) = self.sessions.lock() {
            for (_, mut session) in guard.drain() {
                let _ = session.killer.kill();
            }
        }
    }
}

impl Drop for TerminalManager {
    fn drop(&mut self) {
        self.close_all();
    }
}

fn push_tokens(out: &mut String, label: &str, tokens: &[design_context::DesignContextTokenDto]) {
    if tokens.is_empty() {
        return;
    }
    let rendered: Vec<String> = tokens
        .iter()
        .take(40)
        .map(|token| format!("{}={}", token.name, token.value))
        .collect();
    out.push_str(&format!("- **{label}:** {}\n", rendered.join(", ")));
}

fn truncate_text(value: &str, max_chars: usize) -> String {
    let cleaned = value.replace('\n', " ").trim().to_string();
    if cleaned.chars().count() <= max_chars {
        cleaned
    } else {
        let mut truncated: String = cleaned.chars().take(max_chars).collect();
        truncated.push('…');
        truncated
    }
}

pub fn build_page_context(
    db: &AppDatabase,
    input: &StartAgentTerminalInput,
) -> Result<String, AppError> {
    let project = db
        .with_conn(|conn| projects_repo::find_by_id(conn, &input.project_id))?
        .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))?;
    let model = theme_model::load_theme_model(db, &project.id).ok();
    let design_context = design_context::get_project_design_context(db, &project.id).ok();
    let design_doc = design_document::load_design_document(db, &project.id).ok();

    let mut context = String::new();
    context.push_str("# CONTEXTO DE PÁGINA · THEME STUDIO\n\n");
    context.push_str("Estás trabajando dentro de **Theme Studio**, en la terminal IA de este proyecto. Usa este documento como la verdad actual de la página antes de proponer o editar código. Trabaja únicamente en la carpeta del tema indicada y mantén los tokens, estilos y componentes propios de este proyecto; no reutilices estilos de otros proyectos.\n\n");

    context.push_str("## Proyecto\n");
    context.push_str(&format!("- Nombre: {}\n", project.name));
    context.push_str(&format!(
        "- Plataforma: {}\n",
        match project.platform {
            Platform::Shopify => "Shopify",
            Platform::Tiendanube => "Tiendanube",
        }
    ));
    context.push_str(&format!("- Carpeta del tema: `{}`\n", project.theme_path));
    if let Some(description) = project
        .description
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        context.push_str(&format!("- Descripción: {description}\n"));
    }
    context.push_str(&format!("- Proyecto ID: `{}`\n\n", project.id));

    context.push_str("## Página / plantilla activa\n");
    let template_id = input
        .template_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    context.push_str(&format!(
        "- Template activo: {}\n",
        template_id.unwrap_or("(no especificado)")
    ));
    if let Some(view_mode) = input.view_mode.as_deref().filter(|value| !value.is_empty()) {
        context.push_str(&format!("- Vista del editor: {view_mode}\n"));
    }
    if let Some(device) = input.device.as_deref().filter(|value| !value.is_empty()) {
        context.push_str(&format!("- Dispositivo en preview: {device}\n"));
    }
    if let Some(model) = &model {
        if let Some(template) = template_id.and_then(|key| {
            model
                .pages
                .iter()
                .find(|page| page.template_key == key || page.id == key || page.name == key)
        }) {
            context.push_str(&format!(
                "- Página en modelo: {} (`{}`, tipo {})\n",
                template.name, template.template_key, template.kind
            ));
        }
        if !input.template_section_keys.is_empty() {
            let names: Vec<String> = input
                .template_section_keys
                .iter()
                .map(|key| {
                    model
                        .sections
                        .iter()
                        .find(|section| &section.section_key == key)
                        .map(|section| format!("{} ({})", section.name, section.section_key))
                        .unwrap_or_else(|| key.clone())
                })
                .collect();
            context.push_str(&format!(
                "- Secciones de esta plantilla (en orden): {}\n",
                names.join(" → ")
            ));
        }
    }
    context.push('\n');

    context.push_str("## Sección seleccionada\n");
    let selected_section = model.as_ref().and_then(|model| {
        model.sections.iter().find(|section| {
            input.section_id.as_deref() == Some(section.id.as_str())
                || input.section_key.as_deref() == Some(section.section_key.as_str())
                || input.section_label.as_deref() == Some(section.name.as_str())
        })
    });
    if let Some(section) = selected_section {
        context.push_str(&format!(
            "- Nombre: {}\n- Clave: `{}`\n- Habilitada: {}\n- Tipo: {}\n",
            section.name,
            section.section_key,
            if section.enabled { "sí" } else { "no" },
            section.kind
        ));
        let settings = &section.settings;
        context.push_str(&format!(
            "- Ajustes actuales: título={:?}, subtítulo={:?}, botón={:?}, fondo={:?}, texto={:?}\n",
            settings.heading,
            settings.subheading,
            settings.button_label,
            settings.background_color,
            settings.text_color
        ));
    } else if let Some(label) = input
        .section_label
        .as_deref()
        .filter(|value| !value.is_empty())
    {
        context.push_str(&format!("- Sección seleccionada en la UI: {label}\n"));
        if let Some(key) = input
            .section_key
            .as_deref()
            .filter(|value| !value.is_empty())
        {
            context.push_str(&format!("- Clave: `{key}`\n"));
        }
    } else {
        context.push_str("- No hay una sección seleccionada en este momento.\n");
    }
    context.push('\n');

    if let Some(model) = &model {
        context.push_str("## Modelo del tema\n");
        context.push_str(&format!(
            "- Templates/páginas: {}\n",
            model
                .pages
                .iter()
                .take(40)
                .map(|page| page.template_key.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
        context.push_str(&format!(
            "- Secciones detectadas: {}\n",
            model.sections.len()
        ));
        let section_list: Vec<String> = model
            .sections
            .iter()
            .take(MAX_SECTIONS_IN_CONTEXT)
            .map(|section| {
                format!(
                    "{} ({}){}",
                    section.name,
                    section.section_key,
                    if section.enabled { "" } else { " [oculta]" }
                )
            })
            .collect();
        context.push_str(&format!(
            "- Lista de secciones: {}\n",
            section_list.join(", ")
        ));
        context.push_str("- Tokens de diseño:\n");
        for token in &model.tokens {
            context.push_str(&format!(
                "  - {} = {} ({})\n",
                token.name, token.value, token.category
            ));
        }
        context.push('\n');
    }

    if let Some(design) = &design_context {
        context.push_str("## Contexto visual exclusivo de este proyecto\n");
        context.push_str(&format!("- Fuente: {}\n", design.source));
        push_tokens(&mut context, "Colores globales", &design.colors);
        push_tokens(&mut context, "Tipografía", &design.typography);
        push_tokens(&mut context, "Bordes y radios", &design.borders);
        push_tokens(&mut context, "Espaciados", &design.spacing);
        push_tokens(&mut context, "Sombras", &design.shadows);
        push_tokens(&mut context, "Otros (layout/componentes)", &design.other);
        if let Some(notes) = design
            .notes
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            context.push_str(&format!("- Notas del proyecto: {notes}\n"));
        }
        context.push('\n');
    }

    if let Some(doc) = &design_doc {
        context.push_str("## Lienzo de diseño (Figma de Theme Studio)\n");
        context.push_str(&format!("- Documento: {}\n", doc.name));
        context.push_str(&format!(
            "- Frames: {}\n",
            doc.frames
                .iter()
                .map(|frame| format!(
                    "{} [{}] {}x{} @ ({}, {}) fondo {}",
                    frame.name,
                    frame.kind,
                    frame.width,
                    frame.height,
                    frame.x,
                    frame.y,
                    frame.background
                ))
                .collect::<Vec<_>>()
                .join(" · ")
        ));
        context.push_str(&format!("- Capas totales: {}\n", doc.nodes.len()));
        if !doc.nodes.is_empty() {
            context.push_str("- Capas:\n");
            for node in doc.nodes.iter().take(MAX_CANVAS_NODES_IN_CONTEXT) {
                let content = node
                    .content
                    .as_deref()
                    .map(|value| format!(" — \"{}\"", truncate_text(value, 90)))
                    .unwrap_or_default();
                context.push_str(&format!(
                    "  - {} [{}] en frame {}: {}x{} @ ({}, {}){}{}\n",
                    node.name,
                    node.kind,
                    node.frame_id,
                    node.width,
                    node.height,
                    node.x,
                    node.y,
                    content,
                    node.background
                        .as_deref()
                        .map(|bg| format!(" fondo {bg}"))
                        .unwrap_or_default()
                ));
            }
        }
        context.push('\n');
    }

    context.push_str("## Movimiento (GSAP)\n");
    context.push_str("- Theme Studio usa **GSAP** (`gsap` 3.x) como librería de animación para la página y sus previews.\n");
    context.push_str("- Para animar la página usa timelines de GSAP (`gsap.timeline()`), `fromTo`/`to` con `stagger` moderado y easing `power2.out`/`power3.out`; evita animaciones gratuitas.\n");
    context.push_str("- Respeta siempre `prefers-reduced-motion: reduce` (sin traslaciones ni escalas; cambios instantáneos).\n");
    context.push_str("- En el preview del editor las secciones aparecen con fade + desplazamiento vertical corto; mantén ese lenguaje sobrio y editable.\n\n");

    context.push_str("## Reglas de trabajo\n");
    context.push_str("- Lee los archivos reales del tema antes de editar y conserva el formato, claves y schema esperados por la plataforma.\n");
    context.push_str(
        "- Usa los tokens/colores/tipografía de este proyecto; no introduzcas una paleta ajena.\n",
    );
    context.push_str("- No modifiques archivos fuera de la carpeta del tema.\n");
    context.push_str("- Si el contexto de la página cambió mientras trabajas, pide refrescar la sesión o vuelve a abrir la terminal.\n");
    context.push_str("- Responde e implementa en español, con cambios concretos y verificables.\n");

    Ok(context)
}

fn build_initial_prompt(context_path: &Path, theme_path: &str) -> String {
    format!(
        "Lee primero el archivo de contexto de la página `{}` y tómalo como base (plantilla activa, sección seleccionada, tokens, contexto visual del proyecto, lienzo y reglas de movimiento con GSAP). Trabaja únicamente dentro de `{}`. No pidas confirmar el contexto: úsalo directamente y espera mis indicaciones.",
        context_path.display(),
        theme_path
    )
}

fn build_agent_command(
    agent_id: &str,
    binary: &Path,
    project: &ProjectDto,
    context_path: &Path,
    initial_prompt: &str,
) -> Result<CommandBuilder, AppError> {
    let mut command = CommandBuilder::new(binary);
    command.cwd(&project.theme_path);
    for (key, _) in std::env::vars() {
        if design_agents::is_external_agent_host_env(&key) {
            command.env_remove(key);
        }
    }
    command.env("TERM", "xterm-256color");
    command.env("COLORTERM", "truecolor");
    command.env("THEME_STUDIO_CONTEXT_FILE", context_path);
    command.env("THEME_STUDIO_PROJECT_ID", &project.id);
    command.env("THEME_STUDIO_AGENT_ID", agent_id);
    match agent_id {
        "claude" => {
            command.arg("--append-system-prompt");
            command.arg(format!(
                "Antes de responder, lee y usa el contexto de página en {}. Es la fuente de verdad de este proyecto.",
                context_path.display()
            ));
            command.arg(initial_prompt);
        }
        "codex" => {
            command.arg(initial_prompt);
        }
        "opencode" => {
            command.arg("--prompt");
            command.arg(initial_prompt);
        }
        "antigravity" => {
            command.arg("--prompt-interactive");
            command.arg(initial_prompt);
        }
        _ => return Err(AppError::validation("Agente de terminal no soportado.")),
    }
    Ok(command)
}

fn write_context_file(
    root: &Path,
    project_id: &str,
    session_id: &str,
    context: &str,
) -> Result<PathBuf, AppError> {
    let dir = root.join("agent-context").join(project_id);
    fs::create_dir_all(&dir).map_err(|_| {
        AppError::terminal_failed("No se pudo crear la carpeta de contexto de la terminal.")
    })?;
    let path = dir.join(format!("{session_id}.md"));
    fs::write(&path, context).map_err(|_| {
        AppError::terminal_failed("No se pudo escribir el archivo de contexto de la página.")
    })?;
    Ok(path)
}

pub fn start_terminal(
    app: &AppHandle,
    db: &AppDatabase,
    manager: &TerminalManager,
    context_root: &Path,
    input: StartAgentTerminalInput,
) -> Result<AgentTerminalSessionDto, AppError> {
    let project = db
        .with_conn(|conn| projects_repo::find_by_id(conn, &input.project_id))?
        .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))?;
    let agent_id = input.agent_id.trim();
    if !design_agents::agent_id_valid(agent_id) {
        return Err(AppError::validation("Agente de terminal no soportado."));
    }
    let theme_dir = Path::new(&project.theme_path);
    if !theme_dir.is_dir() {
        return Err(AppError::not_a_directory(
            "La carpeta del tema del proyecto no existe o no es un directorio.",
        ));
    }
    let binary = design_agents::resolve_agent_binary_path(agent_id).ok_or_else(|| {
        AppError::validation(format!(
            "{} no está disponible. Instala su CLI o define la variable de entorno correspondiente.",
            design_agents::agent_display_name(agent_id)
        ))
    })?;
    let session_id = Uuid::new_v4().to_string();
    let context = build_page_context(db, &input)?;
    let context_path = write_context_file(context_root, &project.id, &session_id, &context)?;
    let initial_prompt = build_initial_prompt(&context_path, &project.theme_path);
    let command = build_agent_command(agent_id, &binary, &project, &context_path, &initial_prompt)?;

    let pty_system = native_pty_system();
    let pair = pty_system
        .openpty(PtySize {
            rows: 30,
            cols: 100,
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(|error| {
            AppError::terminal_failed(format!("No se pudo abrir la terminal PTY: {error}"))
        })?;
    let mut child = pair.slave.spawn_command(command).map_err(|error| {
        AppError::terminal_failed(format!(
            "No se pudo iniciar {}: {error}",
            design_agents::agent_display_name(agent_id)
        ))
    })?;
    drop(pair.slave);

    let mut reader = pair.master.try_clone_reader().map_err(|error| {
        AppError::terminal_failed(format!("No se pudo leer la terminal: {error}"))
    })?;
    let writer = pair.master.take_writer().map_err(|error| {
        AppError::terminal_failed(format!("No se pudo escribir en la terminal: {error}"))
    })?;
    let killer = child.clone_killer();
    thread::spawn(move || {
        let _ = child.wait();
    });

    let app_handle = app.clone();
    let session_for_reader = session_id.clone();
    thread::spawn(move || {
        let mut buffer = [0u8; 8192];
        loop {
            match reader.read(&mut buffer) {
                Ok(0) => {
                    let _ = app_handle.emit(
                        CONTEXT_EVENT_EXIT,
                        AgentTerminalExitEvent {
                            session_id: session_for_reader.clone(),
                            reason: "Proceso finalizado.".to_string(),
                        },
                    );
                    break;
                }
                Ok(read) => {
                    let data = String::from_utf8_lossy(&buffer[..read]).to_string();
                    let _ = app_handle.emit(
                        CONTEXT_EVENT_OUTPUT,
                        AgentTerminalOutputEvent {
                            session_id: session_for_reader.clone(),
                            data,
                        },
                    );
                }
                Err(_) => {
                    let _ = app_handle.emit(
                        CONTEXT_EVENT_EXIT,
                        AgentTerminalExitEvent {
                            session_id: session_for_reader.clone(),
                            reason: "La terminal se cerró.".to_string(),
                        },
                    );
                    break;
                }
            }
        }
    });

    manager.insert(
        session_id.clone(),
        TerminalSession {
            master: pair.master,
            writer,
            killer,
        },
    )?;

    Ok(AgentTerminalSessionDto {
        session_id,
        agent_id: agent_id.to_string(),
        agent_name: design_agents::agent_display_name(agent_id),
        project_id: project.id,
        context_path: context_path.to_string_lossy().to_string(),
        working_directory: project.theme_path,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::projects_repo::Platform;
    use crate::services::project_service::{self, CreateProjectInput};
    use tempfile::tempdir;

    fn write_file(root: &Path, relative: &str, content: &str) {
        let path = root.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
    }

    fn setup() -> (AppDatabase, String, tempfile::TempDir) {
        let dir = tempdir().unwrap();
        write_file(
            dir.path(),
            "layout/theme.liquid",
            "<html><body>{{ content }}</body></html>",
        );
        write_file(
            dir.path(),
            "sections/hero.liquid",
            "<section>Hero</section>{% schema %}{\"name\":\"Hero Banner\",\"settings\":[{\"type\":\"text\"}],\"blocks\":[{\"type\":\"slide\"}]}{% endschema %}",
        );
        write_file(
            dir.path(),
            "templates/index.json",
            r#"{"sections":{"hero":{"type":"hero"}},"order":["hero"]}"#,
        );
        write_file(
            dir.path(),
            "config/settings_schema.json",
            r#"[{"name":"theme_info","theme_name":"AKP Local","theme_version":"1.0.0","theme_author":"Codefy"}]"#,
        );
        let db = AppDatabase::open_in_memory().unwrap();
        let project = project_service::create_project(
            &db,
            CreateProjectInput {
                name: "Tienda contexto".into(),
                description: Some("Prueba".into()),
                platform: Platform::Shopify,
                theme_path: dir.path().to_string_lossy().to_string(),
            },
        )
        .unwrap();
        (db, project.id, dir)
    }

    #[test]
    fn builds_page_context_with_selected_section_tokens_canvas_and_gsap() {
        let (db, project_id, dir) = setup();
        let model = theme_model::load_theme_model(&db, &project_id).unwrap();
        let section = model.sections.first().cloned().unwrap();
        let input = StartAgentTerminalInput {
            project_id: project_id.clone(),
            agent_id: "claude".into(),
            template_id: Some("index".into()),
            section_id: Some(section.id.clone()),
            section_key: Some(section.section_key.clone()),
            section_label: Some(section.name.clone()),
            template_section_keys: vec![section.section_key.clone()],
            device: Some("desktop".into()),
            view_mode: Some("modelo".into()),
        };
        let context = build_page_context(&db, &input).unwrap();
        assert!(context.contains("Tienda contexto"));
        assert!(context.contains("Template activo: index"));
        assert!(context.contains(&section.name));
        assert!(context.contains("Tokens de diseño"));
        assert!(context.contains("GSAP"));
        assert!(context.contains("prefers-reduced-motion"));
        assert!(context.contains("Lienzo de diseño"));
        assert!(context.contains("No modifiques archivos fuera"));
        assert!(dir.path().is_dir());
    }

    #[test]
    fn writes_context_file_per_session_and_builds_agent_commands() {
        let (db, project_id, dir) = setup();
        let project = db
            .with_conn(|conn| projects_repo::find_by_id(conn, &project_id))
            .unwrap()
            .unwrap();
        let root = tempdir().unwrap();
        let context_path =
            write_context_file(root.path(), &project_id, "ses-1", "# contexto").unwrap();
        assert!(context_path.is_file());
        assert!(fs::read_to_string(&context_path)
            .unwrap()
            .contains("# contexto"));
        let prompt = build_initial_prompt(&context_path, &project.theme_path);
        assert!(prompt.contains("contexto de la página"));
        let binary = Path::new("/usr/bin/echo");
        for (agent, expected_flag) in [
            ("claude", "--append-system-prompt"),
            ("codex", "contexto de la página"),
            ("opencode", "--prompt"),
            ("antigravity", "--prompt-interactive"),
        ] {
            let command =
                build_agent_command(agent, binary, &project, &context_path, &prompt).unwrap();
            let line = command.as_unix_command_line().unwrap_or_default();
            assert!(line.contains(expected_flag), "agente {agent} linea: {line}");
            assert_eq!(
                command
                    .get_cwd()
                    .map(|cwd| cwd.to_string_lossy().to_string()),
                Some(project.theme_path.clone())
            );
            assert!(command
                .get_env("THEME_STUDIO_CONTEXT_FILE")
                .map(|value| value.to_string_lossy().contains("ses-1"))
                .unwrap_or(false));
        }
        assert!(dir.path().is_dir());
    }
}
