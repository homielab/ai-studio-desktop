// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{WebviewUrl, WebviewWindowBuilder};

const APP_NAME: &str = "Google AI Studio (Unofficial)";
const URL_AISTUDIO: &str = "https://aistudio.google.com";

/// Google refuses sign-in from embedded web views, which it recognises by
/// their User-Agent. WKWebView's default one lacks the `Version/… Safari/…`
/// suffix, so we send the same string as the Safari installed on this Mac.
#[cfg(target_os = "macos")]
fn user_agent() -> Option<String> {
    let safari_version = std::process::Command::new("/usr/bin/defaults")
        .args([
            "read",
            "/Applications/Safari.app/Contents/Info",
            "CFBundleShortVersionString",
        ])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|version| version.trim().to_string())
        .filter(|version| !version.is_empty())
        .unwrap_or_else(|| "26.0".into());

    Some(format!(
        "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 \
         (KHTML, like Gecko) Version/{safari_version} Safari/605.1.15"
    ))
}

/// WebView2 already sends the User-Agent of the installed Microsoft Edge.
#[cfg(not(target_os = "macos"))]
fn user_agent() -> Option<String> {
    None
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let url = WebviewUrl::External(URL_AISTUDIO.parse().expect("valid URL"));
            let mut window = WebviewWindowBuilder::new(app, "main", url)
                .title(APP_NAME)
                .inner_size(1280.0, 800.0);
            if let Some(user_agent) = user_agent() {
                window = window.user_agent(&user_agent);
            }
            window.build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running the application");
}
