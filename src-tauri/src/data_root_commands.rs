use crate::bootstrap_config::{
    self, DataRootStatus, DataRootSwitchResult, DataRootValidationResult, SetDataRootInput,
};

#[tauri::command]
pub fn get_default_data_root() -> Result<String, String> {
    bootstrap_config::default_data_root()
        .map(|path| path.to_string_lossy().to_string())
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn validate_data_root_path(new_path: String) -> Result<DataRootValidationResult, String> {
    bootstrap_config::validate_data_root_path(new_path).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn set_data_root(input: SetDataRootInput) -> Result<DataRootSwitchResult, String> {
    bootstrap_config::set_data_root(input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn list_data_root_status() -> Result<DataRootStatus, String> {
    bootstrap_config::list_data_root_status().map_err(|error| error.to_string())
}
