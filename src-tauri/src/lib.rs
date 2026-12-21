mod commands;
mod db;
mod error;
mod services;

use tauri::Manager;

use db::AppDatabase;
use services::agent_terminal::TerminalManager;
use services::shopify_preview::PreviewManager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(PreviewManager::default())
        .manage(TerminalManager::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let db_path = data_dir.join("theme_studio.db");
            let db = AppDatabase::open(&db_path)?;
            app.manage(db);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::projects::list_projects,
            commands::projects::create_project,
            commands::projects::update_project,
            commands::projects::delete_project,
            commands::projects::open_project_folder,
            commands::shopify::inspect_shopify_theme,
            commands::shopify::export_shopify_theme,
            commands::theme_model::load_theme_model,
            commands::theme_model::update_theme_section,
            commands::theme_model::update_design_token,
            commands::tiendanube::inspect_tiendanube_theme,
            commands::tiendanube::export_tiendanube_theme,
            commands::theme_tools::list_theme_assets,
            commands::theme_tools::create_theme_version,
            commands::theme_tools::list_theme_versions,
            commands::theme_tools::restore_theme_version,
            commands::theme_tools::validate_theme_for_publish,
            commands::theme_tools::export_theme_zip,
            commands::shopify_preview::get_storefront_preview_state,
            commands::shopify_preview::start_storefront_preview,
            commands::shopify_preview::stop_storefront_preview,
            commands::theme_writeback::apply_theme_model_to_source,
            commands::design::load_design_document,
            commands::design::save_design_document,
            commands::design_agents::list_design_agents,
            commands::design_agents::run_design_orchestration,
            commands::design_agents::list_design_agent_runs,
            commands::design_context::get_project_design_context,
            commands::design_context::refresh_project_design_context,
            commands::design_context::update_project_design_context_notes,
            commands::agent_terminal::start_agent_terminal,
            commands::agent_terminal::write_agent_terminal,
            commands::agent_terminal::resize_agent_terminal,
            commands::agent_terminal::close_agent_terminal,
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar Theme Studio");
}
