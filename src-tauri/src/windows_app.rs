use crate::{app_icon, diagnostics, graphics, providers, storage, win32};
use parking_lot::RwLock;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, RunEvent, WindowEvent};

use crate::i18n::{Lang, Text, tr};
use crate::storage::db::Db;
use storage::settings::Settings;
use crate::win32::sentinel::{self, SentinelEvent};
use win32::taskbar;
use win32::window_manager;

pub use win32::guardian::GUARDIAN_FLAG;
pub use win32::win_key::WINKEY_FLAG;

const TRAY_ID: &str = "lucent-tray";

/// Entry point of the out-of-process taskbar guardian (see win32/guardian.rs).
pub fn run_guardian(pid: u32) {
    win32::guardian::run(pid);
}

/// Entry point of the Windows key helper process (see win32/win_key.rs).
pub fn run_win_key_helper(args: &[String]) {
    win32::win_key::run_helper(args);
}

pub struct AppState {
    pub db: Db,
    pub settings: RwLock<Settings>,
}

/// Restore the native taskbar and exit the process.
pub fn restore_and_quit(app: &AppHandle, reason: &str) {
    win32::exit_log(&format!("quit: {reason}"));
    win32::win_key::set_enabled(app, None);
    taskbar::restore_for_exit();
    win32::arm_exit_watchdog();
    app.exit(0);
}

/// Emergency hotkey: native taskbar back, persist "native" mode, dock re-centered on primary/bottom.
fn emergency_restore(app: &AppHandle) {
    taskbar::restore();
    let state = app.state::<AppState>();
    {
        let mut settings = state.settings.write();
        settings.taskbar_mode = "native".into();
        settings.position = "bottom".into();
        settings.monitor = None;
        settings.monitor_pinned = false;
        // `taskbar::restore` gave the whole work area back: keep it that way.
        settings.window_overlap = "float".into();
        let _ = settings.save(&state.db);
    }
    let settings = state.settings.read().clone();
    let lang = Lang::parse(&settings.language);
    let _ = app.emit("settings:changed", &settings);
    window_manager::relayout_and_broadcast(app);
    window_manager::push_toast(
        app,
        serde_json::json!({
            "id": "emergency-restore",
            "title": tr(lang, Text::ToastTaskbarRestored),
            "subtitle": tr(lang, Text::ToastTaskbarRestoredSub),
            "kind": "system",
        }),
    );
}

fn tray_menu(app: &AppHandle, lang: Lang) -> tauri::Result<Menu<tauri::Wry>> {
    let settings_item = MenuItem::with_id(app, "settings", tr(lang, Text::TraySettings), true, None::<&str>)?;
    let widgets_item = MenuItem::with_id(app, "picker", tr(lang, Text::TrayAddWidgets), true, None::<&str>)?;
    let restore_item = MenuItem::with_id(app, "restore", tr(lang, Text::TrayRestore), true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", tr(lang, Text::TrayRestoreQuit), true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    Menu::with_items(app, &[&widgets_item, &settings_item, &separator, &restore_item, &quit_item])
}

fn build_tray(app: &AppHandle, lang: Lang) -> tauri::Result<()> {
    let menu = tray_menu(app, lang)?;
    let mut builder = TrayIconBuilder::with_id(TRAY_ID).tooltip("Lucent").menu(&menu);
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder
        .on_menu_event(|app, event| match event.id().as_ref() {
            // Menu events arrive on the main thread, where creating a window is safe.
            label @ ("settings" | "picker") => {
                if let Err(err) = window_manager::open_modal(app, label, None) {
                    eprintln!("[lucent] {err}");
                }
            }
            "restore" => emergency_restore(app),
            "quit" => restore_and_quit(app, "tray menu « Quitter »"),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

/// Re-label the tray menu after a language switch.
pub fn refresh_tray_language(app: &AppHandle, language: &str) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else { return };
    match tray_menu(app, Lang::parse(language)) {
        Ok(menu) => {
            let _ = tray.set_menu(Some(menu));
        }
        Err(err) => eprintln!("[lucent] could not rebuild the tray menu: {err}"),
    }
}

pub fn run() {
    diagnostics::mark_start();
    // A `tauri dev` build loads its pages from the Vite server. Relaunched without it (Windows
    // restoring apps at sign-in), every overlay would show a full-size "can't reach this page".
    #[cfg(not(feature = "custom-protocol"))]
    {
        // Vite binds `localhost`, which Node resolves to ::1 on Windows: probe IPv4 and IPv6.
        let vite_up = [std::net::SocketAddr::from(([127, 0, 0, 1], 1420)), std::net::SocketAddr::from((std::net::Ipv6Addr::LOCALHOST, 1420))]
            .iter()
            .any(|addr| std::net::TcpStream::connect_timeout(addr, std::time::Duration::from_millis(500)).is_ok());
        if !vite_up {
            return;
        }
    }

    // Invariant 4: refuse to start (and touch nothing) when another instance is running.
    let Some(instance_guard) = win32::acquire_single_instance() else {
        return;
    };
    // Before anything below opens %APPDATA%\lucent (taskbar state, db) or creates the WebView2 profile.
    storage::db::migrate_legacy_data();

    win32::install_crash_guards();
    taskbar::init();
    win32::guardian::spawn();

    // lucent's async work is a handful of HTTPS polls and short blocking commands: two workers
    // are plenty, and far cheaper than Tokio's default of one thread (and stack) per logical core.
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .max_blocking_threads(8)
        .thread_name("lucent-async")
        .enable_all()
        .build()
        .expect("build the async runtime");
    tauri::async_runtime::set(runtime.handle().clone());

    let db = Db::open().expect(r"open %APPDATA%\lucent\lucent.db");
    let settings = Settings::load(&db);
    // Autostart follows the setting (on for a fresh install) and is re-pointed at this exe on every
    // start, so a moved or renamed copy (lucent.exe -> Lucent.exe) keeps launching with Windows.
    // Builds run from cargo's `target\` (dev, e2e) never register implicitly; the Settings toggle still does.
    let build_output = std::env::current_exe().map(|p| p.components().any(|c| c.as_os_str().eq_ignore_ascii_case("target") || c.as_os_str().eq_ignore_ascii_case("debug"))).unwrap_or(true);
    if settings.launch_at_login && !build_output {
        let _ = win32::set_launch_at_login(true);
    }

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(AppState { db, settings: RwLock::new(settings) })
        // Image-frame widget files (read-only, our own file names only).
        .register_asynchronous_uri_scheme_protocol("wgmedia", |_ctx, request, responder| {
            let path = request.uri().path().to_string();
            std::thread::spawn(move || responder.respond(storage::media::response(&path)));
        })
        .register_asynchronous_uri_scheme_protocol("glass", |_ctx, request, responder| {
            let query = request.uri().query().unwrap_or("");
            let panel = query.split('&').any(|p| p == "panel=1");
            let dock = query.split('&').find_map(|p| p.strip_prefix("dock="));
            responder.respond(graphics::capture_response(panel, dock));
        })
        .invoke_handler(tauri::generate_handler![
            crate::commands::get_settings,
            crate::commands::update_settings,
            crate::commands::get_dock_layout,
            crate::commands::set_hit_regions,
            crate::commands::overlay_ready,
            crate::commands::snap_dock_to_cursor,
            crate::commands::set_dock_position,
            crate::commands::set_taskbar_mode,
            crate::commands::restore_taskbar_and_quit,
            crate::commands::open_window,
            crate::commands::close_window,
            crate::commands::push_toast,
            crate::commands::toast_take_pending,
            crate::commands::toast_idle,
            crate::commands::set_telemetry_demand,
            crate::commands::set_glass_rect,
            crate::commands::get_glass_status,
            crate::commands::user_display_name,
            crate::commands::set_menu_backdrop,
            crate::commands::list_apps,
            crate::commands::pin_app,
            crate::commands::unpin_app,
            crate::commands::pin_paths,
            crate::commands::pick_program,
            crate::commands::shelf_drag,
            crate::commands::get_app_icon,
            crate::commands::activate_window,
            crate::commands::genie_prepare,
            crate::commands::preview_window_animation,
            crate::commands::launch_app,
            crate::commands::open_files_with,
            crate::commands::set_dock_icon_rects,
            crate::commands::open_target,
            crate::commands::search_installed_apps,
            crate::commands::audio_state,
            crate::commands::audio_set_volume,
            crate::commands::audio_step,
            crate::commands::audio_set_mute,
            crate::commands::audio_set_device,
            crate::commands::get_audio_sessions,
            crate::commands::set_app_volume,
            crate::commands::set_app_mute,
            crate::commands::get_tray_icons,
            crate::commands::tray_icon_action,
            crate::commands::complete_path,
            crate::commands::open_path,
            crate::commands::get_brightness,
            crate::commands::set_brightness,
            crate::commands::account_status,
            crate::commands::account_login,
            crate::commands::media_state,
            crate::commands::media_command,
            crate::commands::media_pause,
            crate::commands::media_open_source,
            crate::commands::get_screen_time,
            crate::commands::set_radio,
            crate::commands::set_hotspot,
            crate::commands::power_action,
            crate::commands::open_winx_item,
            crate::commands::get_app_window_previews,
            crate::commands::focus_app_window,
            crate::commands::close_app_window,
            crate::commands::set_win_key_search,
            crate::commands::winkey_ack,
            crate::commands::check_for_update,
            crate::commands::keyboard_layouts,
            crate::commands::set_keyboard_layout,
            crate::commands::get_providers,
            crate::commands::refresh_provider,
            crate::commands::set_secret,
            crate::commands::get_secret_names,
            crate::commands::geocode_city,
            crate::commands::search_mawaqit_mosques,
            crate::commands::fetch_mawaqit_timings,
            crate::commands::notify_native,
            crate::commands::add_local_event,
            crate::commands::delete_local_event,
            crate::commands::get_layout,
            crate::commands::save_layout,
            crate::commands::get_note,
            crate::commands::save_note,
            crate::commands::list_todos,
            crate::commands::add_todo,
            crate::commands::set_todo_done,
            crate::commands::delete_todo,
            crate::commands::clear_done_todos,
            crate::commands::clipboard_list,
            crate::commands::clipboard_paste,
            crate::commands::clipboard_pin,
            crate::commands::clipboard_delete,
            crate::commands::clipboard_clear,
            crate::commands::media_seek,
            crate::commands::system_details,
            crate::commands::clear_ram,
            crate::commands::mic_state,
            crate::commands::mic_set_mute,
            crate::commands::top_processes,
            crate::commands::recent_files,
            crate::commands::open_recent,
            crate::commands::sun_times,
            crate::commands::usb_drives,
            crate::commands::usb_eject,
            crate::commands::media_frame_save,
            crate::commands::media_frame_delete,
            crate::commands::wifi_networks,
            crate::commands::wifi_connect,
            crate::commands::wifi_disconnect,
            crate::commands::bluetooth_devices,
            crate::commands::bluetooth_pair,
            crate::commands::bluetooth_nearby,
            crate::commands::virtual_desktops,
            crate::commands::switch_desktop,
            crate::commands::app_window_command,
            crate::commands::set_live_thumbnails,
            crate::commands::hung_apps,
            crate::commands::end_hung_app,
            crate::commands::end_app_task,
            crate::commands::bug_report_snapshot,
            crate::commands::open_bug_report,
            crate::commands::save_bug_report,
            crate::commands::report_client_error,
            crate::commands::report_action,
            crate::commands::launch_app_admin,
            crate::commands::uninstall_app,
            crate::commands::app_recent_files,
            crate::commands::browser_profiles,
            crate::commands::launch_browser_profile,
            crate::commands::shelf_list,
            crate::commands::shelf_add,
            crate::commands::shelf_remove,
            crate::commands::shelf_open,
            crate::commands::shelf_copy,
            crate::commands::export_recipe,
            crate::commands::search_hotkey_status,
            crate::commands::launch_new_window,
        ])
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                // Picker / settings are created on demand and simply close (their webview is
                // destroyed with them). Closing the dock or toast overlay (Alt+F4, `taskkill`)
                // quits, restoring the taskbar first.
                if window_manager::modal_spec(window.label(), Lang::Fr).is_none() {
                    api.prevent_close();
                    restore_and_quit(window.app_handle(), &format!("close requested on the {} window (Alt+F4 / WM_CLOSE / taskkill)", window.label()));
                }
            }
            // Settings refracts the desktop behind it: the capture follows the window.
            WindowEvent::Moved(_) | WindowEvent::Resized(_) if window.label() == "settings" => window_manager::track_panel(window),
            WindowEvent::Destroyed if window.label() == "toast" => window_manager::on_toast_destroyed(window.app_handle()),
            WindowEvent::Destroyed => {
                if window_manager::modal_spec(window.label(), Lang::Fr).is_some() {
                    window_manager::on_modal_destroyed(window.label());
                }
            }
            _ => {}
        })
        .setup(|app| {
            let handle = app.handle().clone();
            let settings = handle.state::<AppState>().settings.read().clone();

            // The taskbar mode is applied by the dock page's first `overlay_ready`, never before: a dock that never came up
            // (broken WebView2, GPU) left the PC with neither taskbar nor Start, again after every reboot (autostart).
            // A Lucent killed before its guardian ran may have left its reserved bands behind.
            win32::appbar::repair_from_persisted();
            win32::sentinel::set_search_hotkey(settings.search_hotkey);

            window_manager::layout_windows(&handle);
            // The toast window is created by the first toast (`window_manager::push_toast`).
            if let Some(window) = handle.get_webview_window("dock") {
                // Shown by `overlay_ready` once the webview painted.
                window_manager::prepare_overlay(&window);
            }
            // Fallback: never leave the user without a dock if the frontend fails to report. The taskbar stays as it is then.
            let ready_handle = handle.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(30));
                if !window_manager::dock_reported() {
                    win32::exit_log("the dock page did not come up within 30 s: the taskbar is left as it is");
                }
                let h = ready_handle.clone();
                let _ = ready_handle.run_on_main_thread(move || window_manager::mark_overlay_ready(&h, "dock"));
            });

            let sentinel_handle = handle.clone();
            sentinel::start(Box::new(move |event| match event {
                SentinelEvent::EmergencyRestore => {
                    diagnostics::action("hotkey", "Ctrl+Alt+Shift+R: taskbar restored");
                    emergency_restore(&sentinel_handle)
                }
                SentinelEvent::SessionEnding => {
                    win32::exit_log("session ending (logoff / shutdown)");
                    taskbar::restore();
                }
                SentinelEvent::CloseRequested => restore_and_quit(&sentinel_handle, "WM_CLOSE on the sentinel (graceful taskkill)"),
                SentinelEvent::TaskbarRecreated => {
                    diagnostics::action("system", "Explorer restarted (taskbar recreated)");
                    taskbar::reapply();
                    win32::appbar::explorer_restarted();
                }
                SentinelEvent::BugReportHotkey => {
                    let h = sentinel_handle.clone();
                    std::thread::spawn(move || diagnostics::open_report(&h, "hotkey"));
                }
                SentinelEvent::SearchHotkey => {
                    diagnostics::action("hotkey", "search hotkey");
                    let h = sentinel_handle.clone();
                    std::thread::spawn(move || window_manager::summon_search(&h));
                }
                SentinelEvent::DevicesChanged => {
                    let _ = window_manager::emit_to_docks(&sentinel_handle, "usb:changed", ());
                }
                SentinelEvent::BrightnessChanged(percent) => {
                    let _ = sentinel_handle.emit("brightness:changed", percent);
                }
                SentinelEvent::ForegroundChanged(hwnd) => {
                    // Alt+Tab / Win key out of a fullscreen game: re-evaluate the dock right now.
                    window_manager::notify_foreground_changed();
                    let _ = window_manager::emit_to_docks(&sentinel_handle, "apps:foreground", hwnd as i64);
                }
            }));

            win32::genie::set_style(&settings.window_animation_style, &settings.window_animation_speed);
            win32::genie::set_title_bar_hook(settings.macos_window_animation);
            win32::os::set_eco_setting(settings.eco_mode);
            window_manager::start_hit_testing();
            window_manager::start_fullscreen_watch(handle.clone());
            graphics::start(handle.clone());
            graphics::configure(&handle, settings.uses_glass_capture(), settings.capture_visible, settings.glass_all_monitors);
            win32::memory::start();
            win32::media_smtc::start(handle.clone());
            win32::audio::start(handle.clone());
            if let Some(pins) = handle.state::<AppState>().db.kv_get("pinned_apps").and_then(|j| serde_json::from_str(&j).ok()) {
                win32::apps_enum::set_pins(pins);
            }
            let snapshot = handle
                .state::<AppState>()
                .db
                .kv_get("app_index")
                .and_then(|json| serde_json::from_str(&json).ok())
                .unwrap_or_default();
            let index_handle = handle.clone();
            win32::app_search::start(snapshot, move |hits| {
                if let Ok(json) = serde_json::to_string(hits) {
                    let _ = index_handle.state::<AppState>().db.kv_set("app_index", &json);
                }
                let _ = index_handle.emit("apps-index-updated", hits.len());
            });
            win32::screen_time::start(handle.clone());
            win32::telemetry::start(handle.clone());
            providers::api_poller::start(handle.clone());
            build_tray(&handle, Lang::parse(&settings.language))?;
            app_icon::apply(&handle);
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("build lucent");

    app.run(|_app, event| {
        if let RunEvent::ExitRequested { .. } | RunEvent::Exit = event {
            if matches!(event, RunEvent::Exit) {
                win32::exit_log("run loop exit");
                // Global hooks go before the process: each is removed on the thread that set it.
                win32::genie::set_title_bar_hook(false);
                win32::win_key::set_enabled(_app, None);
                sentinel::stop();
            }
            taskbar::restore_for_exit();
            win32::arm_exit_watchdog();
        }
    });

    taskbar::restore();
    runtime.shutdown_background();
    drop(instance_guard);
}

