fn main() {
    // Declaring the app's commands makes each one need a permission, granted
    // only to the Settings window (`capabilities/settings.json`).
    let manifest = tauri_build::AppManifest::new().commands(&[
        "get_settings",
        "set_shortcut",
        "reset_shortcuts",
        "set_recording",
        "set_launch_at_login",
        "set_proxy",
        "close_settings",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("failed to run tauri-build");
}
