//! Orquestación multi-agente para diseño de páginas (estilo Orca, dentro de Theme Studio).
//!
//! Pipeline: Planner (coordinador) → especialistas en paralelo → síntesis del coordinador.
//! Cada agente recibe el contexto completo del proyecto, del lienzo y de la guía de diseño.

use std::collections::HashSet;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use chrono::{SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::db::design_agent_repo::{self, DesignAgentRunRecord};
use crate::db::projects_repo::{self, ProjectDto};
use crate::db::AppDatabase;
use crate::error::AppError;
use crate::services::design_context;
use crate::services::design_document::{
    self, validate_design_document, DesignDocumentDto, DesignFrameDto, DesignNodeDto,
};
use crate::services::theme_model;

const AGENT_TIMEOUT: Duration = Duration::from_secs(180);
const MAX_BRIEF_CHARS: usize = 6000;
const MAX_CONTEXT_DOCUMENT_CHARS: usize = 24_000;
const MAX_RESULT_CHARS: usize = 120_000;

const DESIGN_GUIDE: &str = r#"Eres parte de un equipo de diseño de producto y páginas e-commerce de alto nivel (estilo Figma/Webflow, benchmark Supiel). Tu criterio es propio, editorial y anti-slop.

Criterios obligatorios:
- Jerarquía visual clara, composición intencional, ritmo vertical y mucho aire; nada de layouts genéricos de plantilla.
- Anti-slop: evita gradientes morados genéricos, glassmorphism sin propósito, sombras excesivas, emojis decorativos, texto lorem ipsum, cards repetitivas sin jerarquía, badges porque sí, animaciones gratuitas.
- Tipografía: escala consistente, máx. 2 familias, contraste de tamaños, line-height cómodo, tracking adecuado.
- Color: paleta con roles (superficie, texto, primario, acento, estados), contraste WCAG AA mínimo.
- Responsive real: escritorio 1440 px y móvil 390 px; en móvil prioriza lo esencial, sin scroll horizontal, botones táctiles ≥44 px.
- Motion con propósito: GSAP es la librería de animación del proyecto para la página (timelines, stagger y easing sobrio); estados hover/press/focus, transiciones sutiles y respeta prefers-reduced-motion.
- Accesibilidad: contraste, foco visible, orden de tabulación, textos alternativos, etiquetas y estados de error.
- E-commerce/CRO: propuesta de valor clara above the fold, CTA visibles, prueba/confianza, reducción de fricción, contenido real en español (nunca lorem ipsum).
- Componentes reutilizables y tokens consistentes; no inventes colores/tamaños sin sistema.
- No ejecutes herramientas, comandos ni modifiques archivos: responde solo con tu análisis/propuesta en texto.
- No hagas preguntas ni pidas confirmaciones: asume supuestos razonables y entrega una propuesta completa y accionable.
- Sé conciso: prioriza decisiones concretas (medidas, colores, copy) sobre explicaciones largas."#;

const PLANNER_PROMPT: &str = r#"FASE 1 · PLANIFICACIÓN Y DIRECCIÓN CREATIVA
Eres el/la Director/a Creativo/a y Planner principal. Analiza el brief y el contexto del proyecto/lienzo. Entrega un plan de diseño accionable en español con:
1. Concepto y dirección de arte (personalidad, referencias de composición, atmósfera).
2. Arquitectura de la página para Escritorio (1440) y Móvil (390): orden de secciones, propósito de cada una, jerarquía y contenido.
3. Sistema visual: paleta con roles y hex, tipografía (familia/tamaños/pesos), spacing, radios, sombras, iconografía.
4. Componentes necesarios y sus propiedades/variantes/estados.
5. Criterios de movimiento e interacción.
6. Criterios de conversión (CRO), accesibilidad y responsive.
7. Criterios de aceptación y anti-slop (qué evitar).
No devuelvas el JSON final del documento en esta fase. No pidas confirmaciones: decide con el contexto disponible y entrega el plan completo."#;

const SPECIALIST_ROLES: [(&str, &str); 3] = [
    (
        "Diseñador/a de páginas y UX",
        "Desarrolla en detalle la estructura de página, grids, jerarquía, composición de cada sección, copy real en español y estados/interacciones para escritorio y móvil. Da medidas concretas (X/Y/ancho/alto) y contenido listo para usar.",
    ),
    (
        "Sistema de diseño y visual",
        "Define tokens y sistema visual aplicable al lienzo: paleta con roles/hex, escala tipográfica, spacing 8pt, radios, sombras, componentes UI y accesibilidad/contraste AA. Aterriza estilos concretos para las secciones propuestas.",
    ),
    (
        "Motion, CRO y crítica",
        "Aporta el sistema de movimiento (hover, press, focus, entrada, scroll, reduced-motion), optimización de conversión (confianza, prueba social, formularios/CTA), y una crítica directa anti-slop con correcciones concretas al plan.",
    ),
];

const SYNTHESIS_PROMPT: &str = r####"FASE FINAL · SÍNTESIS Y LIENZO APLICABLE
Eres el/la Coordinador/a de diseño. Integra el plan y las propuestas de los especialistas en una propuesta final coherente y ejecutable en Theme Studio.

Devuelve:
1. Una propuesta final en Markdown clara y breve (concepto, estructura, sistema visual, motion/CRO, accesibilidad).
2. Al final, EXACTAMENTE UN bloque de código ```json con un documento de diseño aplicable al lienzo, con este formato (camelCase y números reales):

{"type":"theme-studio-design-document","document":{"name":"Nombre del diseño","frames":[{"id":"frame-desktop","name":"Inicio — Escritorio","kind":"desktop","x":80,"y":80,"width":1440,"height":900,"background":"#ffffff"},{"id":"frame-mobile","name":"Inicio — Móvil","kind":"mobile","x":1640,"y":80,"width":390,"height":844,"background":"#f8fafc"}],"nodes":[{"id":"n1","frameId":"frame-desktop","kind":"text","name":"Título hero","x":120,"y":160,"width":620,"height":120,"content":"Título real en español","background":null,"color":"#0f172a","fontSize":56,"fontWeight":"700","textAlign":"left","radius":null,"borderColor":null,"borderWidth":null,"opacity":1,"imageUrl":null}]}}

Reglas del documento:
- Incluye al menos un frame desktop (1440×900) y uno mobile (390×844).
- kind de frame: desktop | mobile | custom. kind de capa: rect | text | button | image | container.
- Todas las capas deben referenciar un frameId existente y quedar dentro de los límites del frame (0 <= x, y; x+width <= frame.width; y+height <= frame.height).
- Usa capas suficientes para representar la página completa (mínimo 8-12 capas por frame) con contenido real, colores hex válidos, tamaños y jerarquía tipográfica; sin lorem ipsum.
- Sigue exactamente las claves del ejemplo (id, frameId, kind, name, x, y, width, height, content, background, color, fontSize, fontWeight, textAlign, radius, borderColor, borderWidth, opacity, imageUrl).
- No incluyas comentarios, texto adicional ni bloques ``` dentro del JSON.
- No hagas preguntas ni pidas confirmaciones. Tu respuesta debe terminar SIEMPRE con el bloque ```json; si falta, el lienzo no recibirá cambios.
- Mantén la propuesta en Markdown breve (máximo ~700 palabras) antes del bloque JSON para que la respuesta sea rápida."####;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DesignAgentDto {
    pub id: String,
    pub name: String,
    pub available: bool,
    pub model: Option<String>,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DesignAgentStageDto {
    pub role: String,
    pub agent: String,
    pub output: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DesignAgentRunDto {
    pub id: String,
    pub project_id: String,
    pub brief: String,
    pub coordinator: String,
    pub specialists: Vec<String>,
    pub status: String,
    pub result_markdown: Option<String>,
    pub document: Option<DesignDocumentDto>,
    pub stages: Vec<DesignAgentStageDto>,
    pub error: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunDesignOrchestrationInput {
    pub project_id: String,
    pub brief: String,
    pub coordinator: String,
    #[serde(default)]
    pub specialists: Vec<String>,
    #[serde(default)]
    pub parallel_specialists: bool,
}

pub trait DesignAgentRunner: Send + Sync {
    fn run(&self, agent_id: &str, prompt: &str) -> Result<String, AppError>;
}

fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

pub fn agent_id_valid(id: &str) -> bool {
    matches!(id, "claude" | "codex" | "opencode" | "antigravity")
}

fn agent_name(id: &str) -> &'static str {
    match id {
        "claude" => "Claude",
        "codex" => "ChatGPT (Codex)",
        "opencode" => "OpenCode Go",
        "antigravity" => "Antigravity",
        _ => "Agente",
    }
}

fn agent_description(id: &str) -> &'static str {
    match id {
        "claude" => "Planificación, criterio editorial y diseño de producto.",
        "codex" => "Diseño de páginas, componentes y detalle visual.",
        "opencode" => "Coordinación, sistema de diseño y propuestas rápidas.",
        "antigravity" => "Exploración visual, movimiento y revisión crítica.",
        _ => "",
    }
}

fn find_in_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}

fn resolve_agent_binary(
    agent_id: &str,
    find_on_path: impl Fn(&str) -> Option<PathBuf>,
) -> Option<PathBuf> {
    let env_key = match agent_id {
        "claude" => "THEME_STUDIO_CLAUDE_CLI",
        "codex" => "THEME_STUDIO_CODEX_CLI",
        "opencode" => "THEME_STUDIO_OPENCODE_CLI",
        "antigravity" => "THEME_STUDIO_ANTIGRAVITY_CLI",
        _ => return None,
    };
    if let Ok(raw) = std::env::var(env_key) {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            let path = PathBuf::from(trimmed);
            if path.is_file() {
                return Some(path);
            }
            if let Some(found) = find_on_path(trimmed) {
                return Some(found);
            }
        }
    }
    match agent_id {
        "claude" => find_on_path("claude"),
        "codex" => find_on_path("codex"),
        "opencode" => find_on_path("opencode"),
        "antigravity" => find_on_path("agy").or_else(|| find_on_path("antigravity")),
        _ => None,
    }
}

pub fn agent_descriptors_with_finder(
    find_on_path: impl Fn(&str) -> Option<PathBuf>,
) -> Vec<DesignAgentDto> {
    ["claude", "codex", "opencode", "antigravity"]
        .into_iter()
        .map(|id| DesignAgentDto {
            id: id.to_string(),
            name: agent_name(id).to_string(),
            available: resolve_agent_binary(id, &find_on_path).is_some(),
            model: (id == "opencode").then(|| "opencode-go/deepseek-v4.1-flash".to_string()),
            description: agent_description(id).to_string(),
        })
        .collect()
}

pub fn list_design_agents() -> Vec<DesignAgentDto> {
    agent_descriptors_with_finder(find_in_path)
}

pub fn resolve_agent_binary_path(agent_id: &str) -> Option<PathBuf> {
    resolve_agent_binary(agent_id, find_in_path)
}

pub fn agent_display_name(agent_id: &str) -> String {
    agent_name(agent_id).to_string()
}

fn read_tail(path: &Path) -> String {
    let Ok(content) = fs::read_to_string(path) else {
        return String::new();
    };
    let trimmed = content.trim();
    trimmed
        .chars()
        .rev()
        .take(600)
        .collect::<String>()
        .chars()
        .rev()
        .collect::<String>()
        .replace('\r', " ")
}

/// Variables de entorno de Orca u otros hosts de agentes que no deben filtrarse
/// a los CLIs hijos: Theme Studio los ejecuta como procesos locales propios.
pub fn is_external_agent_host_env(key: &str) -> bool {
    let upper = key.to_ascii_uppercase();
    upper.starts_with("ORCA_")
        || upper.starts_with("OPENCODE")
        || upper.starts_with("CLAUDE_CODE_")
        || upper.starts_with("CODEX_")
        || upper == "AI_AGENT"
        || upper == "OPENCODE"
}

fn isolated_agent_command(binary: &Path) -> Command {
    let mut command = Command::new(binary);
    for (key, _) in std::env::vars() {
        if is_external_agent_host_env(&key) {
            command.env_remove(key);
        }
    }
    command
}

pub struct SystemCliRunner;

impl DesignAgentRunner for SystemCliRunner {
    fn run(&self, agent_id: &str, prompt: &str) -> Result<String, AppError> {
        let binary = resolve_agent_binary(agent_id, find_in_path).ok_or_else(|| {
            AppError::validation(format!(
                "{} no está disponible. Instala su CLI o define la variable de entorno correspondiente.",
                agent_name(agent_id)
            ))
        })?;
        let temp_dir = std::env::temp_dir().join(format!("theme-studio-agent-{}", Uuid::new_v4()));
        fs::create_dir_all(&temp_dir).map_err(|_| {
            AppError::design_agent_failed("No se pudo crear el directorio temporal del agente.")
        })?;
        let stdout_path = temp_dir.join("stdout.txt");
        let stderr_path = temp_dir.join("stderr.txt");
        let stdout_file = File::create(&stdout_path).map_err(|_| {
            AppError::design_agent_failed("No se pudo preparar la salida del agente.")
        })?;
        let stderr_file = File::create(&stderr_path).map_err(|_| {
            AppError::design_agent_failed("No se pudo preparar la salida del agente.")
        })?;

        let mut command = isolated_agent_command(&binary);
        command
            .current_dir(&temp_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::from(stdout_file))
            .stderr(Stdio::from(stderr_file));
        let last_message_path = temp_dir.join("last-message.txt");
        match agent_id {
            "claude" => {
                command
                    .arg("-p")
                    .arg("--output-format")
                    .arg("text")
                    .arg("--no-session-persistence")
                    .arg(prompt);
            }
            "codex" => {
                command
                    .arg("exec")
                    .arg("--skip-git-repo-check")
                    .arg("--color")
                    .arg("never")
                    .arg("--sandbox")
                    .arg("read-only")
                    .arg("--output-last-message")
                    .arg(&last_message_path)
                    .arg(prompt);
            }
            "opencode" => {
                command
                    .arg("run")
                    .arg("--auto")
                    .arg("-m")
                    .arg("opencode-go/deepseek-v4.1-flash")
                    .arg(prompt);
            }
            "antigravity" => {
                command
                    .arg("--print")
                    .arg("--output-format")
                    .arg("text")
                    .arg(prompt);
            }
            _ => {
                let _ = fs::remove_dir_all(&temp_dir);
                return Err(AppError::validation("Agente de diseño no soportado."));
            }
        }

        let mut child = command.spawn().map_err(|error| {
            let _ = fs::remove_dir_all(&temp_dir);
            AppError::design_agent_failed(format!(
                "No se pudo iniciar {}: {error}",
                agent_name(agent_id)
            ))
        })?;
        let started = Instant::now();
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) => {
                    if started.elapsed() > AGENT_TIMEOUT {
                        let _ = child.kill();
                        let _ = child.wait();
                        let _ = fs::remove_dir_all(&temp_dir);
                        return Err(AppError::design_agent_failed(format!(
                            "{} excedió el tiempo máximo de respuesta.",
                            agent_name(agent_id)
                        )));
                    }
                    thread::sleep(Duration::from_millis(250));
                }
                Err(_) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = fs::remove_dir_all(&temp_dir);
                    return Err(AppError::design_agent_failed(format!(
                        "No se pudo leer el estado de {}.",
                        agent_name(agent_id)
                    )));
                }
            }
        };

        let stdout = fs::read_to_string(&stdout_path).unwrap_or_default();
        let stderr = read_tail(&stderr_path);
        let last_message = fs::read_to_string(&last_message_path).unwrap_or_default();
        let _ = fs::remove_dir_all(&temp_dir);

        if !status.success() {
            let detail = if !stderr.is_empty() {
                stderr
            } else {
                stdout.trim().to_string()
            };
            let detail: String = detail.chars().take(600).collect();
            return Err(AppError::design_agent_failed(format!(
                "{} terminó con error. {}",
                agent_name(agent_id),
                detail
            )));
        }
        let output = if agent_id == "codex" && !last_message.trim().is_empty() {
            last_message
        } else {
            stdout
        };
        let output = output.trim().to_string();
        if output.is_empty() {
            return Err(AppError::design_agent_failed(format!(
                "{} no devolvió contenido.",
                agent_name(agent_id)
            )));
        }
        Ok(output.chars().take(MAX_RESULT_CHARS).collect())
    }
}

fn load_project(db: &AppDatabase, project_id: &str) -> Result<ProjectDto, AppError> {
    db.with_conn(|conn| projects_repo::find_by_id(conn, project_id))?
        .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))
}

fn push_design_group(
    context: &mut String,
    label: &str,
    tokens: &[design_context::DesignContextTokenDto],
) {
    if tokens.is_empty() {
        return;
    }
    let rendered: Vec<String> = tokens
        .iter()
        .take(40)
        .map(|token| format!("{}={}", token.name, token.value))
        .collect();
    context.push_str(&format!("- {label}: {}\n", rendered.join(", ")));
}

fn build_shared_context(
    db: &AppDatabase,
    project: &ProjectDto,
    current_document: Option<&DesignDocumentDto>,
) -> String {
    let document = match design_document::load_design_document(db, &project.id) {
        Ok(doc) => Some(doc),
        Err(_) => current_document.cloned(),
    };
    let mut context = String::new();
    context.push_str("# CONTEXTO DEL PROYECTO\n");
    context.push_str(&format!(
        "- Proyecto: {}\n- Plataforma: {}\n- Carpeta del tema: {}\n- Nombre del diseño actual: {}\n",
        project.name,
        match project.platform {
            crate::db::projects_repo::Platform::Shopify => "Shopify",
            crate::db::projects_repo::Platform::Tiendanube => "Tiendanube",
        },
        project.theme_path,
        document.as_ref().map_or("(sin documento)", |d| d.name.as_str()),
    ));

    context.push_str("\n# CONTEXTO DE DISEÑO EXCLUSIVO DE ESTE PROYECTO\n");
    context.push_str("Usa como sistema base los colores, tipografía, bordes, espaciados y sombras de ESTE proyecto. No reutilices tokens visuales de otros proyectos ni inventes una paleta ajena; mantén consistencia con lo que ya está definido.\n");
    match design_context::get_project_design_context(db, &project.id) {
        Ok(design) => {
            context.push_str(&format!("- Fuente: {}\n", design.source));
            push_design_group(&mut context, "Colores globales", &design.colors);
            push_design_group(&mut context, "Tipografía", &design.typography);
            push_design_group(&mut context, "Bordes y radios", &design.borders);
            push_design_group(&mut context, "Espaciados", &design.spacing);
            push_design_group(&mut context, "Sombras", &design.shadows);
            push_design_group(&mut context, "Otros (layout/componentes)", &design.other);
            if let Some(notes) = design.notes {
                context.push_str(&format!("- Notas del proyecto: {notes}\n"));
            }
        }
        Err(error) => context.push_str(&format!(
            "(No se pudo cargar el contexto de diseño del proyecto: {error})\n"
        )),
    }

    if let Some(doc) = &document {
        context.push_str("\n# LIENZO ACTUAL (JSON)\n");
        let json = serde_json::to_string_pretty(doc).unwrap_or_default();
        if json.chars().count() > MAX_CONTEXT_DOCUMENT_CHARS {
            context.push_str(
                &json
                    .chars()
                    .take(MAX_CONTEXT_DOCUMENT_CHARS)
                    .collect::<String>(),
            );
            context.push_str("\n…(documento truncado)\n");
        } else {
            context.push_str(&json);
            context.push('\n');
        }
    }

    context.push_str("\n# MODELO DEL TEMA\n");
    match theme_model::load_theme_model(db, &project.id) {
        Ok(model) => {
            context.push_str(&format!(
                "- Páginas/templates: {}\n- Secciones: {}\n- Tokens: {}\n",
                model
                    .pages
                    .iter()
                    .map(|p| p.template_key.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
                model
                    .sections
                    .iter()
                    .map(|s| s.name.as_str())
                    .take(40)
                    .collect::<Vec<_>>()
                    .join(", "),
                model
                    .tokens
                    .iter()
                    .map(|t| format!("{}={}", t.name, t.value))
                    .collect::<Vec<_>>()
                    .join(", "),
            ));
            if let Some(section) = model.sections.first() {
                context.push_str(&format!(
                    "- Sección ejemplo: {} ({}) settings={:?}\n",
                    section.name, section.section_key, section.settings
                ));
            }
        }
        Err(error) => context.push_str(&format!(
            "(No se pudo cargar el modelo del tema: {error})\n"
        )),
    }
    context
}

fn build_prompt(guide_and_role: &str, context: &str, brief: &str, extra: Option<&str>) -> String {
    let mut prompt = String::new();
    prompt.push_str(guide_and_role);
    prompt.push_str("\n\n");
    prompt.push_str(context);
    prompt.push_str("\n# BRIEF DEL USUARIO\n");
    prompt.push_str(brief.trim());
    prompt.push('\n');
    if let Some(extra) = extra {
        prompt.push_str("\n# INSUMOS DE LA ORQUESTACIÓN\n");
        prompt.push_str(extra);
        prompt.push('\n');
    }
    prompt
}

fn extract_json_blocks(text: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut in_block = false;
    let mut current = String::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            if in_block {
                blocks.push(current.clone());
                in_block = false;
                current.clear();
            } else {
                in_block = true;
                current.clear();
            }
        } else if in_block {
            current.push_str(line);
            current.push('\n');
        }
    }
    if in_block && !current.trim().is_empty() {
        blocks.push(current);
    }
    blocks
}

fn balanced_json_at(chars: &[char], start: usize) -> Option<String> {
    let mut depth = 0i32;
    let mut in_string = false;
    let mut escaped = false;
    for (offset, &c) in chars[start..].iter().enumerate() {
        if in_string {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }
        match c {
            '"' => in_string = true,
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(chars[start..=start + offset].iter().collect());
                }
            }
            _ => {}
        }
    }
    None
}

/// Reúne bloques ```json y además cualquier objeto JSON con el marcador del
/// documento aunque el agente lo haya escrito sin cercas o rodeado de texto.
fn json_candidates(text: &str) -> Vec<String> {
    let mut candidates = extract_json_blocks(text);
    let chars: Vec<char> = text.chars().collect();
    let needle = "\"theme-studio-design-document\"";
    let mut search_from = 0usize;
    let mut marker_positions = Vec::new();
    while let Some(relative) = text[search_from..].find(needle) {
        let byte_pos = search_from + relative;
        marker_positions.push(text[..byte_pos].chars().count());
        search_from = byte_pos + needle.len();
        if marker_positions.len() >= 6 {
            break;
        }
    }
    for marker_idx in marker_positions {
        let mut tried = 0;
        for start in (0..marker_idx).rev() {
            if chars[start] != '{' {
                continue;
            }
            if let Some(candidate) = balanced_json_at(&chars, start) {
                candidates.push(candidate);
                tried += 1;
                if tried >= 16 {
                    break;
                }
            }
        }
    }
    candidates
}

fn map_get_any<'a>(map: &'a serde_json::Map<String, Value>, keys: &[&str]) -> Option<&'a Value> {
    keys.iter().find_map(|key| map.get(*key))
}

fn value_string(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(text) => {
            let trimmed = text.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_string())
        }
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

fn value_f64(value: Option<&Value>) -> Option<f64> {
    match value? {
        Value::Number(number) => number.as_f64(),
        Value::String(text) => text
            .trim()
            .trim_end_matches("px")
            .trim()
            .parse::<f64>()
            .ok(),
        _ => None,
    }
}

fn normalize_frame_kind(raw: Option<&str>, width: f64) -> String {
    match raw.unwrap_or("").trim().to_ascii_lowercase().as_str() {
        "desktop" | "escritorio" | "web" => "desktop",
        "mobile" | "movil" | "móvil" | "phone" => "mobile",
        "custom" => "custom",
        _ => {
            if width >= 700.0 {
                "desktop"
            } else {
                "mobile"
            }
        }
    }
    .to_string()
}

fn normalize_node_kind(raw: Option<&str>, has_content: bool) -> String {
    let lowered = raw.unwrap_or("").trim().to_ascii_lowercase();
    match lowered.as_str() {
        "text" | "heading" | "title" | "paragraph" | "label" | "copy" => "text",
        "button" | "cta" | "link" => "button",
        "image" | "img" | "photo" | "picture" => "image",
        "container" | "group" | "section" | "card" | "panel" | "frame" | "block" => "container",
        "rect" | "rectangle" | "shape" | "box" | "divider" | "background" => "rect",
        _ => {
            if has_content {
                "text"
            } else {
                "rect"
            }
        }
    }
    .to_string()
}

/// Acepta el documento con camelCase, snake_case o alias habituales que los
/// agentes suelen generar (frame_id, font_size, layer/layers, etc.).
fn normalize_design_document_value(value: &Value) -> Option<DesignDocumentDto> {
    let document = value.get("document").unwrap_or(value);
    let name =
        value_string(document.get("name")).unwrap_or_else(|| "Propuesta de diseño".to_string());
    let frames_raw = document
        .get("frames")
        .or_else(|| document.get("artboards"))?
        .as_array()?;
    let mut frames = Vec::new();
    for (index, raw) in frames_raw.iter().enumerate() {
        let map = raw.as_object()?;
        let width = value_f64(map_get_any(map, &["width", "w"]))
            .unwrap_or(1440.0)
            .max(1.0);
        let height = value_f64(map_get_any(map, &["height", "h"]))
            .unwrap_or(900.0)
            .max(1.0);
        let kind = normalize_frame_kind(value_str(map_get_any(map, &["kind", "type"])), width);
        let id = value_string(map_get_any(map, &["id", "frameId", "key"]))
            .unwrap_or_else(|| format!("frame-{}", index + 1));
        frames.push(DesignFrameDto {
            id,
            name: value_string(map.get("name")).unwrap_or_else(|| format!("Frame {}", index + 1)),
            kind,
            x: value_f64(map_get_any(map, &["x", "left"])).unwrap_or(80.0 + index as f64 * 1560.0),
            y: value_f64(map_get_any(map, &["y", "top"])).unwrap_or(80.0),
            width,
            height,
            background: value_string(map_get_any(
                map,
                &["background", "bg", "backgroundColor", "fill"],
            ))
            .unwrap_or_else(|| "#ffffff".to_string()),
        });
    }
    if frames.is_empty() {
        return None;
    }
    let default_frame_id = frames[0].id.clone();
    let nodes_raw = document
        .get("nodes")
        .or_else(|| document.get("layers"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut nodes = Vec::new();
    for (index, raw) in nodes_raw.iter().enumerate() {
        let Some(map) = raw.as_object() else {
            continue;
        };
        let content = value_string(map_get_any(map, &["content", "text", "label"]));
        let kind = normalize_node_kind(
            value_str(map_get_any(map, &["kind", "type"])),
            content.is_some(),
        );
        let frame_id = value_string(map_get_any(
            map,
            &["frameId", "frame_id", "frame", "parentId", "parent_id"],
        ))
        .unwrap_or_else(|| default_frame_id.clone());
        nodes.push(DesignNodeDto {
            id: value_string(map_get_any(map, &["id", "nodeId", "key"]))
                .unwrap_or_else(|| format!("n{}", index + 1)),
            frame_id,
            kind,
            name: value_string(map.get("name")).unwrap_or_else(|| format!("Capa {}", index + 1)),
            x: value_f64(map_get_any(map, &["x", "left"])).unwrap_or(0.0),
            y: value_f64(map_get_any(map, &["y", "top"])).unwrap_or(0.0),
            width: value_f64(map_get_any(map, &["width", "w"]))
                .unwrap_or(200.0)
                .max(1.0),
            height: value_f64(map_get_any(map, &["height", "h"]))
                .unwrap_or(60.0)
                .max(1.0),
            content,
            background: value_string(map_get_any(
                map,
                &["background", "bg", "backgroundColor", "fill"],
            )),
            color: value_string(map_get_any(
                map,
                &["color", "textColor", "foreground", "fg"],
            )),
            font_size: value_f64(map_get_any(map, &["fontSize", "font_size", "size"])),
            font_weight: value_string(map_get_any(map, &["fontWeight", "font_weight", "weight"])),
            text_align: value_string(map_get_any(map, &["textAlign", "text_align", "align"])),
            radius: value_f64(map_get_any(
                map,
                &["radius", "borderRadius", "border_radius", "cornerRadius"],
            )),
            border_color: value_string(map_get_any(
                map,
                &["borderColor", "border_color", "stroke"],
            )),
            border_width: value_f64(map_get_any(
                map,
                &["borderWidth", "border_width", "strokeWidth"],
            )),
            opacity: value_f64(map.get("opacity")),
            image_url: value_string(map_get_any(map, &["imageUrl", "image_url", "src", "image"])),
        });
    }
    Some(DesignDocumentDto {
        name,
        frames,
        nodes,
        updated_at: None,
    })
}

fn value_str(value: Option<&Value>) -> Option<&str> {
    value.and_then(Value::as_str)
}

pub fn extract_design_document(text: &str) -> Option<DesignDocumentDto> {
    for block in json_candidates(text) {
        let Ok(value) = serde_json::from_str::<Value>(&block) else {
            continue;
        };
        let type_ok = value
            .get("type")
            .and_then(Value::as_str)
            .map(|kind| {
                kind.to_ascii_lowercase()
                    .contains("theme-studio-design-document")
            })
            .unwrap_or(false);
        if !type_ok {
            continue;
        }
        let Some(document) = normalize_design_document_value(&value) else {
            continue;
        };
        if let Ok(valid) = validate_design_document(document) {
            return Some(valid);
        }
    }
    None
}

// ---------------------------------------------------------------------------
// Documento de respaldo determinista. Garantiza que el lienzo reciba una
// propuesta visible aunque el agente no devuelva el bloque JSON solicitado.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct FallbackPalette {
    background: String,
    surface: String,
    text: String,
    muted: String,
    primary: String,
    accent: String,
    radius: f64,
}

fn parse_hex_color(candidate: &str) -> Option<String> {
    let trimmed = candidate.trim();
    let hex = trimmed.strip_prefix('#')?;
    if !matches!(hex.len(), 3 | 6) || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    if hex.len() == 3 {
        let mut expanded = String::from("#");
        for c in hex.chars() {
            expanded.push(c);
            expanded.push(c);
        }
        Some(expanded.to_ascii_lowercase())
    } else {
        Some(format!("#{}", hex.to_ascii_lowercase()))
    }
}

fn hex_colors_in_text(text: &str) -> Vec<String> {
    let mut colors = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    let mut index = 0usize;
    while index < chars.len() {
        if chars[index] == '#' {
            let mut candidate = String::from("#");
            let mut next = index + 1;
            while next < chars.len() && chars[next].is_ascii_hexdigit() && candidate.len() < 7 {
                candidate.push(chars[next]);
                next += 1;
            }
            if let Some(color) = parse_hex_color(&candidate) {
                if !colors.contains(&color) {
                    colors.push(color);
                }
                index = next;
                continue;
            }
        }
        index += 1;
    }
    colors
}

fn hex_rgb(hex: &str) -> Option<(f64, f64, f64)> {
    let raw = hex.strip_prefix('#')?;
    if raw.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&raw[0..2], 16).ok()? as f64 / 255.0;
    let g = u8::from_str_radix(&raw[2..4], 16).ok()? as f64 / 255.0;
    let b = u8::from_str_radix(&raw[4..6], 16).ok()? as f64 / 255.0;
    Some((r, g, b))
}

fn luminance(hex: &str) -> f64 {
    match hex_rgb(hex) {
        Some((r, g, b)) => 0.299 * r + 0.587 * g + 0.114 * b,
        None => 0.5,
    }
}

fn saturation(hex: &str) -> f64 {
    match hex_rgb(hex) {
        Some((r, g, b)) => {
            let max = r.max(g).max(b);
            let min = r.min(g).min(b);
            if max <= 0.0 {
                0.0
            } else {
                (max - min) / max
            }
        }
        None => 0.0,
    }
}

fn contrast_text(background: &str) -> &'static str {
    if luminance(background) > 0.62 {
        "#0f172a"
    } else {
        "#ffffff"
    }
}

fn clean_markdown_value(raw: &str) -> String {
    let mut value = raw.trim().replace("**", "").replace("__", "");
    value = value
        .trim()
        .trim_matches('`')
        .trim_matches('"')
        .trim()
        .to_string();
    value = value.trim_start_matches(['-', '*', ' ']).trim().to_string();
    value = value.trim_end_matches('.').trim().to_string();
    value.chars().take(180).collect()
}

fn extract_labeled_value(text: &str, labels: &[&str]) -> Option<String> {
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.contains('|') {
            continue;
        }
        let lower = trimmed.to_lowercase();
        for label in labels {
            let label_lower = label.to_lowercase();
            let Some(position) = lower.find(&label_lower) else {
                continue;
            };
            let rest = &trimmed[position + label_lower.len()..];
            let Some(separator_index) = rest
                .char_indices()
                .find(|(_, c)| matches!(c, ':' | '：' | '—' | '–'))
                .map(|(i, _)| i)
            else {
                continue;
            };
            if separator_index > 10 {
                continue;
            }
            let skip = rest[separator_index..]
                .chars()
                .next()
                .map(char::len_utf8)
                .unwrap_or(0);
            let candidate = clean_markdown_value(&rest[separator_index + skip..]);
            let count = candidate.chars().count();
            if count >= 4 && count <= 150 {
                let looks_like_size = candidate
                    .split_whitespace()
                    .all(|part| part.ends_with("px") || part.chars().all(|c| c.is_ascii_digit()));
                if !looks_like_size {
                    return Some(candidate);
                }
            }
        }
    }
    None
}

fn extract_design_name(text: &str, project_name: &str) -> String {
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("# ") {
            let title = clean_markdown_value(rest);
            let lower = title.to_lowercase();
            if title.chars().count() >= 4
                && !lower.starts_with("fase")
                && !lower.contains("síntesis")
                && !lower.contains("sintesis")
            {
                return title.chars().take(80).collect();
            }
        }
    }
    format!("Propuesta · {project_name}")
}

fn build_fallback_palette(
    final_text: &str,
    context: Option<&design_context::DesignContextDto>,
) -> FallbackPalette {
    let text_colors = hex_colors_in_text(final_text);
    let mut context_colors = Vec::new();
    if let Some(ctx) = context {
        for token in &ctx.colors {
            if let Some(color) = parse_hex_color(&token.value) {
                if !context_colors.contains(&color) {
                    context_colors.push(color);
                }
            }
        }
    }
    let mut palette = FallbackPalette {
        background: "#ffffff".to_string(),
        surface: "#f8fafc".to_string(),
        text: "#0f172a".to_string(),
        muted: "#475569".to_string(),
        primary: "#2563eb".to_string(),
        accent: "#f59e0b".to_string(),
        radius: 12.0,
    };
    let dark = text_colors
        .iter()
        .find(|color| luminance(color) < 0.22)
        .cloned();
    if let Some(dark_background) = dark {
        palette.background = dark_background.clone();
        palette.text = text_colors
            .iter()
            .find(|color| luminance(color) > 0.85)
            .cloned()
            .unwrap_or_else(|| "#ffffff".to_string());
        palette.muted = if luminance(&palette.text) > 0.8 {
            "#cbd5e1".to_string()
        } else {
            "#475569".to_string()
        };
        palette.surface = text_colors
            .iter()
            .find(|color| {
                let lum = luminance(color);
                lum > luminance(&dark_background) + 0.02 && lum < 0.42 && saturation(color) < 0.38
            })
            .cloned()
            .unwrap_or_else(|| "#1e293b".to_string());
    } else {
        if let Some(light_background) = text_colors
            .iter()
            .find(|color| luminance(color) > 0.88)
            .cloned()
        {
            palette.background = light_background;
        }
        if let Some(dark_text) = text_colors
            .iter()
            .find(|color| luminance(color) < 0.3)
            .cloned()
        {
            palette.text = dark_text;
        }
    }
    let mut primary = None;
    for color in &text_colors {
        if color == &palette.background || color == &palette.text {
            continue;
        }
        let lum = luminance(color);
        if saturation(color) > 0.35 && lum > 0.15 && lum < 0.78 {
            primary = Some(color.clone());
            break;
        }
    }
    if let Some(color) = primary {
        palette.primary = color;
    }
    let mut accent = None;
    for color in &text_colors {
        if color == &palette.background || color == &palette.text || color == &palette.primary {
            continue;
        }
        let lum = luminance(color);
        if saturation(color) > 0.35 && lum > 0.25 && lum < 0.85 {
            accent = Some(color.clone());
            break;
        }
    }
    if let Some(color) = accent {
        palette.accent = color;
    }
    if palette.primary == "#2563eb" {
        if let Some(color) = context_colors
            .iter()
            .find(|color| color.as_str() != palette.background && color.as_str() != palette.text)
        {
            palette.primary = color.clone();
        }
    }
    if let Some(ctx) = context {
        for token in &ctx.borders {
            let lower = token.name.to_ascii_lowercase();
            if lower.contains("radius") || lower.contains("button") {
                if let Ok(parsed) = token
                    .value
                    .trim()
                    .trim_end_matches("px")
                    .trim()
                    .parse::<f64>()
                {
                    if parsed > 0.0 && parsed <= 40.0 {
                        palette.radius = parsed;
                        break;
                    }
                }
            }
        }
    }
    palette
}

fn base_node(
    id: &str,
    frame_id: &str,
    kind: &str,
    name: &str,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> DesignNodeDto {
    DesignNodeDto {
        id: id.to_string(),
        frame_id: frame_id.to_string(),
        kind: kind.to_string(),
        name: name.to_string(),
        x,
        y,
        width,
        height,
        content: None,
        background: None,
        color: None,
        font_size: None,
        font_weight: None,
        text_align: None,
        radius: None,
        border_color: None,
        border_width: None,
        opacity: Some(1.0),
        image_url: None,
    }
}

fn build_fallback_document(
    project: &ProjectDto,
    brief: &str,
    final_text: &str,
    context: Option<&design_context::DesignContextDto>,
) -> DesignDocumentDto {
    let palette = build_fallback_palette(final_text, context);
    let name = extract_design_name(final_text, &project.name);
    let hero_title = extract_labeled_value(
        final_text,
        &[
            "H1",
            "Titular",
            "Título principal",
            "Titulo principal",
            "Headline",
        ],
    )
    .unwrap_or_else(|| format!("Diseño principal de {}", project.name));
    let subtitle = extract_labeled_value(
        final_text,
        &["Subtítulo", "Subtitulo", "Bajada", "Subheading"],
    )
    .unwrap_or_else(|| {
        let trimmed = brief.trim();
        if trimmed.is_empty() {
            "Propuesta visual alineada con la paleta, tipografía y componentes actuales del tema."
                .to_string()
        } else {
            trimmed.chars().take(140).collect()
        }
    });
    let cta_primary = extract_labeled_value(
        final_text,
        &[
            "CTA primario",
            "CTA principal",
            "Botón primario",
            "Boton primario",
        ],
    )
    .unwrap_or_else(|| "Ver catálogo".to_string());
    let cta_secondary = extract_labeled_value(
        final_text,
        &["CTA secundario", "Botón secundario", "Boton secundario"],
    )
    .unwrap_or_else(|| "Conocer más".to_string());

    let frames = vec![
        DesignFrameDto {
            id: "frame-desktop".to_string(),
            name: "Inicio — Escritorio".to_string(),
            kind: "desktop".to_string(),
            x: 80.0,
            y: 80.0,
            width: 1440.0,
            height: 900.0,
            background: palette.background.clone(),
        },
        DesignFrameDto {
            id: "frame-mobile".to_string(),
            name: "Inicio — Móvil".to_string(),
            kind: "mobile".to_string(),
            x: 1640.0,
            y: 80.0,
            width: 390.0,
            height: 844.0,
            background: palette.background.clone(),
        },
    ];

    let mut nodes = Vec::new();
    let primary_text = contrast_text(&palette.primary);

    // Escritorio
    let mut nav = base_node(
        "d1",
        "frame-desktop",
        "rect",
        "Navegación",
        0.0,
        0.0,
        1440.0,
        80.0,
    );
    nav.background = Some(palette.surface.clone());
    nodes.push(nav);
    let mut brand = base_node(
        "d2",
        "frame-desktop",
        "text",
        "Marca",
        80.0,
        24.0,
        260.0,
        34.0,
    );
    brand.content = Some(project.name.clone());
    brand.color = Some(palette.text.clone());
    brand.font_size = Some(22.0);
    brand.font_weight = Some("700".to_string());
    brand.text_align = Some("left".to_string());
    nodes.push(brand);
    let mut nav_links = base_node(
        "d3",
        "frame-desktop",
        "text",
        "Navegación principal",
        760.0,
        28.0,
        600.0,
        28.0,
    );
    nav_links.content = Some("Catálogo   ·   Mayoreo   ·   Contacto".to_string());
    nav_links.color = Some(palette.muted.clone());
    nav_links.font_size = Some(14.0);
    nav_links.font_weight = Some("500".to_string());
    nav_links.text_align = Some("right".to_string());
    nodes.push(nav_links);
    let mut hero = base_node(
        "d4",
        "frame-desktop",
        "container",
        "Hero",
        0.0,
        80.0,
        1440.0,
        740.0,
    );
    hero.background = Some(palette.background.clone());
    nodes.push(hero);
    let mut eyebrow = base_node(
        "d5",
        "frame-desktop",
        "text",
        "Eyebrow",
        80.0,
        170.0,
        360.0,
        24.0,
    );
    eyebrow.content = Some("PROPUESTA DE DISEÑO".to_string());
    eyebrow.color = Some(palette.primary.clone());
    eyebrow.font_size = Some(13.0);
    eyebrow.font_weight = Some("700".to_string());
    eyebrow.text_align = Some("left".to_string());
    nodes.push(eyebrow);
    let mut title = base_node(
        "d6",
        "frame-desktop",
        "text",
        "Título principal",
        80.0,
        210.0,
        640.0,
        200.0,
    );
    title.content = Some(hero_title.clone());
    title.color = Some(palette.text.clone());
    title.font_size = Some(54.0);
    title.font_weight = Some("700".to_string());
    title.text_align = Some("left".to_string());
    nodes.push(title);
    let mut description = base_node(
        "d7",
        "frame-desktop",
        "text",
        "Subtítulo",
        80.0,
        430.0,
        600.0,
        96.0,
    );
    description.content = Some(subtitle.clone());
    description.color = Some(palette.muted.clone());
    description.font_size = Some(18.0);
    description.font_weight = Some("400".to_string());
    description.text_align = Some("left".to_string());
    nodes.push(description);
    let mut cta = base_node(
        "d8",
        "frame-desktop",
        "button",
        "CTA principal",
        80.0,
        560.0,
        210.0,
        56.0,
    );
    cta.content = Some(cta_primary.clone());
    cta.background = Some(palette.primary.clone());
    cta.color = Some(primary_text.to_string());
    cta.font_size = Some(15.0);
    cta.font_weight = Some("600".to_string());
    cta.text_align = Some("center".to_string());
    cta.radius = Some(palette.radius.min(28.0));
    nodes.push(cta);
    let mut cta_alt = base_node(
        "d9",
        "frame-desktop",
        "button",
        "CTA secundario",
        310.0,
        560.0,
        210.0,
        56.0,
    );
    cta_alt.content = Some(cta_secondary.clone());
    cta_alt.background = Some(palette.surface.clone());
    cta_alt.color = Some(palette.text.clone());
    cta_alt.font_size = Some(15.0);
    cta_alt.font_weight = Some("600".to_string());
    cta_alt.text_align = Some("center".to_string());
    cta_alt.radius = Some(palette.radius.min(28.0));
    cta_alt.border_color = Some(palette.primary.clone());
    cta_alt.border_width = Some(1.0);
    nodes.push(cta_alt);
    let mut media = base_node(
        "d10",
        "frame-desktop",
        "image",
        "Imagen principal",
        800.0,
        150.0,
        560.0,
        580.0,
    );
    media.background = Some(palette.surface.clone());
    media.color = Some(palette.muted.clone());
    media.font_size = Some(16.0);
    media.radius = Some(16.0);
    nodes.push(media);
    let mut trust_bar = base_node(
        "d11",
        "frame-desktop",
        "rect",
        "Franja de confianza",
        0.0,
        820.0,
        1440.0,
        80.0,
    );
    trust_bar.background = Some(palette.surface.clone());
    nodes.push(trust_bar);
    let mut trust = base_node(
        "d12",
        "frame-desktop",
        "text",
        "Prueba y confianza",
        80.0,
        842.0,
        1280.0,
        32.0,
    );
    trust.content = Some("Envío seguro   ·   Garantía   ·   Atención personalizada".to_string());
    trust.color = Some(palette.muted.clone());
    trust.font_size = Some(14.0);
    trust.font_weight = Some("500".to_string());
    trust.text_align = Some("center".to_string());
    nodes.push(trust);

    // Móvil
    let mut m_nav = base_node(
        "m1",
        "frame-mobile",
        "rect",
        "Navegación",
        0.0,
        0.0,
        390.0,
        56.0,
    );
    m_nav.background = Some(palette.surface.clone());
    nodes.push(m_nav);
    let mut m_brand = base_node(
        "m2",
        "frame-mobile",
        "text",
        "Marca",
        20.0,
        14.0,
        220.0,
        28.0,
    );
    m_brand.content = Some(project.name.clone());
    m_brand.color = Some(palette.text.clone());
    m_brand.font_size = Some(18.0);
    m_brand.font_weight = Some("700".to_string());
    m_brand.text_align = Some("left".to_string());
    nodes.push(m_brand);
    let mut m_media = base_node(
        "m3",
        "frame-mobile",
        "image",
        "Imagen principal",
        20.0,
        72.0,
        350.0,
        230.0,
    );
    m_media.background = Some(palette.surface.clone());
    m_media.color = Some(palette.muted.clone());
    m_media.font_size = Some(14.0);
    m_media.radius = Some(12.0);
    nodes.push(m_media);
    let mut m_eyebrow = base_node(
        "m4",
        "frame-mobile",
        "text",
        "Eyebrow",
        20.0,
        322.0,
        350.0,
        20.0,
    );
    m_eyebrow.content = Some("PROPUESTA DE DISEÑO".to_string());
    m_eyebrow.color = Some(palette.primary.clone());
    m_eyebrow.font_size = Some(12.0);
    m_eyebrow.font_weight = Some("700".to_string());
    m_eyebrow.text_align = Some("left".to_string());
    nodes.push(m_eyebrow);
    let mut m_title = base_node(
        "m5",
        "frame-mobile",
        "text",
        "Título principal",
        20.0,
        348.0,
        350.0,
        136.0,
    );
    m_title.content = Some(hero_title);
    m_title.color = Some(palette.text.clone());
    m_title.font_size = Some(32.0);
    m_title.font_weight = Some("700".to_string());
    m_title.text_align = Some("left".to_string());
    nodes.push(m_title);
    let mut m_subtitle = base_node(
        "m6",
        "frame-mobile",
        "text",
        "Subtítulo",
        20.0,
        492.0,
        350.0,
        64.0,
    );
    m_subtitle.content = Some(subtitle);
    m_subtitle.color = Some(palette.muted.clone());
    m_subtitle.font_size = Some(15.0);
    m_subtitle.font_weight = Some("400".to_string());
    m_subtitle.text_align = Some("left".to_string());
    nodes.push(m_subtitle);
    let mut m_cta = base_node(
        "m7",
        "frame-mobile",
        "button",
        "CTA principal",
        20.0,
        566.0,
        350.0,
        52.0,
    );
    m_cta.content = Some(cta_primary);
    m_cta.background = Some(palette.primary.clone());
    m_cta.color = Some(primary_text.to_string());
    m_cta.font_size = Some(15.0);
    m_cta.font_weight = Some("600".to_string());
    m_cta.text_align = Some("center".to_string());
    m_cta.radius = Some(palette.radius.min(26.0));
    nodes.push(m_cta);
    let mut m_cta_alt = base_node(
        "m8",
        "frame-mobile",
        "button",
        "CTA secundario",
        20.0,
        630.0,
        350.0,
        48.0,
    );
    m_cta_alt.content = Some(cta_secondary);
    m_cta_alt.background = Some(palette.surface.clone());
    m_cta_alt.color = Some(palette.text.clone());
    m_cta_alt.font_size = Some(14.0);
    m_cta_alt.font_weight = Some("600".to_string());
    m_cta_alt.text_align = Some("center".to_string());
    m_cta_alt.radius = Some(palette.radius.min(24.0));
    m_cta_alt.border_color = Some(palette.primary.clone());
    m_cta_alt.border_width = Some(1.0);
    nodes.push(m_cta_alt);
    let mut m_trust_bar = base_node(
        "m9",
        "frame-mobile",
        "rect",
        "Franja de confianza",
        0.0,
        760.0,
        390.0,
        84.0,
    );
    m_trust_bar.background = Some(palette.surface.clone());
    nodes.push(m_trust_bar);
    let mut m_trust = base_node(
        "m10",
        "frame-mobile",
        "text",
        "Prueba y confianza",
        20.0,
        782.0,
        350.0,
        40.0,
    );
    m_trust.content = Some("Envío seguro · Garantía · Atención personalizada".to_string());
    m_trust.color = Some(palette.muted.clone());
    m_trust.font_size = Some(12.0);
    m_trust.font_weight = Some("500".to_string());
    m_trust.text_align = Some("center".to_string());
    nodes.push(m_trust);

    DesignDocumentDto {
        name,
        frames,
        nodes,
        updated_at: None,
    }
}

fn run_record_to_dto(record: &DesignAgentRunRecord) -> DesignAgentRunDto {
    let specialists: Vec<String> =
        serde_json::from_str(&record.specialists_json).unwrap_or_default();
    let stages: Vec<DesignAgentStageDto> =
        serde_json::from_str(&record.stages_json).unwrap_or_default();
    let document: Option<DesignDocumentDto> = record
        .document_json
        .as_deref()
        .and_then(|raw| serde_json::from_str(raw).ok());
    DesignAgentRunDto {
        id: record.id.clone(),
        project_id: record.project_id.clone(),
        brief: record.brief.clone(),
        coordinator: record.coordinator.clone(),
        specialists,
        status: record.status.clone(),
        result_markdown: record.result_markdown.clone(),
        document,
        stages,
        error: record.error.clone(),
        created_at: record.created_at.clone(),
        updated_at: record.updated_at.clone(),
    }
}

#[allow(clippy::too_many_arguments)]
fn persist_run(
    db: &AppDatabase,
    project_id: &str,
    brief: &str,
    coordinator: &str,
    specialists: &[String],
    status: &str,
    result_markdown: Option<&str>,
    document: Option<&DesignDocumentDto>,
    stages: &[DesignAgentStageDto],
    error: Option<&str>,
    created_at: &str,
) -> Result<DesignAgentRunDto, AppError> {
    let now = now_iso();
    let record = DesignAgentRunRecord {
        id: Uuid::new_v4().to_string(),
        project_id: project_id.to_string(),
        brief: brief.to_string(),
        coordinator: coordinator.to_string(),
        specialists_json: serde_json::to_string(specialists).unwrap_or_else(|_| "[]".to_string()),
        status: status.to_string(),
        result_markdown: result_markdown.map(str::to_string),
        document_json: document.and_then(|d| serde_json::to_string(d).ok()),
        stages_json: serde_json::to_string(stages).unwrap_or_else(|_| "[]".to_string()),
        error: error.map(str::to_string),
        created_at: created_at.to_string(),
        updated_at: now,
    };
    db.with_conn(|conn| design_agent_repo::insert_run(conn, &record))?;
    Ok(run_record_to_dto(&record))
}

pub fn run_design_orchestration(
    db: &AppDatabase,
    input: RunDesignOrchestrationInput,
) -> Result<DesignAgentRunDto, AppError> {
    run_design_orchestration_with_runner(db, &SystemCliRunner, input)
}

pub fn run_design_orchestration_with_runner(
    db: &AppDatabase,
    runner: &(dyn DesignAgentRunner + Sync),
    input: RunDesignOrchestrationInput,
) -> Result<DesignAgentRunDto, AppError> {
    let project = load_project(db, &input.project_id)?;
    let brief = input.brief.trim();
    if brief.is_empty() {
        return Err(AppError::validation("El brief de diseño es obligatorio."));
    }
    if brief.chars().count() > MAX_BRIEF_CHARS {
        return Err(AppError::validation(
            "El brief de diseño es demasiado largo.",
        ));
    }
    let coordinator = input.coordinator.trim();
    if !agent_id_valid(coordinator) {
        return Err(AppError::validation("Agente coordinador no soportado."));
    }
    let mut specialists = Vec::new();
    let mut seen = HashSet::new();
    for id in input.specialists {
        let id = id.trim().to_string();
        if !agent_id_valid(&id) {
            return Err(AppError::validation(format!(
                "Agente especialista no soportado: {id}"
            )));
        }
        if id == coordinator || !seen.insert(id.clone()) {
            continue;
        }
        specialists.push(id);
        if specialists.len() >= 3 {
            break;
        }
    }
    let created_at = now_iso();
    let context = build_shared_context(db, &project, None);
    let mut stages: Vec<DesignAgentStageDto> = Vec::new();

    let planner_prompt = build_prompt(
        &format!("{DESIGN_GUIDE}\n\n{PLANNER_PROMPT}"),
        &context,
        brief,
        None,
    );
    let plan = match runner.run(coordinator, &planner_prompt) {
        Ok(output) => {
            stages.push(DesignAgentStageDto {
                role: "Plan y dirección creativa".to_string(),
                agent: coordinator.to_string(),
                output: Some(output.clone()),
                error: None,
            });
            output
        }
        Err(error) => {
            let message = error.to_string();
            stages.push(DesignAgentStageDto {
                role: "Plan y dirección creativa".to_string(),
                agent: coordinator.to_string(),
                output: None,
                error: Some(message.clone()),
            });
            let _ = persist_run(
                db,
                &project.id,
                brief,
                coordinator,
                &specialists,
                "failed",
                None,
                None,
                &stages,
                Some(&message),
                &created_at,
            );
            return Err(AppError::design_agent_failed(format!(
                "El coordinador no pudo planificar: {message}"
            )));
        }
    };

    let specialist_outputs: Vec<DesignAgentStageDto> = if input.parallel_specialists {
        thread::scope(|scope| {
            let handles: Vec<_> = specialists
                .iter()
                .enumerate()
                .map(|(index, agent)| {
                    let (role, instructions) = SPECIALIST_ROLES[index % SPECIALIST_ROLES.len()];
                    let prompt = build_prompt(
                        &format!("{DESIGN_GUIDE}\n\nROL ESPECIALISTA: {role}\n{instructions}"),
                        &context,
                        brief,
                        Some(&format!("## PLAN DEL COORDINADOR\n{plan}")),
                    );
                    let agent = agent.clone();
                    scope.spawn(move || {
                        let role_label = role.to_string();
                        match runner.run(&agent, &prompt) {
                            Ok(output) => DesignAgentStageDto {
                                role: role_label,
                                agent,
                                output: Some(output),
                                error: None,
                            },
                            Err(error) => DesignAgentStageDto {
                                role: role_label,
                                agent,
                                output: None,
                                error: Some(error.to_string()),
                            },
                        }
                    })
                })
                .collect();
            handles
                .into_iter()
                .filter_map(|handle| handle.join().ok())
                .collect()
        })
    } else {
        specialists
            .iter()
            .enumerate()
            .map(|(index, agent)| {
                let (role, instructions) = SPECIALIST_ROLES[index % SPECIALIST_ROLES.len()];
                let prompt = build_prompt(
                    &format!("{DESIGN_GUIDE}\n\nROL ESPECIALISTA: {role}\n{instructions}"),
                    &context,
                    brief,
                    Some(&format!("## PLAN DEL COORDINADOR\n{plan}")),
                );
                let role_label = role.to_string();
                let agent = agent.clone();
                match runner.run(&agent, &prompt) {
                    Ok(output) => DesignAgentStageDto {
                        role: role_label,
                        agent,
                        output: Some(output),
                        error: None,
                    },
                    Err(error) => DesignAgentStageDto {
                        role: role_label,
                        agent,
                        output: None,
                        error: Some(error.to_string()),
                    },
                }
            })
            .collect()
    };
    stages.extend(specialist_outputs.iter().cloned());

    let mut synthesis_input = format!("## PLAN DEL COORDINADOR\n{plan}\n");
    for stage in &specialist_outputs {
        synthesis_input.push_str(&format!("\n## {} ({})\n", stage.role, stage.agent));
        if let Some(output) = &stage.output {
            synthesis_input.push_str(output);
            synthesis_input.push('\n');
        } else if let Some(error) = &stage.error {
            synthesis_input.push_str(&format!("[Error del especialista: {error}]\n"));
        }
    }
    let synthesis_prompt = build_prompt(
        &format!("{DESIGN_GUIDE}\n\n{SYNTHESIS_PROMPT}"),
        &context,
        brief,
        Some(&synthesis_input),
    );
    let final_text = match runner.run(coordinator, &synthesis_prompt) {
        Ok(output) => {
            stages.push(DesignAgentStageDto {
                role: "Síntesis y documento aplicable".to_string(),
                agent: coordinator.to_string(),
                output: Some(output.clone()),
                error: None,
            });
            output
        }
        Err(error) => {
            let message = error.to_string();
            stages.push(DesignAgentStageDto {
                role: "Síntesis y documento aplicable".to_string(),
                agent: coordinator.to_string(),
                output: None,
                error: Some(message.clone()),
            });
            let _ = persist_run(
                db,
                &project.id,
                brief,
                coordinator,
                &specialists,
                "failed",
                None,
                None,
                &stages,
                Some(&message),
                &created_at,
            );
            return Err(AppError::design_agent_failed(format!(
                "El coordinador no pudo sintetizar la propuesta: {message}"
            )));
        }
    };

    let document = extract_design_document(&final_text).or_else(|| {
        let context = design_context::get_project_design_context(db, &project.id).ok();
        Some(build_fallback_document(
            &project,
            brief,
            &final_text,
            context.as_ref(),
        ))
    });
    let had_specialist_error = specialist_outputs.iter().any(|stage| stage.error.is_some());
    let status = if had_specialist_error {
        "partial"
    } else {
        "succeeded"
    };
    persist_run(
        db,
        &project.id,
        brief,
        coordinator,
        &specialists,
        status,
        Some(&final_text),
        document.as_ref(),
        &stages,
        None,
        &created_at,
    )
}

pub fn list_design_agent_runs(
    db: &AppDatabase,
    project_id: &str,
) -> Result<Vec<DesignAgentRunDto>, AppError> {
    load_project(db, project_id)?;
    let records = db.with_conn(|conn| design_agent_repo::list_runs(conn, project_id, 20))?;
    Ok(records.iter().map(run_record_to_dto).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::projects_repo::Platform;
    use crate::services::project_service::{self, CreateProjectInput};
    use std::sync::{Arc, Mutex};
    use tempfile::tempdir;

    struct FakeRunner {
        prompts: Arc<Mutex<Vec<String>>>,
    }

    impl DesignAgentRunner for FakeRunner {
        fn run(&self, _agent_id: &str, prompt: &str) -> Result<String, AppError> {
            self.prompts.lock().unwrap().push(prompt.to_string());
            if prompt.contains("FASE 1") {
                return Ok("Plan creativo de prueba".to_string());
            }
            if prompt.contains("FASE FINAL") {
                return Ok(r####"
Propuesta final de prueba.

```json
{"type":"theme-studio-design-document","document":{"name":"Home agentes","frames":[{"id":"d","name":"Inicio — Escritorio","kind":"desktop","x":80,"y":80,"width":1440,"height":900,"background":"#ffffff"},{"id":"m","name":"Inicio — Móvil","kind":"mobile","x":1640,"y":80,"width":390,"height":844,"background":"#f8fafc"}],"nodes":[{"id":"n1","frameId":"d","kind":"text","name":"Hero","x":100,"y":100,"width":500,"height":80,"content":"Bienvenido","color":"#0f172a","fontSize":48,"fontWeight":"700","textAlign":"left","opacity":1},{"id":"n2","frameId":"m","kind":"button","name":"CTA","x":32,"y":300,"width":200,"height":48,"content":"Comprar","background":"#2563eb","color":"#ffffff","fontSize":14,"fontWeight":"600","textAlign":"center","radius":10,"opacity":1}]}}
```
"####.to_string());
            }
            Ok("Aporte del especialista".to_string())
        }
    }

    fn setup() -> (AppDatabase, String, tempfile::TempDir) {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("index.html"), "").unwrap();
        let db = AppDatabase::open_in_memory().unwrap();
        let p = project_service::create_project(
            &db,
            CreateProjectInput {
                name: "Tema".into(),
                description: None,
                platform: Platform::Shopify,
                theme_path: dir.path().to_string_lossy().to_string(),
            },
        )
        .unwrap();
        (db, p.id, dir)
    }

    #[test]
    fn extracts_and_validates_design_document_from_markdown() {
        let text = r####"Texto
```json
{"type":"theme-studio-design-document","document":{"name":"Demo","frames":[{"id":"f","name":"D","kind":"desktop","x":0,"y":0,"width":1440,"height":900,"background":"#fff"}],"nodes":[]}}
```"####;
        let doc = extract_design_document(text).unwrap();
        assert_eq!(doc.name, "Demo");
        assert_eq!(doc.frames.len(), 1);
        assert!(extract_design_document("sin json").is_none());
    }

    struct NoJsonRunner;

    impl DesignAgentRunner for NoJsonRunner {
        fn run(&self, _agent_id: &str, prompt: &str) -> Result<String, AppError> {
            if prompt.contains("FASE FINAL") {
                return Ok(r####"# Propuesta de banner
- **H1**: Equipo y formación para tu consulta
- **Subtítulo**: Envío a todo México en 2 a 5 días hábiles.
- **CTA primario**: Ver catálogo
Usa fondo #101827, texto #ffffff y acento #df2f2f con radio 16px."####
                    .to_string());
            }
            Ok("Plan sin JSON".to_string())
        }
    }

    #[test]
    fn extracts_json_without_fences_and_snake_case_aliases() {
        let text = r####"Propuesta:
{"type":"theme-studio-design-document","document":{"name":"Sin cercas","frames":[{"id":"d","name":"Desktop","kind":"desktop","x":0,"y":0,"width":1440,"height":900,"background":"#ffffff"}],"nodes":[{"id":"n1","frame_id":"d","kind":"heading","name":"Hero","x":10,"y":20,"width":600,"height":80,"text":"Hola mundo","font_size":42,"font_weight":700,"text_align":"left"}]}}
Fin."####;
        let doc = extract_design_document(text).expect("extrae JSON sin cercas");
        assert_eq!(doc.name, "Sin cercas");
        assert_eq!(doc.nodes.len(), 1);
        assert_eq!(doc.nodes[0].frame_id, "d");
        assert_eq!(doc.nodes[0].kind, "text");
        assert_eq!(doc.nodes[0].content.as_deref(), Some("Hola mundo"));
        assert_eq!(doc.nodes[0].font_size, Some(42.0));
        assert_eq!(doc.nodes[0].font_weight.as_deref(), Some("700"));
    }

    #[test]
    fn builds_applicable_canvas_document_when_synthesis_omits_json() {
        let (db, pid, _dir) = setup();
        let run = run_design_orchestration_with_runner(
            &db,
            &NoJsonRunner,
            RunDesignOrchestrationInput {
                project_id: pid.clone(),
                brief: "Mejorar banner principal".into(),
                coordinator: "claude".into(),
                specialists: vec![],
                parallel_specialists: false,
            },
        )
        .unwrap();
        let document = run.document.expect("documento de respaldo aplicable");
        assert_eq!(document.frames.len(), 2);
        assert_eq!(document.frames[0].kind, "desktop");
        assert_eq!(document.frames[1].kind, "mobile");
        assert!(document.nodes.len() >= 16);
        assert!(document
            .nodes
            .iter()
            .any(|node| node.content.as_deref() == Some("Equipo y formación para tu consulta")));
        assert!(document
            .nodes
            .iter()
            .any(|node| node.background.as_deref() == Some("#101827")));
        assert!(document
            .nodes
            .iter()
            .any(|node| node.kind == "button" && node.content.as_deref() == Some("Ver catálogo")));
        let stored = list_design_agent_runs(&db, &pid).unwrap();
        assert_eq!(stored.len(), 1);
        assert!(stored[0].document.is_some());
    }

    #[test]
    fn orchestrates_planner_specialists_and_synthesis_and_persists_run() {
        let (db, pid, _dir) = setup();
        let prompts = Arc::new(Mutex::new(Vec::new()));
        let runner = FakeRunner {
            prompts: prompts.clone(),
        };
        let run = run_design_orchestration_with_runner(
            &db,
            &runner,
            RunDesignOrchestrationInput {
                project_id: pid.clone(),
                brief: "Rediseñar la home con enfoque premium".into(),
                coordinator: "claude".into(),
                specialists: vec!["codex".into(), "opencode".into(), "antigravity".into()],
                parallel_specialists: true,
            },
        )
        .unwrap();
        assert_eq!(run.status, "succeeded");
        assert_eq!(run.stages.len(), 5);
        assert!(run
            .result_markdown
            .as_deref()
            .unwrap()
            .contains("Propuesta final"));
        let document = run.document.unwrap();
        assert_eq!(document.name, "Home agentes");
        assert_eq!(document.nodes.len(), 2);
        let all_prompts = prompts.lock().unwrap().join("\n");
        assert!(all_prompts.contains("Rediseñar la home"));
        assert!(all_prompts.contains("anti-slop"));
        assert!(all_prompts.contains("Tema"));
        assert_eq!(list_design_agent_runs(&db, &pid).unwrap().len(), 1);
    }

    #[test]
    fn injects_only_current_project_design_context() {
        let (db, pid_a, dir_a) = setup();
        fs::create_dir_all(dir_a.path().join("config")).unwrap();
        fs::write(
            dir_a.path().join("config/settings_data.json"),
            r####"{"current":{"color_primary":"#c8102e","font_headings":"Poppins"}}"####,
        )
        .unwrap();
        let dir_b = tempdir().unwrap();
        fs::create_dir_all(dir_b.path().join("config")).unwrap();
        fs::write(
            dir_b.path().join("config/settings_data.json"),
            r####"{"current":{"color_primary":"#00a1ff","font_headings":"Roboto"}}"####,
        )
        .unwrap();
        let pid_b = project_service::create_project(
            &db,
            CreateProjectInput {
                name: "Proyecto B".into(),
                description: None,
                platform: Platform::Shopify,
                theme_path: dir_b.path().to_string_lossy().to_string(),
            },
        )
        .unwrap()
        .id;
        let prompts = Arc::new(Mutex::new(Vec::new()));
        let runner = FakeRunner {
            prompts: prompts.clone(),
        };
        run_design_orchestration_with_runner(
            &db,
            &runner,
            RunDesignOrchestrationInput {
                project_id: pid_a,
                brief: "Diseño A".into(),
                coordinator: "claude".into(),
                specialists: vec![],
                parallel_specialists: false,
            },
        )
        .unwrap();
        run_design_orchestration_with_runner(
            &db,
            &runner,
            RunDesignOrchestrationInput {
                project_id: pid_b,
                brief: "Diseño B".into(),
                coordinator: "claude".into(),
                specialists: vec![],
                parallel_specialists: false,
            },
        )
        .unwrap();
        let all = prompts.lock().unwrap().join("\n");
        let chunks: Vec<&str> = all.split("BRIEF DEL USUARIO").collect();
        assert!(chunks[1].contains("#c8102e"));
        assert!(chunks[1].contains("Poppins"));
        assert!(!chunks[1].contains("#00a1ff"));
        assert!(!chunks[1].contains("Roboto"));
        assert!(chunks[2].contains("#00a1ff"));
        assert!(chunks[2].contains("Roboto"));
        assert!(!chunks[2].contains("#c8102e"));
    }

    #[test]
    fn filters_external_orca_and_opencode_env_vars() {
        assert!(is_external_agent_host_env("ORCA_TERMINAL_HANDLE"));
        assert!(is_external_agent_host_env("ORCA_AGENT_HOOK_TOKEN"));
        assert!(is_external_agent_host_env("OPENCODE_CONFIG_CONTENT"));
        assert!(is_external_agent_host_env("OPENCODE_SESSION_ID"));
        assert!(is_external_agent_host_env("AI_AGENT"));
        assert!(is_external_agent_host_env("CLAUDE_CODE_PLUGIN_DIRS"));
        assert!(!is_external_agent_host_env("PATH"));
        assert!(!is_external_agent_host_env("HOME"));
        assert!(!is_external_agent_host_env("THEME_STUDIO_CLAUDE_CLI"));
    }

    #[test]
    fn validates_inputs_and_detects_agents() {
        let (db, pid, _dir) = setup();
        let runner = FakeRunner {
            prompts: Arc::new(Mutex::new(vec![])),
        };
        assert!(matches!(
            run_design_orchestration_with_runner(
                &db,
                &runner,
                RunDesignOrchestrationInput {
                    project_id: pid.clone(),
                    brief: " ".into(),
                    coordinator: "claude".into(),
                    specialists: vec![],
                    parallel_specialists: false,
                }
            ),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            run_design_orchestration_with_runner(
                &db,
                &runner,
                RunDesignOrchestrationInput {
                    project_id: pid,
                    brief: "Algo".into(),
                    coordinator: "otro".into(),
                    specialists: vec![],
                    parallel_specialists: false,
                }
            ),
            Err(AppError::Validation(_))
        ));
        let agents = agent_descriptors_with_finder(|name| {
            (name == "claude" || name == "agy").then(|| PathBuf::from(format!("/bin/{name}")))
        });
        let claude = agents.iter().find(|a| a.id == "claude").unwrap();
        let antigravity = agents.iter().find(|a| a.id == "antigravity").unwrap();
        let codex = agents.iter().find(|a| a.id == "codex").unwrap();
        assert!(claude.available);
        assert!(antigravity.available);
        assert!(!codex.available);
    }
}
