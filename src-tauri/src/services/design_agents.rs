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
use uuid::Uuid;

use crate::db::design_agent_repo::{self, DesignAgentRunRecord};
use crate::db::projects_repo::{self, ProjectDto};
use crate::db::AppDatabase;
use crate::error::AppError;
use crate::services::design_context;
use crate::services::design_document::{self, validate_design_document, DesignDocumentDto};
use crate::services::theme_model;

const AGENT_TIMEOUT: Duration = Duration::from_secs(240);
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
- Motion con propósito: estados hover/press/focus, transiciones sutiles, respeta prefers-reduced-motion.
- Accesibilidad: contraste, foco visible, orden de tabulación, textos alternativos, etiquetas y estados de error.
- E-commerce/CRO: propuesta de valor clara above the fold, CTA visibles, prueba/confianza, reducción de fricción, contenido real en español (nunca lorem ipsum).
- Componentes reutilizables y tokens consistentes; no inventes colores/tamaños sin sistema.
- No ejecutes herramientas, comandos ni modifiques archivos: responde solo con tu análisis/propuesta en texto."#;

const PLANNER_PROMPT: &str = r#"FASE 1 · PLANIFICACIÓN Y DIRECCIÓN CREATIVA
Eres el/la Director/a Creativo/a y Planner principal. Analiza el brief y el contexto del proyecto/lienzo. Entrega un plan de diseño accionable en español con:
1. Concepto y dirección de arte (personalidad, referencias de composición, atmósfera).
2. Arquitectura de la página para Escritorio (1440) y Móvil (390): orden de secciones, propósito de cada una, jerarquía y contenido.
3. Sistema visual: paleta con roles y hex, tipografía (familia/tamaños/pesos), spacing, radios, sombras, iconografía.
4. Componentes necesarios y sus propiedades/variantes/estados.
5. Criterios de movimiento e interacción.
6. Criterios de conversión (CRO), accesibilidad y responsive.
7. Criterios de aceptación y anti-slop (qué evitar).
No devuelvas el JSON final del documento en esta fase."#;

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
- No incluyas comentarios, texto adicional ni bloques ``` dentro del JSON."####;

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
    let mut lang = String::new();
    let mut current = String::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            if in_block {
                if lang.is_empty() || lang == "json" {
                    blocks.push(current.clone());
                }
                in_block = false;
                lang.clear();
                current.clear();
            } else {
                in_block = true;
                lang = trimmed.trim_matches('`').trim().to_ascii_lowercase();
                current.clear();
            }
        } else if in_block {
            current.push_str(line);
            current.push('\n');
        }
    }
    blocks
}

pub fn extract_design_document(text: &str) -> Option<DesignDocumentDto> {
    for block in extract_json_blocks(text) {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&block) else {
            continue;
        };
        let kind = value.get("type").and_then(|v| v.as_str());
        if kind != Some("theme-studio-design-document") {
            continue;
        }
        let Some(document_value) = value.get("document") else {
            continue;
        };
        let Ok(document) = serde_json::from_value::<DesignDocumentDto>(document_value.clone())
        else {
            continue;
        };
        if let Ok(valid) = validate_design_document(document) {
            return Some(valid);
        }
    }
    None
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

    let document = extract_design_document(&final_text);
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
