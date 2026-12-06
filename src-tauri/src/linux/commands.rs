//! Tauri command adapters for Linux-native host services.
//! These commands are registered by the Linux application entry point once the shared
//! command surface is split from the Windows lifecycle.
use super::{processes, windows};

#[tauri::command]
pub fn linux_host_snapshot() -> Result<super::HostSnapshot, String> {
    super::host_snapshot()
}

#[tauri::command]
pub fn linux_screen_geometries() -> Result<Vec<(u16, u16)>, String> {
    super::x11_screen_geometries()
}

#[tauri::command]
pub fn linux_user_display_name() -> String {
    super::user_display_name()
}

#[tauri::command]
pub fn linux_list_windows() -> Result<Vec<windows::LinuxWindow>, String> {
    windows::list_windows()
}

#[tauri::command]
pub fn linux_activate_window(window_id: u32) -> Result<(), String> {
    windows::activate_window(window_id)
}

#[tauri::command]
pub fn linux_request_close_window(window_id: u32) -> Result<(), String> {
    windows::request_close_window(window_id)
}

#[tauri::command]
pub fn linux_process_snapshot(limit: Option<usize>) -> Result<Vec<processes::ProcessInfo>, String> {
    processes::process_snapshot(limit.unwrap_or(100))
}

#[tauri::command]
pub fn get_settings(state: tauri::State<'_, crate::AppState>) -> crate::storage::settings::Settings { state.settings.read().clone() }

#[tauri::command]
pub fn update_settings(state: tauri::State<'_, crate::AppState>, mut settings: crate::storage::settings::Settings) -> Result<crate::storage::settings::Settings, String> {
    settings.cap_custom_css();
    let launch_changed = state.settings.read().launch_at_login != settings.launch_at_login;
    settings.save(&state.db).map_err(|e| e.to_string())?;
    if launch_changed {
        super::set_launch_at_login(settings.launch_at_login)?;
    }
    *state.settings.write() = settings.clone();
    Ok(settings)
}
#[tauri::command]
pub fn get_note(state: tauri::State<'_, crate::AppState>, note_id: String) -> String { state.db.get_note(&note_id) }
#[tauri::command]
pub fn save_note(state: tauri::State<'_, crate::AppState>, note_id: String, content: String) -> Result<(), String> {
    state.db.save_note(&note_id, &content).map_err(|e| e.to_string())
}
#[tauri::command]
pub fn list_todos(state: tauri::State<'_, crate::AppState>, list_id: String) -> Result<Vec<crate::storage::db::Todo>, String> {
    state.db.list_todos(&list_id).map_err(|e| e.to_string())
}
#[tauri::command]
pub fn add_todo(state: tauri::State<'_, crate::AppState>, list_id: String, text: String) -> Result<i64, String> {
    state.db.add_todo(&list_id, &text).map_err(|e| e.to_string())
}
#[tauri::command]
pub fn set_todo_done(state: tauri::State<'_, crate::AppState>, id: i64, done: bool) -> Result<(), String> {
    state.db.set_todo_done(id, done).map_err(|e| e.to_string())
}
#[tauri::command]
pub fn delete_todo(state: tauri::State<'_, crate::AppState>, id: i64) -> Result<(), String> {
    state.db.delete_todo(id).map_err(|e| e.to_string())
}
#[tauri::command]
pub fn clear_done_todos(state: tauri::State<'_, crate::AppState>, list_id: String) -> Result<(), String> {
    state.db.clear_done_todos(&list_id).map_err(|e| e.to_string())
}
