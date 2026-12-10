//! Tauri command adapters for Linux-native host services.
//! These commands are registered by the Linux application entry point once the shared
//! command surface is split from the Windows lifecycle.
use super::{processes, windows};
use serde::Serialize;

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
pub fn update_settings(app:tauri::AppHandle,state: tauri::State<'_, crate::AppState>, mut settings: crate::storage::settings::Settings) -> Result<crate::storage::settings::Settings, String> {
    use tauri::Manager;
    settings.cap_custom_css();
    settings.taskbar_mode = "native".into();
    settings.win_key_menu = false;
    settings.win_key_search = false;
    let previous=state.settings.read().clone();
    let launch_changed = previous.launch_at_login != settings.launch_at_login;
    let geometry_changed=previous.position!=settings.position || previous.full_width!=settings.full_width || previous.dock_offset!=settings.dock_offset;
    settings.save(&state.db).map_err(|e| e.to_string())?;
    if launch_changed { super::set_launch_at_login(settings.launch_at_login)?; }
    *state.settings.write() = settings.clone();
    if geometry_changed {
        if let Some(window)=app.get_webview_window("dock"){
            position_dock_window(&window,&settings)?;
            use tauri::Emitter;
            app.emit("dock:layout", dock_layout(&window,&settings)?).map_err(|e|e.to_string())?;
        }
    }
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



/// Return user-pinned XDG applications, ignoring entries that are no longer installed.
fn pinned_app_paths(state: &crate::AppState) -> Vec<String> {
    state.db.kv_get("linux_pinned_apps")
        .and_then(|json| serde_json::from_str::<Vec<String>>(&json).ok())
        .unwrap_or_default()
}

fn pinned_app_entries(state: &crate::AppState) -> Vec<super::apps::AppHit> {
    let paths = pinned_app_paths(state);
    super::apps::search_installed_apps("")
        .into_iter()
        .filter(|app| paths.iter().any(|path| path == &app.path))
        .collect()
}

#[tauri::command]
pub fn linux_pinned_apps(state: tauri::State<'_, crate::AppState>) -> Vec<super::apps::AppHit> {
    pinned_app_entries(&state)
}

#[tauri::command]
pub fn linux_set_app_pinned(
    state: tauri::State<'_, crate::AppState>,
    path: String,
    pinned: bool,
) -> Result<Vec<super::apps::AppHit>, String> {
    let installed = super::apps::search_installed_apps("");
    if pinned && !installed.iter().any(|app| app.path == path) {
        return Err("only an installed XDG application can be pinned".into());
    }
    let mut paths = pinned_app_paths(&state);
    if pinned {
        if !paths.iter().any(|existing| existing == &path) { paths.push(path); }
    } else {
        paths.retain(|existing| existing != &path);
    }
    let json = serde_json::to_string(&paths).map_err(|e| e.to_string())?;
    state.db.kv_set("linux_pinned_apps", &json).map_err(|e| e.to_string())?;
    Ok(pinned_app_entries(&state))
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


fn x11_workarea()->Option<(i32,i32,u32,u32)>{
 use x11rb::{connection::Connection,protocol::xproto::ConnectionExt};
 let (connection,screen_index)=x11rb::connect(None).ok()?;
 let root=connection.setup().roots.get(screen_index)?.root;
 let cardinal: u32 = x11rb::protocol::xproto::AtomEnum::CARDINAL.into();
 let current_atom=connection.intern_atom(false,b"_NET_CURRENT_DESKTOP").ok()?.reply().ok()?.atom;
 let current=connection.get_property(false,root,current_atom,cardinal,0,1).ok()?.reply().ok()?.value32()?.next().unwrap_or(0);
 let workarea_atom=connection.intern_atom(false,b"_NET_WORKAREA").ok()?.reply().ok()?.atom;
 let reply=connection.get_property(false,root,workarea_atom,cardinal,current.saturating_mul(4),4).ok()?.reply().ok()?;
 let values=reply.value32()?.take(4).collect::<Vec<_>>();
 if values.len()!=4{return None;}
 Some((values[0] as i32,values[1] as i32,values[2],values[3]))
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinuxDockLayout {
    pub position: String,
    pub dock_height: f64,
    pub popover_space: f64,
    pub edge_margin: f64,
    pub scale_factor: f64,
    pub monitor_name: Option<String>,
}

fn dock_layout(
    window: &tauri::WebviewWindow,
    settings: &crate::storage::settings::Settings,
) -> Result<LinuxDockLayout, String> {
    let monitor = window.current_monitor()
        .map_err(|e| format!("read dock monitor: {e}"))?
        .or(window.primary_monitor().map_err(|e| format!("read primary monitor: {e}"))?);
    let scale_factor = monitor.as_ref().map(|m| m.scale_factor()).unwrap_or(1.0).max(0.5);
    Ok(LinuxDockLayout {
        position: settings.position.clone(),
        dock_height: settings.dock_height(),
        popover_space: 240.0,
        edge_margin: settings.edge_offset(),
        scale_factor,
        monitor_name: None,
    })
}

#[tauri::command]
pub fn get_dock_layout(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, crate::AppState>,
) -> Result<LinuxDockLayout, String> {
    dock_layout(&window, &state.settings.read())
}

fn position_dock_window(window:&tauri::WebviewWindow,settings:&crate::storage::settings::Settings)->Result<(),String>{
 let monitor=window.current_monitor().map_err(|e|format!("read current monitor: {e}"))?
  .or(window.primary_monitor().map_err(|e|format!("read primary monitor: {e}"))?);
 if let Some(monitor)=monitor{
  let scale=monitor.scale_factor().max(0.5);
  let screen=*monitor.size();
  let origin=*monitor.position();
  // Use full monitor bounds: Lucent overlays the existing Cinnamon panel while running.
  // Cinnamon's settings and panel files are never changed; closing Lucent reveals the panel.
  let screen_width=screen.width.max(1);
  let screen_height=screen.height.max(1);
  let full_width=settings.full_width && matches!(settings.position.as_str(),"top"|"bottom");
  let desired_width:f64=if full_width{screen_width as f64/scale}else if matches!(settings.position.as_str(),"left"|"right"){540.0}else{1200.0};
  let desired_height:f64=if matches!(settings.position.as_str(),"left"|"right"){1200.0}else{540.0};
  let logical_width=desired_width.min(screen_width as f64/scale);
  let logical_height=desired_height.min(screen_height as f64/scale);
  let width=(logical_width*scale).round().max(1.0) as u32;
  let height=(logical_height*scale).round().max(1.0) as u32;
  window.set_size(tauri::LogicalSize::new(logical_width,logical_height)).map_err(|e|e.to_string())?;
  let offset=if full_width{0}else{(settings.dock_offset.max(0.0)*scale).round() as i32};
  let x=match settings.position.as_str(){
   "left"=>origin.x+offset,
   "right"=>origin.x+screen_width as i32-width as i32-offset,
   _=>origin.x+(screen_width as i32-width as i32)/2,
  };
  let y=match settings.position.as_str(){
   "top"=>origin.y+offset,
   "bottom"=>origin.y+screen_height as i32-height as i32-offset,
   _=>origin.y+(screen_height as i32-height as i32)/2,
  };
  window.set_position(tauri::PhysicalPosition::new(x,y)).map_err(|e|e.to_string())?;
 }
 Ok(())
}
/// Reveal and position the dock after its webview has initialized.
#[tauri::command]
pub fn overlay_ready(app:tauri::AppHandle,window:tauri::WebviewWindow,state:tauri::State<'_,crate::AppState>)->Result<(),String>{
 use tauri::Emitter;
 let settings=state.settings.read().clone();
 position_dock_window(&window,&settings)?;
 app.emit("dock:layout",dock_layout(&window,&settings)?).map_err(|e|e.to_string())?;
 window.show().map_err(|e|format!("show Lucent dock: {e}"))
}

/// Change the dock edge without modifying Cinnamon panel settings.
#[tauri::command]
pub fn set_dock_position(app:tauri::AppHandle,state:tauri::State<'_,crate::AppState>,position:String)->Result<(),String>{
 use tauri::{Emitter,Manager};
 if !matches!(position.as_str(),"bottom"|"top"|"left"|"right"){return Err(format!("invalid dock position: {position}"));}
 let mut settings=state.settings.read().clone();
 settings.position=position.clone();
 settings.save(&state.db).map_err(|e|e.to_string())?;
 *state.settings.write()=settings.clone();
 if let Some(window)=app.get_webview_window("dock"){
  position_dock_window(&window,&settings)?;
  app.emit("dock:layout",dock_layout(&window,&settings)?).map_err(|e|e.to_string())?;
 }
 app.emit("dock:position-changed",position).map_err(|e|e.to_string())?;
 app.emit("settings:changed",settings).map_err(|e|e.to_string())
}

/// Snap to the upper or lower edge according to the current X11 pointer location.
#[tauri::command]
pub fn snap_dock_to_cursor(app:tauri::AppHandle,state:tauri::State<'_,crate::AppState>)->Result<String,String>{
 use x11rb::{connection::Connection,protocol::xproto::ConnectionExt};
 let (connection,screen_index)=x11rb::connect(None).map_err(|e|format!("connect to X11: {e}"))?;
 let screen=connection.setup().roots.get(screen_index).ok_or("X11 screen unavailable")?;
 let pointer=connection.query_pointer(screen.root).map_err(|e|e.to_string())?.reply().map_err(|e|e.to_string())?;
 let position=if pointer.root_y<(screen.height_in_pixels/2) as i16{"top"}else{"bottom"};
 set_dock_position(app,state,position.to_string())?;
 Ok(position.into())
}

/// Create a user-facing auxiliary Lucent window. Only known labels are accepted.
#[tauri::command]
pub fn open_window(app:tauri::AppHandle,label:String,tab:Option<String>)->Result<(),String>{
 use tauri::Manager;
 let (title,width,height)=match label.as_str(){
  "picker"=>("Lucent Widgets",760.0,680.0),
  "settings"=>("Lucent Settings",1120.0,780.0),
  "setup"=>("Lucent Setup",900.0,720.0),
  "mini-player"=>("Lucent Mini Player",360.0,100.0),
  "toast"=>("Lucent Notifications",420.0,220.0),
  "launcher"=>("Lucent StringSoul — Applications",960.0,700.0),
  _=>return Err(format!("unsupported Lucent window label: {label}")),
 };
 if let Some(existing)=app.get_webview_window(&label){
  existing.show().map_err(|e|format!("show {label} window: {e}"))?;
  existing.set_focus().map_err(|e|format!("focus {label} window: {e}"))?;
  if let Some(tab)=tab{
   use tauri::Emitter;
   app.emit("settings:navigate",tab).map_err(|e|format!("navigate settings: {e}"))?;
  }
  return Ok(());
 }
 let mut url=format!("index.html?window={label}");
 if let Some(tab)=tab{
  let safe=tab.chars().filter(|c|c.is_ascii_alphanumeric()||*c=='-'||*c=='_').collect::<String>();
  if !safe.is_empty(){url.push_str("&tab=");url.push_str(&safe);}
 }
 let window=tauri::WebviewWindowBuilder::new(&app,&label,tauri::WebviewUrl::App(url.into()))
  .title(title).inner_size(width,height).decorations(false).transparent(true)
  .always_on_top(true).skip_taskbar(true).resizable(false).visible(false).build()
  .map_err(|e|format!("create {label} window: {e}"))?;
 window.center().map_err(|e|format!("center {label} window: {e}"))?;
 window.show().map_err(|e|format!("show {label} window: {e}"))?;
 window.set_focus().map_err(|e|format!("focus {label} window: {e}"))
}

/// Auxiliary windows may close; the main dock and the Cinnamon desktop are never closed by this command.
#[tauri::command]
pub fn close_window(app:tauri::AppHandle,label:String)->Result<(),String>{
 use tauri::Manager;
 if !matches!(label.as_str(),"picker"|"settings"|"setup"|"mini-player"|"toast"|"launcher"){
  return Err(format!("refusing to close protected window: {label}"));
 }
 if let Some(window)=app.get_webview_window(&label){
  window.close().map_err(|e|format!("close {label} window: {e}"))?;
 }
 Ok(())
}


/// No Linux provider pollers are registered yet; return an empty collection rather than
/// allowing the shared frontend's initial provider query to reject as an unknown command.
#[tauri::command]
pub fn get_providers() -> Vec<serde_json::Value> { Vec::new() }


/// Send a native FreeDesktop notification through the desktop notification service.
#[tauri::command]
pub fn notify_native(app:tauri::AppHandle,title:String,body:String)->Result<(),String>{
 use tauri_plugin_notification::NotificationExt;
 app.notification().builder().title(title).body(body).show()
  .map_err(|e|format!("send Linux desktop notification: {e}"))
}

/// The shared toast contract maps to a native Linux notification. Rich Windows toast actions
/// are not fabricated; only the title and body are presented by the desktop notification service.
#[tauri::command]
pub fn push_toast(app:tauri::AppHandle,spec:serde_json::Value)->Result<(),String>{
 let title=spec.get("title").and_then(|v|v.as_str()).unwrap_or("Lucent StringSoul").to_string();
 let body=spec.get("subtitle").and_then(|v|v.as_str()).unwrap_or("").to_string();
 notify_native(app,title,body)
}

/// Linux has no taskbar to restore: this legacy frontend action simply exits Lucent.
#[tauri::command]
pub fn restore_taskbar_and_quit(app:tauri::AppHandle){
 app.exit(0);
}


/// Run one of the session manager's native actions and retain useful diagnostics.
fn run_session_command(program: &str, args: &[&str]) -> Result<(), String> {
    let output = std::process::Command::new(program).args(args).output()
        .map_err(|error| format!("could not start {program}: {error}"))?;
    if output.status.success() { return Ok(()); }
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    Err(if stderr.is_empty() {
        format!("{program} exited with {}", output.status)
    } else {
        format!("{program}: {stderr}")
    })
}

/// Use Cinnamon's own session manager first for logout/restart/shutdown so desktop-session
/// inhibitors and the user's session are handled correctly. systemd-logind is the fallback.
/// Locking delegates to cinnamon-screensaver without changing any screensaver preferences.
#[tauri::command]
pub fn linux_session_action(action: String) -> Result<(), String> {
    let result = match action.as_str() {
        "logout" => run_session_command("cinnamon-session-quit", &["--logout", "--no-prompt"]),
        "lock" => run_session_command("cinnamon-screensaver-command", &["--lock"])
            .or_else(|_| run_session_command("loginctl", &["lock-session"])),
        "suspend" => run_session_command("loginctl", &["suspend"]),
        "restart" => run_session_command("cinnamon-session-quit", &["--reboot", "--no-prompt"])
            .or_else(|_| run_session_command("loginctl", &["reboot"])),
        "shutdown" => run_session_command("cinnamon-session-quit", &["--power-off", "--no-prompt"])
            .or_else(|_| run_session_command("loginctl", &["poweroff"])),
        _ => return Err(format!("unsupported Linux session action: {action}")),
    };
    result.map_err(|error| format!("Linux {action} action failed: {error}"))
}

fn gio_open(target:&str)->Result<(),String>{
 let output=std::process::Command::new("gio").args(["open",target]).output()
  .map_err(|e|format!("GIO desktop opener is unavailable: {e}"))?;
 if !output.status.success(){return Err(format!("GIO could not open target: {}",String::from_utf8_lossy(&output.stderr).trim()));}
 Ok(())
}

/// Open a web or mail URI with the user's configured Linux desktop application.
#[tauri::command]
pub fn open_target(target:String)->Result<(),String>{
 if !(target.starts_with("https://")||target.starts_with("http://")||target.starts_with("mailto:")){
  return Err("Only http, https, and mailto targets can be opened externally.".into());
 }
 gio_open(&target)
}

/// Open a local file or directory using the user's XDG default application.
#[tauri::command]
pub fn open_path(path:String)->Result<(),String>{
 let canonical=std::fs::canonicalize(&path).map_err(|e|format!("resolve path: {e}"))?;
 let target=canonical.to_str().ok_or("path is not valid UTF-8")?;
 gio_open(target)
}

#[tauri::command]
pub fn open_bug_report()->Result<(),String>{
 open_target("https://github.com/stringwissle/Lucent-stringsoul-/issues".into())
}
