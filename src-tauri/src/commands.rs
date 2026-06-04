use crate::project_store::{
    CreateProjectInput, DeleteProjectResult, Project, ProjectStore, UpdateProjectInput,
};

#[tauri::command]
pub fn get_data_root() -> Result<String, String> {
    let store = ProjectStore::from_active_data_root().map_err(|error| error.to_string())?;
    Ok(store.data_root().to_string_lossy().to_string())
}

#[tauri::command]
pub fn list_projects() -> Result<Vec<Project>, String> {
    let store = ProjectStore::from_active_data_root().map_err(|error| error.to_string())?;
    store.list_projects().map_err(|error| error.to_string())
}

#[tauri::command]
pub fn create_project(input: CreateProjectInput) -> Result<Project, String> {
    let store = ProjectStore::from_active_data_root().map_err(|error| error.to_string())?;
    store
        .create_project(input)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn open_project(project_id: String) -> Result<Project, String> {
    let store = ProjectStore::from_active_data_root().map_err(|error| error.to_string())?;
    store
        .open_project(&project_id)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn update_project(project_id: String, input: UpdateProjectInput) -> Result<Project, String> {
    let store = ProjectStore::from_active_data_root().map_err(|error| error.to_string())?;
    store
        .update_project(&project_id, input)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn delete_project(project_id: String) -> Result<DeleteProjectResult, String> {
    let store = ProjectStore::from_active_data_root().map_err(|error| error.to_string())?;
    store
        .delete_project(&project_id)
        .map_err(|error| error.to_string())
}
