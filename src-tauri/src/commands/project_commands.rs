use crate::db::queries::project;
use crate::models::project::{Project, ProjectCard};

#[tauri::command]
pub fn create_project(app: tauri::AppHandle, project_name: String, color: String, deadline: String, priority: String)  -> Result< (), String > {
    project::create_project(app,project_name,color,deadline,priority)?;

    Ok(())
}

#[tauri::command]
pub fn delete_project(app: tauri::AppHandle, project_id: String)  -> Result< (), String > {
    project::delete_project(app,project_id)?;

    Ok(())
}

#[tauri::command]
pub fn get_projects(app: tauri::AppHandle, ) -> rusqlite::Result<Vec<Project>, String> {
    project::get_projects(app)
}

#[tauri::command]
pub fn get_projects_v2(app: tauri::AppHandle, ) -> rusqlite::Result<Vec<ProjectCard>, String> {
    project::get_projects_v2(app)
}

#[tauri::command]
pub fn get_project(app: tauri::AppHandle, project_id: String) -> rusqlite::Result<Project, String> {
    project::get_project(app, project_id)
}

#[tauri::command]
pub fn set_favorite(app: tauri::AppHandle, project_id: String, favorite_state: bool) -> rusqlite::Result<(), String> {
    project::set_favorite(app, project_id, favorite_state)
}

#[tauri::command]   
pub fn update_project(app: tauri::AppHandle, project_id: String, new_name: Option<String>, new_color: Option<String>, new_deadline: Option<String>, new_priority: Option<String>) -> rusqlite::Result<(), String> {
    project::update_project(app, project_id, new_name, new_color, new_deadline, new_priority)
}