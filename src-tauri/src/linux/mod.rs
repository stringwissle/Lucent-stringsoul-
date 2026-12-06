//! Linux desktop/session helpers. Uses XDG conventions rather than emulating Windows APIs.
use std::path::{Path, PathBuf};
fn env_path(key: &str) -> Option<PathBuf> { std::env::var_os(key).filter(|v| !v.is_empty()).map(PathBuf::from) }
pub fn config_home() -> PathBuf { env_path("XDG_CONFIG_HOME").unwrap_or_else(|| env_path("HOME").unwrap_or_else(|| PathBuf::from(".")).join(".config")) }
pub fn data_home() -> PathBuf { env_path("XDG_DATA_HOME").unwrap_or_else(|| env_path("HOME").unwrap_or_else(|| PathBuf::from(".")).join(".local/share")) }
pub fn state_home() -> PathBuf { env_path("XDG_STATE_HOME").unwrap_or_else(|| env_path("HOME").unwrap_or_else(|| PathBuf::from(".")).join(".local/state")) }
pub fn app_config_dir() -> PathBuf { config_home().join("lucent-stringsoul") }
pub fn app_data_dir() -> PathBuf { data_home().join("lucent-stringsoul") }
pub fn app_state_dir() -> PathBuf { state_home().join("lucent-stringsoul") }
pub fn session_type() -> String { std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unknown".into()) }
pub fn desktop_environment() -> String { std::env::var("XDG_CURRENT_DESKTOP").or_else(|_| std::env::var("DESKTOP_SESSION")).unwrap_or_else(|_| "unknown".into()) }
pub fn is_cinnamon_session() -> bool { desktop_environment().to_ascii_lowercase().contains("cinnamon") }
fn desktop_exec_arg(value: &str) -> String {
 let mut out = String::from("\"");
 for ch in value.chars() { match ch { '\\' | '"' | '$' => { out.push('\\'); out.push(ch); }, '%' => out.push_str("%%"), _ => out.push(ch) } }
 out.push('"'); out
}
fn autostart_path() -> PathBuf { config_home().join("autostart").join("lucent-stringsoul.desktop") }
/// Per-user XDG autostart. Does not edit system files or Cinnamon panel settings.
pub fn set_launch_at_login(enabled: bool) -> Result<(), String> {
 let path = autostart_path();
 if !enabled { return match std::fs::remove_file(&path) { Ok(()) => Ok(()), Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()), Err(e) => Err(format!("remove {}: {e}", path.display())) }; }
 let exe = std::env::current_exe().map_err(|e| format!("locate Lucent executable: {e}"))?;
 let contents = format!("[Desktop Entry]\nType=Application\nVersion=1.0\nName=Lucent StringSoul\nComment=Desktop widget dock\nExec={}\nTerminal=false\nX-GNOME-Autostart-enabled=true\n", desktop_exec_arg(&exe.to_string_lossy()));
 let parent = path.parent().ok_or_else(|| "autostart path has no parent".to_string())?;
 std::fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
 let tmp = path.with_extension("desktop.tmp");
 std::fs::write(&tmp, contents).map_err(|e| format!("write {}: {e}", tmp.display()))?;
 std::fs::rename(&tmp, &path).map_err(|e| format!("install {}: {e}", path.display()))
}
pub fn user_display_name() -> String { std::env::var("USER").or_else(|_| std::env::var("LOGNAME")).unwrap_or_default() }
pub fn is_build_output(exe: &Path) -> bool { exe.components().any(|c| { let n = c.as_os_str().to_string_lossy(); n == "target" || n == "debug" }) }
#[cfg(test)]
mod tests {
 use super::*;
 #[test] fn desktop_exec_quotes_special_characters() {
  assert_eq!(desktop_exec_arg("/tmp/Lucent App"), "\"/tmp/Lucent App\"");
  assert_eq!(desktop_exec_arg("/tmp/a\\b"), "\"/tmp/a\\\\b\"");
  assert_eq!(desktop_exec_arg("100%"), "\"100%%\"");
 }
 #[test] fn build_output_detection_checks_path_components() {
  assert!(is_build_output(Path::new("/home/user/project/target/release/lucent")));
  assert!(!is_build_output(Path::new("/home/user/apps/lucent")));
 }
}

/// Query the X11 server's screen geometries. This is read-only and does not alter panel/work-area state.
pub fn x11_screen_geometries() -> Result<Vec<(u16, u16)>, String> {
    use x11rb::connection::Connection;
    let (connection, _) = x11rb::connect(None).map_err(|e| format!("connect to X11 display: {e}"))?;
    let screens = connection.setup().roots.iter()
        .map(|screen| (screen.width_in_pixels, screen.height_in_pixels))
        .collect::<Vec<_>>();
    if screens.is_empty() { return Err("X11 server reported no screens".into()); }
    Ok(screens)
}
