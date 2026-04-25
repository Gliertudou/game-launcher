use std::sync::Mutex;
use tauri::Manager;
mod db;
mod icon;
mod scanner;

struct AppState {
    db: Mutex<db::DbState>,
}

#[tauri::command(rename_all = "camelCase")]
fn add_game(
    state: tauri::State<'_, AppState>,
    name: String,
    exe_path: String,
    cover_path: Option<String>,
) -> Result<String, String> {
    let db = state
        .db
        .lock()
        .map_err(|e| format!("Failed to lock db: {}", e))?;
    db::db_add_game(&db.conn, &name, &exe_path, cover_path.as_deref())
}

#[tauri::command(rename_all = "camelCase")]
fn get_games(state: tauri::State<'_, AppState>) -> Result<Vec<db::Game>, String> {
    let db = state
        .db
        .lock()
        .map_err(|e| format!("Failed to lock db: {}", e))?;
    db::db_get_games(&db.conn)
}

#[tauri::command(rename_all = "camelCase")]
fn delete_game(state: tauri::State<'_, AppState>, id: i64) -> Result<String, String> {
    let db = state
        .db
        .lock()
        .map_err(|e| format!("Failed to lock db: {}", e))?;
    db::db_delete_game(&db.conn, id)
}

#[tauri::command(rename_all = "camelCase")]
fn update_game(
    state: tauri::State<'_, AppState>,
    id: i64,
    name: String,
    exe_path: String,
    cover_path: Option<String>,
    category: Option<String>,
) -> Result<String, String> {
    let db = state
        .db
        .lock()
        .map_err(|e| format!("Failed to lock db: {}", e))?;
    db::db_update_game(
        &db.conn,
        id,
        &name,
        &exe_path,
        cover_path.as_deref(),
        category.as_deref(),
    )
}

#[tauri::command(rename_all = "camelCase")]
fn launch_game(
    state: tauri::State<'_, AppState>,
    game_id: i64,
    exe_path: String,
) -> Result<String, String> {
    std::process::Command::new(&exe_path)
        .spawn()
        .map_err(|e| format!("Failed to launch game: {}", e))?;

    let db = state
        .db
        .lock()
        .map_err(|e| format!("Failed to lock db: {}", e))?;
    db::db_record_launch(&db.conn, game_id)?;
    Ok("Game launched".to_string())
}

#[tauri::command(rename_all = "camelCase")]
fn scan_games() -> Result<Vec<scanner::InstalledGame>, String> {
    scanner::scan_installed_games()
}

#[tauri::command(rename_all = "camelCase")]
fn extract_icon(
    app_handle: tauri::AppHandle,
    exe_path: String,
    game_name: String,
) -> Result<String, String> {
    let app_data_dir = app_handle
        .path()
        .app_data_dir()
        .map_err(|e| format!("获取应用数据目录失败: {}", e))?;
    let icon_dir = app_data_dir.join("game_icons");
    icon::extract_icon(&exe_path, &icon_dir, &game_name)
}

#[tauri::command(rename_all = "camelCase")]
fn relaunch_as_admin() -> Result<String, String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::ffi::OsStrExt;
        use std::ptr;
        use windows::Win32::{
            Foundation::HWND,
            UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_NORMAL},
        };

        let exe_path = std::env::current_exe().map_err(|e| format!("获取当前路径失败: {}", e))?;
        let exe_str: Vec<u16> = std::ffi::OsStr::new(&exe_path)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let verb: Vec<u16> = "runas\0".encode_utf16().collect();

        let ok = unsafe {
            let result = ShellExecuteW(
                HWND(ptr::null_mut()),
                windows::core::PCWSTR(verb.as_ptr()),
                windows::core::PCWSTR(exe_str.as_ptr()),
                windows::core::PCWSTR(ptr::null()),
                windows::core::PCWSTR(ptr::null()),
                SW_NORMAL,
            );
            result.0 as isize > 32
        };

        if ok {
            std::process::exit(0);
        } else {
            return Err("管理员提权请求被取消或失败".to_string());
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        Err("此功能仅支持 Windows 平台".to_string())
    }
}

#[tauri::command(rename_all = "camelCase")]
fn pick_exe_file(app_handle: tauri::AppHandle) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let result = app_handle
        .dialog()
        .file()
        .add_filter("可执行文件", &["exe"])
        .add_filter("所有文件", &["*"])
        .blocking_pick_file();
    Ok(result.map(|p| p.to_string()))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("Failed to resolve app data dir");
            let db_state = db::db_init(&app_data_dir).expect("Failed to initialize database");
            app.manage(AppState {
                db: Mutex::new(db_state),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            add_game,
            get_games,
            delete_game,
            update_game,
            launch_game,
            scan_games,
            extract_icon,
            relaunch_as_admin,
            pick_exe_file,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
