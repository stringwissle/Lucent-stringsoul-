fn main() {
    let attributes = if cfg!(target_os = "windows") {
        tauri_build::Attributes::new().windows_attributes(
            tauri_build::WindowsAttributes::new().app_manifest(include_str!("windows-app-manifest.xml"))
        )
    } else { tauri_build::Attributes::new() };
    tauri_build::try_build(attributes).expect("run tauri-build");
}
