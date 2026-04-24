use tauri::Manager;
mod db;

use db::{db_add_game, db_delete_game, db_get_games, db_update_game, DbState};
use std::sync::Mutex;
use tauri::State;

#[tauri::command(rename_all = "camelCase")]
fn add_game(
    state: State<'_, Mutex<DbState>>,
    name: String,
    exe_path: String,
) -> Result<String, String> {
    let db = state
        .lock()
        .map_err(|e| format!("Failed to lock db: {}", e))?;
    db_add_game(&db.conn, &name, &exe_path)
}

#[tauri::command]
fn get_games(state: State<'_, Mutex<DbState>>) -> Result<Vec<db::Game>, String> {
    let db = state
        .lock()
        .map_err(|e| format!("Failed to lock db: {}", e))?;
    db_get_games(&db.conn)
}

#[tauri::command]
fn delete_game(state: State<'_, Mutex<DbState>>, id: i32) -> Result<String, String> {
    let db = state
        .lock()
        .map_err(|e| format!("Failed to lock db: {}", e))?;
    db_delete_game(&db.conn, id)
}

#[tauri::command(rename_all = "camelCase")]
fn update_game(
    state: State<'_, Mutex<DbState>>,
    id: i32,
    name: String,
    exe_path: String,
) -> Result<String, String> {
    let db = state
        .lock()
        .map_err(|e| format!("Failed to lock db: {}", e))?;
    db_update_game(&db.conn, id, &name, &exe_path)
}

#[tauri::command(rename_all = "camelCase")]
fn launch_game(exe_path: String) -> Result<String, String> {
    let exe_path = exe_path
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .to_string();

    let path = std::path::Path::new(&exe_path);
    if !path.exists() {
        return Err(format!("找不到可执行文件: {}", exe_path));
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x00000200;
        const DETACHED_PROCESS: u32 = 0x00000008;

        let mut cmd = std::process::Command::new(&exe_path);
        cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);

        if let Some(parent) = path.parent() {
            cmd.current_dir(parent);
        }

        cmd.spawn().map_err(|e| format!("启动失败: {}", e))?;
    }

    #[cfg(not(target_os = "windows"))]
    {
        let mut cmd = std::process::Command::new(&exe_path);
        if let Some(parent) = path.parent() {
            cmd.current_dir(parent);
        }
        cmd.spawn().map_err(|e| format!("启动失败: {}", e))?;
    }

    Ok("Game launched".to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("Failed to resolve app data dir");
            let db_state = db::init_db(&app_data_dir).expect("Failed to initialize database");
            app.manage(Mutex::new(db_state));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            add_game,
            get_games,
            delete_game,
            update_game,
            launch_game,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
