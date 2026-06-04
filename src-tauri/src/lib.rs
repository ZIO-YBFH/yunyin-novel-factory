pub mod bootstrap_config;
pub mod chapter_canon;
pub mod chapter_draft;
pub mod chapter_review;
pub mod chapter_workbench;
mod commands;
mod data_root_commands;
pub mod export;
pub mod keyring_store;
pub mod memory_update;
mod model_binding_commands;
pub mod model_binding_store;
pub mod novel_design;
pub mod novel_outline;
pub mod novel_setting;
pub mod openai_compatible;
pub mod project_store;
mod provider_commands;
pub mod provider_store;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::get_data_root,
            data_root_commands::get_default_data_root,
            data_root_commands::validate_data_root_path,
            data_root_commands::set_data_root,
            data_root_commands::list_data_root_status,
            commands::list_projects,
            commands::create_project,
            commands::open_project,
            commands::update_project,
            commands::delete_project,
            provider_commands::list_api_providers,
            provider_commands::create_api_provider,
            provider_commands::update_api_provider,
            provider_commands::delete_api_provider,
            provider_commands::set_api_provider_enabled,
            provider_commands::test_api_provider_connection,
            provider_commands::test_api_provider_chat_completion,
            model_binding_commands::list_model_binding_modules,
            model_binding_commands::list_model_bindings,
            model_binding_commands::save_model_binding,
            model_binding_commands::clear_model_binding,
            model_binding_commands::resolve_model_binding,
            novel_design::get_novel_design,
            novel_design::generate_novel_design,
            novel_design::save_novel_design,
            novel_setting::get_novel_setting,
            novel_setting::generate_novel_setting,
            novel_setting::diagnose_novel_setting_minimal_generation,
            novel_setting::save_novel_setting,
            novel_outline::get_novel_outline,
            novel_outline::generate_novel_outline,
            novel_outline::save_novel_outline,
            chapter_draft::get_chapter_draft,
            chapter_draft::generate_chapter_draft,
            chapter_draft::save_chapter_draft,
            chapter_review::get_chapter_review,
            chapter_review::generate_chapter_review,
            chapter_review::save_chapter_review,
            chapter_canon::prepare_canon_import,
            chapter_canon::get_canon_chapter,
            chapter_canon::import_canon_chapter,
            chapter_workbench::get_chapter_workflow_status,
            export::get_export_preview,
            export::export_project_content,
            memory_update::get_memory_update_state,
            memory_update::generate_memory_update,
            memory_update::save_memory_update
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
