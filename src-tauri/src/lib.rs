//! Lucent shared crate entry points and native platform selection.
#[cfg(target_os = "windows")]
pub(crate) const TRAY_ID: &str = "lucent-tray";
#[cfg(target_os = "windows")] mod app_icon;
#[cfg(target_os = "windows")] mod commands;
#[cfg(target_os = "windows")] mod diagnostics;
#[cfg(target_os = "windows")] mod graphics;
#[cfg(target_os = "windows")] mod i18n;
#[cfg(target_os = "windows")] mod lru;
#[cfg(target_os = "windows")] mod providers;
#[cfg(target_os = "windows")] mod updater;
#[cfg(target_os = "windows")] mod win32;
#[cfg(target_os = "windows")] mod storage;
#[cfg(target_os = "windows")] mod windows_app;

#[cfg(target_os = "linux")]
#[path = "storage_linux.rs"]
mod storage;
#[cfg(target_os = "linux")] mod linux;

#[cfg(target_os = "windows")]
pub use windows_app::{
    refresh_tray_language, restore_and_quit, run, run_guardian, run_win_key_helper,
    AppState, GUARDIAN_FLAG, WINKEY_FLAG,
};

#[cfg(target_os = "linux")]
use parking_lot::RwLock;
#[cfg(target_os = "linux")]
use storage::{db::Db, settings::Settings};
#[cfg(target_os = "linux")]
pub struct AppState { pub db: Db, pub settings: RwLock<Settings> }

#[cfg(target_os = "linux")]
pub fn run() {
    let db = Db::open().expect("open Lucent SQLite database");
    let settings = Settings::load(&db);
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .manage(AppState { db, settings: RwLock::new(settings) })
        .invoke_handler(tauri::generate_handler![
            linux::commands::linux_host_snapshot, linux::commands::linux_screen_geometries,
            linux::commands::linux_user_display_name, linux::commands::linux_list_windows,
            linux::commands::linux_activate_window, linux::commands::linux_request_close_window,
            linux::commands::linux_process_snapshot, linux::commands::user_display_name, linux::commands::get_settings, linux::commands::get_providers,
            linux::commands::update_settings, linux::commands::get_note, linux::commands::save_note,
            linux::commands::list_todos, linux::commands::add_todo, linux::commands::set_todo_done,
            linux::commands::delete_todo, linux::commands::clear_done_todos,
            linux::commands::get_layout, linux::commands::save_layout,
            linux::commands::search_installed_apps, linux::commands::launch_app,
            linux::commands::linux_pinned_apps, linux::commands::linux_set_app_pinned,
            linux::commands::linux_session_action,
            linux::commands::activate_window,
            linux::commands::app_window_command, linux::commands::close_app_window,
            linux::commands::audio_state, linux::commands::audio_set_volume, linux::commands::audio_step,
            linux::commands::audio_set_mute, linux::commands::audio_set_device,
            linux::commands::get_audio_sessions, linux::commands::set_app_volume, linux::commands::set_app_mute,
            linux::commands::media_state, linux::commands::media_command, linux::commands::media_pause,
            linux::commands::media_seek, linux::commands::media_open_source,
            linux::commands::set_dock_position, linux::commands::snap_dock_to_cursor, linux::commands::get_dock_layout,
            linux::commands::notify_native, linux::commands::push_toast, linux::commands::restore_taskbar_and_quit,
            linux::commands::open_target, linux::commands::open_path, linux::commands::open_bug_report,
            linux::commands::overlay_ready, linux::commands::open_window, linux::commands::close_window,
        ])
        .build(tauri::generate_context!())
        .expect("build Lucent Linux application");
    app.run(|_app, _event| {});
}
