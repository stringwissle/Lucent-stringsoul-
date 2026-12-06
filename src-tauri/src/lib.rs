//! Lucent shared crate entry points and native platform selection.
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
mod storage {
    #[path = "storage/db.rs"] pub mod db;
    #[path = "storage/media.rs"] pub mod media;
    #[path = "storage/settings.rs"] pub mod settings;
}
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
    if settings.launch_at_login && !linux::is_build_output(&std::env::current_exe().unwrap_or_default()) {
        let _ = linux::set_launch_at_login(true);
    }
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .manage(AppState { db, settings: RwLock::new(settings) })
        .invoke_handler(tauri::generate_handler![
            linux::commands::linux_host_snapshot, linux::commands::linux_screen_geometries,
            linux::commands::linux_user_display_name, linux::commands::linux_list_windows,
            linux::commands::linux_activate_window, linux::commands::linux_request_close_window,
            linux::commands::linux_process_snapshot, linux::commands::get_settings,
            linux::commands::update_settings, linux::commands::get_note, linux::commands::save_note,
            linux::commands::list_todos, linux::commands::add_todo, linux::commands::set_todo_done,
            linux::commands::delete_todo, linux::commands::clear_done_todos,
        ])
        .build(tauri::generate_context!())
        .expect("build Lucent Linux application");
    app.run(|_app, _event| {});
}
