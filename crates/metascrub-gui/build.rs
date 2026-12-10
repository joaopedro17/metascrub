// Only the commands listed here can be called from the window, and only
// those granted in capabilities/default.json.
fn main() {
    let manifest = tauri_build::AppManifest::new().commands(&[
        "start",
        "stop",
        "ui_text",
        "choose",
        "startup_paths",
        "load_settings",
        "save_settings",
        "export_report",
        "open_releases",
    ]);
    if let Err(error) =
        tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
    {
        println!("cargo::error={error:#}");
    }
}
