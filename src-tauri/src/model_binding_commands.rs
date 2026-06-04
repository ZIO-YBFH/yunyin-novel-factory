use crate::{
    model_binding_store::{
        fixed_model_binding_modules, ModelBinding, ModelBindingModule, ModelBindingStore,
        ModelBindingView, SanitizedProvider,
    },
    project_store::ProjectStore,
};

#[tauri::command]
pub fn list_model_binding_modules() -> Vec<ModelBindingModule> {
    fixed_model_binding_modules()
}

#[tauri::command]
pub fn list_model_bindings() -> Result<Vec<ModelBindingView>, String> {
    binding_store()?
        .list_binding_views()
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn save_model_binding(module_key: String, provider_id: String) -> Result<ModelBinding, String> {
    binding_store()?
        .save_model_binding(&module_key, &provider_id)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn clear_model_binding(module_key: String) -> Result<(), String> {
    binding_store()?
        .clear_model_binding(&module_key)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn resolve_model_binding(module_key: String) -> Result<SanitizedProvider, String> {
    binding_store()?
        .resolve_model_binding(&module_key)
        .map_err(|error| error.to_string())
}

fn binding_store() -> Result<ModelBindingStore, String> {
    let data_root = ProjectStore::active_data_root().map_err(|error| error.to_string())?;
    ModelBindingStore::new(data_root).map_err(|error| error.to_string())
}
