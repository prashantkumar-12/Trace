mod db;
mod gitscan;
mod priority;
mod seed;
mod types;

use std::path::PathBuf;
use std::sync::Mutex;

use rusqlite::Connection;
use tauri::Manager;

pub struct AppState {
    pub conn: Mutex<Connection>,
    pub rules_path: PathBuf,
}

#[tauri::command]
fn search(state: tauri::State<AppState>, query: String) -> Result<types::SearchResponse, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::record_recent(&conn, &query);
    db::search(&conn, &query).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_ticket(state: tauri::State<AppState>, id: String) -> Result<types::TicketDetail, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let rules = priority::load_rules(&state.rules_path).map_err(|e| e.to_string())?;
    db::get_ticket(&conn, &id, &rules).map_err(|e| e.to_string())
}

#[tauri::command]
fn recent_searches(state: tauri::State<AppState>) -> Result<Vec<String>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::recent_searches(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
fn toggle_saved(state: tauri::State<AppState>, id: String) -> Result<bool, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::toggle_saved(&conn, &id).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_saved(state: tauri::State<AppState>) -> Result<Vec<types::TicketSummary>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::list_saved(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
fn import_file(state: tauri::State<AppState>, path: String) -> Result<types::ImportResult, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::import_file(&conn, &path).map_err(|e| e.to_string())
}

#[tauri::command]
fn scan_repo(state: tauri::State<AppState>, path: String) -> Result<types::ImportResult, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    gitscan::scan_repo(&conn, &path).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_tickets(state: tauri::State<AppState>) -> Result<Vec<types::TicketSummary>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::list_tickets(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_pipelines(state: tauri::State<AppState>) -> Result<Vec<types::PipelineRow>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::list_all_pipelines(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_changes(state: tauri::State<AppState>) -> Result<Vec<types::ChangeRow>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::list_changes(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_sources(state: tauri::State<AppState>) -> Result<Vec<types::SourceInfo>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::list_sources(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_rules(state: tauri::State<AppState>) -> Result<String, String> {
    std::fs::read_to_string(&state.rules_path).map_err(|e| e.to_string())
}

#[tauri::command]
fn rules_file_path(state: tauri::State<AppState>) -> Result<String, String> {
    Ok(state.rules_path.display().to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;

            let rules_path = data_dir.join("priority_rules.json");
            if !rules_path.exists() {
                std::fs::write(&rules_path, priority::DEFAULT_RULES)?;
            }

            let db_path = data_dir.join("trace.db");
            let conn = Connection::open(&db_path)?;
            db::init(&conn)?;
            seed::seed_if_empty(&conn)?;

            app.manage(AppState {
                conn: Mutex::new(conn),
                rules_path,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            search,
            get_ticket,
            recent_searches,
            toggle_saved,
            list_saved,
            import_file,
            list_tickets,
            list_pipelines,
            list_changes,
            scan_repo,
            list_sources,
            get_rules,
            rules_file_path
        ])
        .run(tauri::generate_context!())
        .expect("error while running TRACE");
}
