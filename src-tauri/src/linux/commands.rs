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
pub fn get_note(state: tauri::State<'_, crate::AppState>, id: String) -> String {
    state.db.get_note(&id)
}
#[tauri::command]
pub fn save_note(state: tauri::State<'_, crate::AppState>, id: String, content: String) -> Result<(), String> {
    state.db.save_note(&id, &content).map_err(|e| e.to_string())
}
#[tauri::command]
pub fn list_todos(state: tauri::State<'_, crate::AppState>, list: String) -> Result<Vec<crate::storage::db::Todo>, String> {
    state.db.list_todos(&list).map_err(|e| e.to_string())
}
#[tauri::command]
pub fn add_todo(state: tauri::State<'_, crate::AppState>, list: String, text: String) -> Result<Vec<crate::storage::db::Todo>, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("todo text is empty".into());
    }
    state.db.add_todo(&list, text).map_err(|e| e.to_string())?;
    state.db.list_todos(&list).map_err(|e| e.to_string())
}
#[tauri::command]
pub fn set_todo_done(state: tauri::State<'_, crate::AppState>, list: String, id: i64, done: bool) -> Result<Vec<crate::storage::db::Todo>, String> {
    state.db.set_todo_done(id, done).map_err(|e| e.to_string())?;
    state.db.list_todos(&list).map_err(|e| e.to_string())
}
#[tauri::command]
pub fn delete_todo(state: tauri::State<'_, crate::AppState>, list: String, id: i64) -> Result<Vec<crate::storage::db::Todo>, String> {
    state.db.delete_todo(id).map_err(|e| e.to_string())?;
    state.db.list_todos(&list).map_err(|e| e.to_string())
}
#[tauri::command]
pub fn clear_done_todos(state: tauri::State<'_, crate::AppState>, list: String) -> Result<Vec<crate::storage::db::Todo>, String> {
    state.db.clear_done_todos(&list).map_err(|e| e.to_string())?;
    state.db.list_todos(&list).map_err(|e| e.to_string())
}

/// Shared widget layout is persisted in the same SQLite key/value store on both platforms.
#[tauri::command]
pub fn get_layout(state: tauri::State<'_, crate::AppState>) -> Option<serde_json::Value> {
    state.db.kv_get("layout").and_then(|json| serde_json::from_str(&json).ok())
}

#[tauri::command]
pub fn save_layout(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    state: tauri::State<'_, crate::AppState>,
    layout: serde_json::Value,
) -> Result<(), String> {
    if !layout.is_array() {
        return Err("layout must be an array".into());
    }
    let json = serde_json::to_string(&layout).map_err(|e| e.to_string())?;
    state.db.kv_set("layout", &json).map_err(|e| e.to_string())?;
    use tauri::Emitter;
    app.emit("layout:changed", serde_json::json!({ "source": window.label(), "layout": layout }))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn user_display_name() -> String {
    super::user_display_name()
}


#[tauri::command]
pub fn search_installed_apps(query: String) -> Vec<super::apps::AppHit> {
    super::apps::search_installed_apps(&query)
}

#[tauri::command]
pub fn launch_app(path: String) -> Result<(), String> {
    super::apps::launch_app(&path)
}


/// Frontend-compatible window activation. Linux uses the window manager's EWMH
/// activation request; Windows-only Genie animation metadata has no Linux analogue.
#[tauri::command]
pub fn activate_window(hwnd: u32, icon: Option<[i32; 4]>) -> Result<(), String> {
    let _ = icon;
    super::windows::activate_window(hwnd)
}


/// Linux equivalent of the shared minimize/maximize command, delegated to EWMH.
#[tauri::command]
pub fn app_window_command(hwnd: u32, action: String) -> Result<(), String> {
    super::windows::app_window_command(hwnd, &action)
}

/// Gracefully request closure through the X11 window manager.
#[tauri::command]
pub fn close_app_window(hwnd: u32) -> Result<(), String> {
    super::windows::request_close_window(hwnd)
}


// Native Linux audio: PipeWire wpctl, with pactl fallback.
#[tauri::command]
pub fn audio_state() -> Result<super::audio::AudioState,String> { super::audio::state() }
#[tauri::command]
pub fn audio_set_volume(volume:u32) -> Result<super::audio::AudioState,String> { super::audio::set_volume(volume) }
#[tauri::command]
pub fn audio_step(delta:i32) -> Result<super::audio::AudioState,String> { super::audio::step(delta) }
#[tauri::command]
pub fn audio_set_mute(muted:Option<bool>) -> Result<super::audio::AudioState,String> { super::audio::set_mute(muted) }
#[tauri::command]
pub fn audio_set_device(id:String) -> Result<super::audio::AudioState,String> { super::audio::set_device(&id) }
#[tauri::command]
pub fn get_audio_sessions() -> Result<Vec<serde_json::Value>,String> {
 Err("Per-application volume sessions are not yet supported by the Linux audio backend.".into())
}
#[tauri::command]
pub fn set_app_volume(_pid:u32,_volume:u8) -> Result<Vec<serde_json::Value>,String> {
 Err("Per-application volume control is not yet supported by the Linux audio backend.".into())
}
#[tauri::command]
pub fn set_app_mute(_pid:u32,_muted:bool) -> Result<Vec<serde_json::Value>,String> {
 Err("Per-application mute control is not yet supported by the Linux audio backend.".into())
}

// MPRIS media control over the user's D-Bus session bus.
#[tauri::command]
pub fn media_state() -> super::media::MediaState { super::media::state() }
#[tauri::command]
pub fn media_command(action:String) -> Result<(),String> { super::media::command(&action) }
#[tauri::command]
pub fn media_pause() -> Result<(),String> { super::media::command("pause") }
#[tauri::command]
pub fn media_seek(position_ms:i64) -> Result<(),String> { super::media::seek(position_ms) }
#[tauri::command]
pub fn media_open_source() -> Result<String,String> {
 Err("Opening or focusing another media player's window is not exposed by the MPRIS protocol.".into())
}
