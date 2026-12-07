//! Linux application discovery and launch through the XDG/GIO desktop-entry model.
//! No Windows Start Menu, registry, shortcut, or shell-command emulation is used.
use once_cell::sync::Lazy;\nuse base64::Engine as _;
use parking_lot::RwLock;
use serde::Serialize;
use std::{collections::HashMap, fs, path::{Path, PathBuf}, process::Command, time::{Duration, Instant}};

/// Desktop entries are expensive to rediscover on every launcher keystroke. Keep a short-lived
/// process-local catalog; XDG installs/removals appear automatically after the 30-second TTL.
static APP_CATALOG: Lazy<RwLock<Option<(Instant, Vec<AppHit>)>>> = Lazy::new(|| RwLock::new(None));

#[derive(Debug, Clone, Serialize)]
pub struct AppHit {
    pub name: String,
    pub path: String,
    pub kind: &'static str,
    pub folder: Option<String>,
    /// Resolved absolute icon file from the current XDG icon theme, when available.
    pub icon: Option<String>,
}

fn applications_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let data_home = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
    if let Some(home) = data_home { dirs.push(home.join("applications")); }
    if let Some(dirs_env) = std::env::var_os("XDG_DATA_DIRS") {
        dirs.extend(std::env::split_paths(&dirs_env).map(|p| p.join("applications")));
    } else {
        dirs.push(PathBuf::from("/usr/local/share/applications"));
        dirs.push(PathBuf::from("/usr/share/applications"));
    }
    dirs
}

fn desktop_fields(contents: &str) -> HashMap<String, String> {
    let mut in_entry = false;
    let mut fields = HashMap::new();
    for line in contents.lines().map(str::trim) {
        if line.starts_with('[') && line.ends_with(']') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_entry || line.is_empty() || line.starts_with('#') { continue; }
        if let Some((key, value)) = line.split_once('=') {
            // Prefer the unlocalized key. Localized variants are only fallback labels.
            if !key.contains('[') { fields.insert(key.to_string(), value.to_string()); }
        }
    }
    fields
}

/// Resolve the desktop entry's Icon key to an actual file. Linux desktop entries usually
/// store a theme name rather than a path, so search user and system XDG icon roots.
fn resolve_icon(icon: Option<&String>) -> Option<String> {
    let raw = icon?.trim();
    if raw.is_empty() { return None; }
    let direct = Path::new(raw);
    if direct.is_absolute() && direct.is_file() { return Some(direct.to_string_lossy().into_owned()); }
    let name = Path::new(raw).file_name()?.to_string_lossy().into_owned();
    let candidates = if Path::new(&name).extension().is_some() { vec![name] }
        else { ["png", "svg", "xpm", "webp"].into_iter().map(|ext| format!("{name}.{ext}")).collect() };
    let mut roots = Vec::new();
    if let Some(home) = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share"))) {
        roots.push(home.join("icons"));
    }
    let data_dirs = std::env::var_os("XDG_DATA_DIRS")
        .map(|v| std::env::split_paths(&v).collect::<Vec<_>>())
        .unwrap_or_else(|| vec![PathBuf::from("/usr/local/share"), PathBuf::from("/usr/share")]);
    roots.extend(data_dirs.into_iter().map(|p| p.join("icons")));
    let sizes = ["scalable", "256x256", "128x128", "96x96", "64x64", "48x48", "32x32", "24x24", "16x16", "apps"];
    for root in roots {
        let mut themes = vec![root.join("hicolor")];
        if let Ok(entries) = fs::read_dir(&root) {
            themes.extend(entries.flatten().map(|entry| entry.path())
                .filter(|path| path.is_dir() && path.file_name().is_some_and(|n| n != "hicolor")));
        }
        for theme in themes {
            for size in sizes {
                for candidate in &candidates {
                    let path = theme.join(size).join("apps").join(candidate);
                    if path.is_file() { return Some(path.to_string_lossy().into_owned()); }
                }
            }
        }
        for candidate in &candidates {
            let path = root.join("pixmaps").join(candidate);
            if path.is_file() { return Some(path.to_string_lossy().into_owned()); }
        }
    }
    for root in [PathBuf::from("/usr/share/pixmaps"), PathBuf::from("/usr/local/share/pixmaps")] {
        for candidate in &candidates {
            let path = root.join(candidate);
            if path.is_file() { return Some(path.to_string_lossy().into_owned()); }
        }
    }
    None
}

fn icon_data_uri(path: Option<String>) -> Option<String> {
    let path = path?;
    let file = Path::new(&path);
    let ext = file.extension()?.to_string_lossy().to_ascii_lowercase();
    let mime = match ext.as_str() {
        "svg" => "image/svg+xml", "png" => "image/png",
        "xpm" => "image/x-xpixmap", "webp" => "image/webp", _ => return None,
    };
    let bytes = fs::read(file).ok()?;
    if bytes.is_empty() || bytes.len() > 512 * 1024 { return None; }
    Some(format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

fn truthy(fields: &HashMap<String, String>, key: &str) -> bool {
    fields.get(key).is_some_and(|v| v.eq_ignore_ascii_case("true"))
}

fn executable_available(command: &str) -> bool {
    let candidate = command.trim_matches('"').split_whitespace().next().unwrap_or("");
    if candidate.is_empty() { return false; }
    let path = Path::new(candidate);
    if path.components().count() > 1 { return path.is_file(); }
    std::env::var_os("PATH").is_some_and(|paths| std::env::split_paths(&paths).any(|p| p.join(candidate).is_file()))
}

fn desktop_files(root: &Path, current: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(current) else { return; };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() { desktop_files(root, &path, out); }
        else if path.extension().is_some_and(|ext| ext == "desktop") {
            if let Ok(relative) = path.strip_prefix(root) { out.push(relative.to_path_buf()); }
        }
    }
}

/// Read XDG application entries in precedence order (user data before system data).
fn scan_installed_apps() -> Vec<AppHit> {
    let mut seen = std::collections::HashSet::new();
    let mut hits = Vec::new();
    for root in applications_dirs() {
        let mut files = Vec::new();
        desktop_files(&root, &root, &mut files);
        files.sort();
        for relative in files {
            let desktop_id = relative.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("-");
            if !seen.insert(desktop_id) { continue; }
            let path = root.join(&relative);
            let Ok(contents) = fs::read_to_string(&path) else { continue; };
            let fields = desktop_fields(&contents);
            if fields.get("Type").map(String::as_str) != Some("Application")
                || truthy(&fields, "Hidden") || truthy(&fields, "NoDisplay") { continue; }
            if let Some(try_exec) = fields.get("TryExec") {
                if !executable_available(try_exec) { continue; }
            }
            let Some(name) = fields.get("Name").filter(|s| !s.trim().is_empty()) else { continue; };
            if !fields.get("Exec").is_some_and(|s| !s.trim().is_empty()) { continue; }
            let folder = fields.get("Categories").and_then(|s| s.split(';').find(|v| !v.is_empty())).map(str::to_string);
            hits.push(AppHit { name: name.clone(), path: path.to_string_lossy().into_owned(), kind: "app", folder, icon: icon_data_uri(resolve_icon(fields.get("Icon"))) });
        }
    }
    hits.sort_by(|a,b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    hits
}

/// Filter the cached XDG catalog rather than recursively scanning every applications directory
/// on each character typed into the launcher.
pub fn search_installed_apps(query: &str) -> Vec<AppHit> {
    let catalog = APP_CATALOG.read().as_ref()
        .filter(|(created, _)| created.elapsed() < Duration::from_secs(30))
        .map(|(_, apps)| apps.clone());
    let apps = match catalog {
        Some(apps) => apps,
        None => {
            let apps = scan_installed_apps();
            *APP_CATALOG.write() = Some((Instant::now(), apps.clone()));
            apps
        }
    };
    let needle = query.trim().to_lowercase();
    if needle.is_empty() { return apps; }
    apps.into_iter().filter(|app| app.name.to_lowercase().contains(&needle)).collect()
}

/// Launch an installed desktop entry with GIO. Passing the path as a distinct argument
/// avoids shell interpretation and delegates Exec field expansion to the desktop stack.
pub fn launch_app(path: &str) -> Result<(), String> {
    let candidate = Path::new(path);
    if candidate.extension().is_none_or(|ext| ext != "desktop") || !candidate.is_file() {
        return Err("application must be an installed .desktop entry".into());
    }
    let contents = fs::read_to_string(candidate).map_err(|e| format!("read desktop entry: {e}"))?;
    let fields = desktop_fields(&contents);
    if fields.get("Type").map(String::as_str) != Some("Application")
        || truthy(&fields, "Hidden") || truthy(&fields, "NoDisplay")
        || !fields.get("Exec").is_some_and(|s| !s.trim().is_empty()) {
        return Err("desktop entry is not launchable".into());
    }
    Command::new("gio").arg("launch").arg(candidate)
        .spawn().map(|_| ()).map_err(|e| format!("launch desktop entry with GIO: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_only_desktop_entry_group() {
        let f = desktop_fields("[Desktop Entry]\nType=Application\nName=Editor\nExec=editor\n[Desktop Action New]\nName=New\nExec=editor --new\n");
        assert_eq!(f.get("Name").map(String::as_str), Some("Editor"));
        assert!(!f.contains_key("Actions"));
    }
    #[test]
    fn filters_hidden_and_nodisplay() {
        let f = desktop_fields("[Desktop Entry]\nHidden=true\nNoDisplay=true\n");
        assert!(truthy(&f, "Hidden"));
        assert!(truthy(&f, "NoDisplay"));
    }
    #[test]
    fn path_precedence_and_exec_search_are_not_shell_based() {
        assert!(executable_available("sh"));
        assert!(!executable_available("sh; touch /tmp/not-run"));
    }
}
