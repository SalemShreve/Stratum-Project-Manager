use crate::models::project::{Project, ProjectCard};
use crate::Db;
use rusqlite::{params, params_from_iter};
use tauri::Manager;
use uuid::Uuid;

pub fn get_projects(app: tauri::AppHandle) -> Result<Vec<Project>, String>{
    let db = app.state::<Db>();
    let conn = db.0.lock().map_err(|e| e.to_string())?;

    let mut stmt = conn
        .prepare("SELECT
            id,
            name,
            color,
            favorite,
            CAST(datecreated AS VARCHAR),
            CAST(deadline AS VARCHAR),
            milisecworked,
            priority,
            totaltasks,
            completedtasks
        FROM projects_view;")
        .map_err(|e| e.to_string())?;

    let projects = stmt
        .query_map([], |row| {
            Ok(Project {
                id:             row.get(0)?,
                name:           row.get(1)?,
                color:          row.get(2)?,
                favorite:       row.get(3)?,
                datecreated:    row.get(4)?,
                deadline:       row.get(5)?,
                milisecworked:  row.get(6)?,
                priority:       row.get(7)?,
                totaltasks:     row.get(8)?,
                completedtasks: row.get(9)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(projects)
}

pub fn get_projects_v2(app: tauri::AppHandle) -> Result<Vec<ProjectCard>, String>{
    let db = app.state::<Db>();
    let conn = db.0.lock().map_err(|e| e.to_string())?;

    let mut stmt = conn
        .prepare("SELECT
            id,
            name,
            color,
            favorite,
            CAST(datecreated AS VARCHAR),
            CAST(deadline AS VARCHAR),
            priority,
            totaltasks,
            completedtasks
        FROM projects_view;")
        .map_err(|e| e.to_string())?;

    let projects = stmt
        .query_map([], |row| {
            Ok(ProjectCard {
                id:             row.get(0)?,
                name:           row.get(1)?,
                color:          row.get(2)?,
                favorite:       row.get(3)?,
                datecreated:    row.get(4)?,
                deadline:       row.get(5)?,
                priority:       row.get(6)?,
                totaltasks:     row.get(7)?,
                completedtasks: row.get(8)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(projects)
}

pub fn create_project(app: tauri::AppHandle, name: String, color: String, deadline: String, priority: String ) -> Result<(), String>{
    let db = app.state::<Db>();
    let conn = db.0.lock().map_err(|e| e.to_string())?;

    let new_uuid = Uuid::new_v4().to_string();

    let mut stmt = conn
        .prepare("INSERT INTO projects (id, name, color, deadline, priority) VALUES ($1, $2, $3, $4, $5);")
        .map_err(|e| e.to_string())?;
    stmt.execute([&new_uuid, &name, &color, &deadline, &priority])
        .map_err(|e| e.to_string())?;

    Ok(())
}

pub fn delete_project(app: tauri::AppHandle, project_id: String) -> Result<(), String>{
    let db = app.state::<Db>();
    let conn = db.0.lock().map_err(|e| e.to_string())?;

    let mut stmt = conn
        .prepare("DELETE FROM projects WHERE id = $1;")
        .map_err(|e| e.to_string())?;

    stmt.execute([&project_id])
        .map_err(|e| e.to_string())?;

    Ok(())
}
pub fn set_favorite(app: tauri::AppHandle, project_id: String, favorite_state: bool) -> Result<(), String>{
    let db = app.state::<Db>();
    let conn = db.0.lock().map_err(|e| e.to_string())?;

    println!("set favorite_state = {}", favorite_state);

    let mut favorite: u8 = 0;

    if favorite_state == true { favorite = 1; }

    let mut stmt = conn
        .prepare("UPDATE projects SET favorite = ? WHERE id = ?;")
        .map_err(|e| e.to_string())?;

    stmt.execute(params![favorite, project_id])
        .map_err(|e| e.to_string())?;

    Ok(())
}
pub fn get_project(app: tauri::AppHandle, project_id: String) -> Result<Project, String> {
    let db = app.state::<Db>();
    let conn = db.0.lock().map_err(|e| e.to_string())?;

    let mut stmt = conn
        .prepare("SELECT
            id,
            name,
            color,
            favorite,
            CAST(datecreated AS VARCHAR),
            CAST(deadline AS VARCHAR),
            milisecworked,
            priority,
            totaltasks,
            completedtasks
        FROM projects_view
        WHERE id = $1;")
        .map_err(|e| e.to_string())?;

    let projects = stmt
        .query_map([&project_id], |row| {
            Ok(Project {
                id:             row.get(0)?,
                name:           row.get(1)?,
                color:          row.get(2)?,
                favorite:       row.get(3)?,
                datecreated:    row.get(4)?,
                deadline:       row.get(5)?,
                milisecworked:  row.get(6)?,
                priority:       row.get(7)?,
                totaltasks:     row.get(8)?,
                completedtasks: row.get(9)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    let return_val = projects.get(0).unwrap().clone();

    Ok(return_val)
}

pub fn update_project(app: tauri::AppHandle, id: String, new_name: Option<String>, new_color: Option<String>, new_deadline: Option<String>, new_priority: Option<String>) -> Result<(), String> {
    let fields: Vec<(&str, String)> = vec![
        ("name = ?", new_name),
        ("color = ?", new_color),
        ("deadline = ?", new_deadline),
        ("priority = ?", new_priority),
    ]
        .into_iter()
        .filter_map(|(col, val)| val.map(|v| (col, v)))
        .collect();

    if fields.is_empty() {
        return Err("All update values empty.".into());
    }

    let query = format!(
        "UPDATE projects SET {} WHERE id = ?",
        fields.iter().map(|(col, _)| *col).collect::<Vec<_>>().join(", ")
    );

    let values = fields.into_iter().map(|(_, v)| v).chain(std::iter::once(id));

    let db = app.state::<Db>();
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    conn.execute(&query, params_from_iter(values))
        .map_err(|e| e.to_string())?;

    Ok(())
}
