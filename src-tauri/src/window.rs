//! The main window, the pop-up windows Google opens, and window actions.

use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Mutex,
};

use tauri::{
    webview::{NewWindowFeatures, NewWindowResponse, PageLoadEvent},
    AppHandle, Manager, Runtime, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};
use tauri_plugin_opener::OpenerExt;

use crate::{
    links,
    mode::{self, Mode},
    proxy, window_state,
};

pub const MAIN: &str = "main";

/// Set before navigating to a new chat so the next finished page load focuses
/// the prompt input.
pub struct PendingFocus(pub AtomicBool);

/// Current zoom scale factor of the main window.
pub struct Zoom(pub Mutex<f64>);

const ZOOM_STEPS: [f64; 13] = [
    0.5, 0.67, 0.75, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0,
];

const FOCUS_INPUT_SCRIPT: &str = r#"(() => {
  const selector = 'textarea, [contenteditable="true"], .ql-editor';
  const focus = (el) => { el.focus(); el.click(); };
  const found = document.querySelector(selector);
  if (found) { focus(found); return; }
  const observer = new MutationObserver(() => {
    const el = document.querySelector(selector);
    if (el) { observer.disconnect(); focus(el); }
  });
  observer.observe(document.documentElement, { childList: true, subtree: true });
  setTimeout(() => observer.disconnect(), 15000);
})();"#;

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
/// script, the proxy and the new-window rule.
fn with_web_settings<'a, R: Runtime, M: Manager<R>>(
    builder: WebviewWindowBuilder<'a, R, M>,
    app: &AppHandle<R>,
) -> WebviewWindowBuilder<'a, R, M> {
    let mut builder = proxy::with_proxy(builder, app).initialization_script(links::link_script());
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

/// Creates the main window where it was last time (centered the first time);
/// `visible: false` keeps it hidden (launched at login).
pub fn create_main<R: Runtime>(app: &AppHandle<R>, mode: Mode, visible: bool) -> tauri::Result<()> {
    let url = WebviewUrl::External(mode.url().parse().expect("valid URL"));
    let builder = WebviewWindowBuilder::new(app, MAIN, url)
        .title(mode.title())
        .inner_size(1280.0, 800.0)
        .center()
        .visible(false)
        .on_page_load(|window, payload| {
            if payload.event() == PageLoadEvent::Finished
                && window
                    .state::<PendingFocus>()
                    .0
                    .swap(false, Ordering::SeqCst)
            {
                let _ = window.eval(FOCUS_INPUT_SCRIPT);
            }
        });
    let window = with_web_settings(builder, app).build()?;
    window_state::restore(&window);
    if visible {
        window.show()?;
    }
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

/// Shows the main window, navigates to the new-chat page of the current mode,
/// and focuses the prompt input once the page finishes loading.
pub fn new_chat<R: Runtime>(app: &AppHandle<R>) {
    show_main(app);
    let Some(window) = main_window(app) else {
        return;
    };
    app.state::<PendingFocus>().0.store(true, Ordering::SeqCst);
    let url = mode::current(app)
        .new_chat_url()
        .parse()
        .expect("valid URL");
    let _ = window.navigate(url);
}

/// Toggles always-on-top on the main window and returns the new state.
pub fn toggle_always_on_top<R: Runtime>(app: &AppHandle<R>) -> bool {
    let Some(window) = main_window(app) else {
        return false;
    };
    let on = !window.is_always_on_top().unwrap_or(false);
    let _ = window.set_always_on_top(on);
    on
}

fn next_zoom(current: f64, direction: i32) -> f64 {
    match direction {
        0 => 1.0,
        d if d > 0 => ZOOM_STEPS
            .iter()
            .copied()
            .find(|&step| step > current + 0.001)
            .unwrap_or(ZOOM_STEPS[ZOOM_STEPS.len() - 1]),
        _ => ZOOM_STEPS
            .iter()
            .copied()
            .rev()
            .find(|&step| step < current - 0.001)
            .unwrap_or(ZOOM_STEPS[0]),
    }
}

/// Adjusts the main window zoom (`+1` in, `-1` out, `0` reset to 100%).
pub fn zoom<R: Runtime>(app: &AppHandle<R>, direction: i32) {
    let Some(window) = main_window(app) else {
        return;
    };
    let value = {
        let zoom = app.state::<Zoom>();
        let mut current = zoom.0.lock().unwrap();
        *current = next_zoom(*current, direction);
        *current
    };
    let _ = window.set_zoom(value);
}

pub fn reload<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = main_window(app) {
        let _ = window.reload();
    }
}

#[cfg(test)]
mod tests {
    use super::next_zoom;

    #[test]
    fn zoom_steps_in_out_and_reset() {
        assert_eq!(next_zoom(1.0, 1), 1.1);
        assert_eq!(next_zoom(1.0, -1), 0.9);
        assert_eq!(next_zoom(3.0, 1), 3.0);
        assert_eq!(next_zoom(0.5, -1), 0.5);
        assert_eq!(next_zoom(1.5, 0), 1.0);
        assert_eq!(next_zoom(0.5, 0), 1.0);
    }
}
