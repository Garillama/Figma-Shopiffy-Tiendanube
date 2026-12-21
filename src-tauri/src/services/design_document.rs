//! Documento de diseño tipo Figma: frames, capas/nodos y persistencia local.

use chrono::{SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::design_repo::{self, DesignDocumentRecord};
use crate::db::projects_repo;
use crate::db::AppDatabase;
use crate::error::AppError;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DesignFrameDto {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub background: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DesignNodeDto {
    pub id: String,
    pub frame_id: String,
    pub kind: String,
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    pub background: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub font_size: Option<f64>,
    #[serde(default)]
    pub font_weight: Option<String>,
    #[serde(default)]
    pub text_align: Option<String>,
    #[serde(default)]
    pub radius: Option<f64>,
    #[serde(default)]
    pub border_color: Option<String>,
    #[serde(default)]
    pub border_width: Option<f64>,
    #[serde(default)]
    pub opacity: Option<f64>,
    #[serde(default)]
    pub image_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DesignDocumentDto {
    pub name: String,
    pub frames: Vec<DesignFrameDto>,
    pub nodes: Vec<DesignNodeDto>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveDesignDocumentInput {
    pub project_id: String,
    pub document: DesignDocumentDto,
}

fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

fn default_document() -> DesignDocumentDto {
    DesignDocumentDto {
        name: "Diseño sin título".to_string(),
        frames: vec![
            DesignFrameDto {
                id: Uuid::new_v4().to_string(),
                name: "Inicio — Escritorio".to_string(),
                kind: "desktop".to_string(),
                x: 80.0,
                y: 80.0,
                width: 1440.0,
                height: 900.0,
                background: "#ffffff".to_string(),
            },
            DesignFrameDto {
                id: Uuid::new_v4().to_string(),
                name: "Inicio — Móvil".to_string(),
                kind: "mobile".to_string(),
                x: 1640.0,
                y: 80.0,
                width: 390.0,
                height: 844.0,
                background: "#f8fafc".to_string(),
            },
        ],
        nodes: vec![],
        updated_at: None,
    }
}

fn validate_dimensions(width: f64, height: f64, label: &str) -> Result<(), AppError> {
    if !width.is_finite()
        || !height.is_finite()
        || width < 1.0
        || height < 1.0
        || width > 50000.0
        || height > 50000.0
    {
        return Err(AppError::validation(format!(
            "Las dimensiones de {label} deben ser válidas y mayores a 1 px."
        )));
    }
    Ok(())
}

fn validate_position(x: f64, y: f64, label: &str) -> Result<(), AppError> {
    if !x.is_finite() || !y.is_finite() || x.abs() > 1_000_000.0 || y.abs() > 1_000_000.0 {
        return Err(AppError::validation(format!(
            "La posición de {label} no es válida."
        )));
    }
    Ok(())
}

fn validate_color(value: Option<&str>, label: &str) -> Result<Option<String>, AppError> {
    let Some(trimmed) = value.map(str::trim).filter(|v| !v.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > 40 {
        return Err(AppError::validation(format!(
            "{label} no puede superar 40 caracteres."
        )));
    }
    Ok(Some(trimmed.to_string()))
}

pub fn validate_design_document(
    mut document: DesignDocumentDto,
) -> Result<DesignDocumentDto, AppError> {
    let name = document.name.trim();
    if name.is_empty() {
        return Err(AppError::validation("El nombre del diseño es obligatorio."));
    }
    if name.chars().count() > 120 {
        return Err(AppError::validation(
            "El nombre del diseño no puede superar 120 caracteres.",
        ));
    }
    if document.frames.is_empty() {
        return Err(AppError::validation(
            "El diseño debe tener al menos un frame.",
        ));
    }
    if document.frames.len() > 100 || document.nodes.len() > 5000 {
        return Err(AppError::validation(
            "El documento de diseño es demasiado grande.",
        ));
    }
    let mut frame_ids = std::collections::HashSet::new();
    for frame in &mut document.frames {
        frame.name = frame.name.trim().to_string();
        if frame.id.trim().is_empty() || !frame_ids.insert(frame.id.clone()) {
            return Err(AppError::validation("Hay frames con id vacío o duplicado."));
        }
        if frame.name.is_empty() {
            frame.name = "Frame".to_string();
        }
        if !matches!(frame.kind.as_str(), "desktop" | "mobile" | "custom") {
            return Err(AppError::validation("Tipo de frame no soportado."));
        }
        validate_position(frame.x, frame.y, "frame")?;
        validate_dimensions(frame.width, frame.height, "frame")?;
        frame.background = validate_color(Some(&frame.background), "El color de fondo")?
            .unwrap_or_else(|| "#ffffff".to_string());
    }
    let mut node_ids = std::collections::HashSet::new();
    for node in &mut document.nodes {
        node.name = node.name.trim().to_string();
        if node.id.trim().is_empty() || !node_ids.insert(node.id.clone()) {
            return Err(AppError::validation("Hay capas con id vacío o duplicado."));
        }
        if node.name.is_empty() {
            node.name = "Capa".to_string();
        }
        if !frame_ids.contains(&node.frame_id) {
            return Err(AppError::validation(
                "Una capa referencia un frame inexistente.",
            ));
        }
        if !matches!(
            node.kind.as_str(),
            "rect" | "text" | "button" | "image" | "container"
        ) {
            return Err(AppError::validation("Tipo de capa no soportado."));
        }
        validate_position(node.x, node.y, "capa")?;
        validate_dimensions(node.width, node.height, "capa")?;
        node.background = validate_color(node.background.as_deref(), "El color de fondo")?;
        node.color = validate_color(node.color.as_deref(), "El color de texto")?;
        node.border_color = validate_color(node.border_color.as_deref(), "El color de borde")?;
        if let Some(content) = &node.content {
            if content.chars().count() > 4000 {
                return Err(AppError::validation(
                    "El contenido de una capa es demasiado largo.",
                ));
            }
        }
        if let Some(url) = &node.image_url {
            if url.chars().count() > 2000 {
                return Err(AppError::validation("La URL de imagen es demasiado larga."));
            }
        }
    }
    document.name = name.to_string();
    Ok(document)
}

pub fn load_design_document(
    db: &AppDatabase,
    project_id: &str,
) -> Result<DesignDocumentDto, AppError> {
    db.with_conn(|conn| projects_repo::find_by_id(conn, project_id))?
        .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))?;
    let record = db.with_conn(|conn| design_repo::get_document(conn, project_id))?;
    match record {
        Some(record) => {
            let mut document: DesignDocumentDto = serde_json::from_str(&record.document_json)
                .map_err(|_| AppError::validation("El documento de diseño está corrupto."))?;
            document.updated_at = Some(record.updated_at);
            Ok(document)
        }
        None => Ok(default_document()),
    }
}

pub fn save_design_document(
    db: &AppDatabase,
    input: SaveDesignDocumentInput,
) -> Result<DesignDocumentDto, AppError> {
    db.with_conn(|conn| projects_repo::find_by_id(conn, &input.project_id))?
        .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))?;
    let mut document = validate_design_document(input.document)?;
    let now = now_iso();
    document.updated_at = Some(now.clone());
    let document_json = serde_json::to_string(&document)
        .map_err(|_| AppError::validation("No se pudo serializar el diseño."))?;
    let existing = db.with_conn(|conn| design_repo::get_document(conn, &input.project_id))?;
    let created_at = existing.map_or_else(|| now.clone(), |record| record.created_at);
    let record = DesignDocumentRecord {
        project_id: input.project_id,
        name: document.name.clone(),
        document_json,
        created_at,
        updated_at: now,
    };
    db.with_conn(|conn| design_repo::save_document(conn, &record))?;
    Ok(document)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::projects_repo::Platform;
    use crate::services::project_service::{self, CreateProjectInput};
    use std::fs;
    use tempfile::tempdir;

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
    fn loads_default_and_saves_roundtrip() {
        let (db, pid, _dir) = setup();
        let default = load_design_document(&db, &pid).unwrap();
        assert_eq!(default.frames.len(), 2);
        assert!(default.nodes.is_empty());

        let mut doc = default;
        doc.name = "Home rediseño".into();
        let frame_id = doc.frames[0].id.clone();
        doc.nodes.push(DesignNodeDto {
            id: Uuid::new_v4().to_string(),
            frame_id: frame_id.clone(),
            kind: "text".into(),
            name: "Título".into(),
            x: 40.0,
            y: 40.0,
            width: 300.0,
            height: 60.0,
            content: Some("Hola".into()),
            background: None,
            color: Some("#0f172a".into()),
            font_size: Some(32.0),
            font_weight: Some("700".into()),
            text_align: Some("left".into()),
            radius: None,
            border_color: None,
            border_width: None,
            opacity: Some(1.0),
            image_url: None,
        });
        let saved = save_design_document(
            &db,
            SaveDesignDocumentInput {
                project_id: pid.clone(),
                document: doc,
            },
        )
        .unwrap();
        assert!(saved.updated_at.is_some());
        let loaded = load_design_document(&db, &pid).unwrap();
        assert_eq!(loaded.name, "Home rediseño");
        assert_eq!(loaded.nodes.len(), 1);
        assert_eq!(loaded.nodes[0].content.as_deref(), Some("Hola"));
        assert_eq!(loaded.frames.len(), 2);
    }

    #[test]
    fn rejects_invalid_document_and_missing_project() {
        let (db, pid, _dir) = setup();
        let mut doc = load_design_document(&db, &pid).unwrap();
        doc.name = " ".into();
        assert!(matches!(
            save_design_document(
                &db,
                SaveDesignDocumentInput {
                    project_id: pid.clone(),
                    document: doc,
                }
            ),
            Err(AppError::Validation(_))
        ));

        let mut doc = load_design_document(&db, &pid).unwrap();
        doc.nodes.push(DesignNodeDto {
            id: "n1".into(),
            frame_id: "no-existe".into(),
            kind: "rect".into(),
            name: "x".into(),
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
            content: None,
            background: None,
            color: None,
            font_size: None,
            font_weight: None,
            text_align: None,
            radius: None,
            border_color: None,
            border_width: None,
            opacity: None,
            image_url: None,
        });
        assert!(matches!(
            save_design_document(
                &db,
                SaveDesignDocumentInput {
                    project_id: pid,
                    document: doc,
                }
            ),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            load_design_document(&db, "nope"),
            Err(AppError::ProjectNotFound(_))
        ));
    }
}
