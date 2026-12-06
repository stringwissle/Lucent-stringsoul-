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
