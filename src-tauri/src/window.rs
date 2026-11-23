//! The main window, the pop-up windows Google opens, and showing / hiding.

use std::sync::atomic::{AtomicUsize, Ordering};

use tauri::{
    webview::{NewWindowFeatures, NewWindowResponse},
    AppHandle, Manager, Runtime, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};
use tauri_plugin_opener::OpenerExt;

use crate::{links, mode::Mode};

pub const MAIN: &str = "main";

pub fn main_window<R: Runtime>(app: &AppHandle<R>) -> Option<WebviewWindow<R>> {
    app.get_webview_window(MAIN)
}

/// Google refuses sign-in from embedded web views, which it recognises by
/// their User-Agent. WKWebView's default one lacks the `Version/… Safari/…`
/// suffix, so we send the same string as the Safari installed on this Mac.
#[cfg(target_os = "macos")]
fn user_agent() -> Option<String> {
    use std::sync::OnceLock;

    static USER_AGENT: OnceLock<String> = OnceLock::new();
    let user_agent = USER_AGENT.get_or_init(|| {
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

        format!(
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 \
             (KHTML, like Gecko) Version/{safari_version} Safari/605.1.15"
        )
    });
    Some(user_agent.clone())
}

/// WebView2 already sends the User-Agent of the installed Microsoft Edge.
#[cfg(not(target_os = "macos"))]
fn user_agent() -> Option<String> {
    None
}

/// Settings shared by the main window and its pop-ups: User-Agent, the link
/// script and the new-window rule.
fn with_web_settings<'a, R: Runtime, M: Manager<R>>(
    builder: WebviewWindowBuilder<'a, R, M>,
    app: &AppHandle<R>,
) -> WebviewWindowBuilder<'a, R, M> {
    let mut builder = builder.initialization_script(links::link_script());
    if let Some(user_agent) = user_agent() {
        builder = builder.user_agent(&user_agent);
    }
    let app = app.clone();
    builder.on_new_window(move |url, features| open_new_window(&app, url, features))
}

/// `window.open` and `target="_blank"` links: Google sign-in and app pages
/// open in an app window (keeping `window.opener`), anything else in the
/// default browser.
fn open_new_window<R: Runtime>(
    app: &AppHandle<R>,
    url: Url,
    features: NewWindowFeatures,
) -> NewWindowResponse<R> {
    if !links::opens_in_app(&url) {
        if let Err(error) = app.opener().open_url(url.as_str(), None::<&str>) {
            eprintln!("failed to open {url}: {error}");
        }
        return NewWindowResponse::Deny;
    }

    static POPUPS: AtomicUsize = AtomicUsize::new(0);
    let label = format!("popup-{}", POPUPS.fetch_add(1, Ordering::Relaxed));
    let builder = WebviewWindowBuilder::new(app, label, WebviewUrl::External(url))
        .window_features(features)
        .title(Mode::default().title())
        .on_document_title_changed(|window, title| {
            let _ = window.set_title(&title);
        });
    match with_web_settings(builder, app).build() {
        Ok(window) => NewWindowResponse::Create { window },
        Err(error) => {
            eprintln!("failed to open a pop-up window: {error}");
            NewWindowResponse::Deny
        }
    }
}

pub fn create_main<R: Runtime>(app: &AppHandle<R>, mode: Mode) -> tauri::Result<()> {
    let url = WebviewUrl::External(mode.url().parse().expect("valid URL"));
    let builder = WebviewWindowBuilder::new(app, MAIN, url)
        .title(mode.title())
        .inner_size(1280.0, 800.0);
    with_web_settings(builder, app).build()?;
    Ok(())
}

/// Brings the main window to the front, restoring it when hidden or minimised.
pub fn show_main<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = main_window(app) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Hides the main window when it is shown, shows it otherwise.
pub fn toggle_main<R: Runtime>(app: &AppHandle<R>) {
    let Some(window) = main_window(app) else {
        return;
    };
    let shown = window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(false);
    if shown {
        let _ = window.hide();
    } else {
        show_main(app);
    }
}
