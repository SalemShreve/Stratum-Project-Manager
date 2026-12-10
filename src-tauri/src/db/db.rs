use std::path::{Path, PathBuf};
use rusqlite::Connection;
use tauri::Manager;
use crate::db;
use crate::db::migration::MIGRATIONS;

pub fn check_db_initialized(db_path: &str) -> bool {
    if !Path::new(db_path).exists() {
        return false;
    }
    let Ok(conn) = Connection::open(db_path) else {
        return false;
    };
    let tables = ["projects", "tasks"];
    tables.iter().all(|t| {
        conn.query_row(
            "SELECT count(*) FROM sqlite_master WHERE name = ? AND type = 'table'",
            [t],
            |row| row.get::<_, i64>(0),
        )
            .unwrap_or(0)
            > 0
    })
}

/// Resolves to: C:\Users\<user>\AppData\Local\StratumPO\stratumprojectorganizer.db

pub fn resolve_db_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let local_data_dir = app
        .path()
        .app_local_data_dir()
        .map_err(|e| format!("Could not resolve AppData\\Local: {e}"))?;

    let stratum_dir = local_data_dir
        .parent()
        .unwrap_or(&local_data_dir)
        .join("StratumProjectOrganizer");

    std::fs::create_dir_all(&stratum_dir)
        .map_err(|e| format!("Could not create StratumProjectOrganizer directory: {e}"))?;

    Ok(stratum_dir.join("stratumprojectorganizer.db"))
}

pub fn open(app: &tauri::AppHandle) -> Result<Connection, Box<dyn std::error::Error>> {
    let path = db::db::resolve_db_path(&app)?;
    let mut conn = Connection::open(path)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    MIGRATIONS.to_latest(&mut conn)?;
    Ok(conn)
}