//! Keyboard Shortcuts reference window and global shortcuts.

use tauri::{http::Response, AppHandle, Manager, Runtime, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use crate::window;

pub const WINDOW: &str = "shortcuts";
pub const PROTOCOL: &str = "shortcuts";

// WebView2 serves custom protocols as `http://<scheme>.localhost`.
#[cfg(target_os = "windows")]
const SHORTCUTS_URL: &str = "http://shortcuts.localhost/";
#[cfg(not(target_os = "windows"))]
const SHORTCUTS_URL: &str = "shortcuts://localhost/";

const SHORTCUTS_HTML: &str = r#"<!DOCTYPE html>
<html>
<head>
  <meta charset="UTF-8">
  <style>
    body { font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif; padding: 14px 22px; margin: 0; background-color: #f5f5f5; color: #333; user-select: none; cursor: default; }
    h2 { margin-top: 0; margin-bottom: 8px; font-size: 1.1em; border-bottom: 2px solid #ddd; padding-bottom: 6px; }
    table { width: 100%; border-collapse: collapse; font-size: 0.88em; }
    th, td { text-align: left; padding: 5px 0; border-bottom: 1px solid #e0e0e0; }
    th { color: #888; font-weight: 600; font-size: 0.78em; text-transform: uppercase; letter-spacing: 0.5px; }
    tr:last-child td { border-bottom: none; }
    .key { background-color: #fff; border: 1px solid #ccc; border-radius: 4px; padding: 1px 6px; font-family: "SFMono-Regular", Consolas, "Liberation Mono", Menlo, monospace; font-weight: bold; font-size: 0.85em; box-shadow: 0 2px 0 rgba(0,0,0,0.1); }
    .footer { text-align: center; margin-top: 10px; font-size: 0.8em; color: #999; }
    @media (prefers-color-scheme: dark) {
      body { background-color: #222; color: #eee; }
      h2 { border-bottom-color: #444; }
      th, td { border-bottom-color: #3a3a3a; }
      .key { background-color: #444; border-color: #555; color: #eee; }
    }
  </style>
</head>
<body>
  <h2>Keyboard Shortcuts</h2>
  <table>
    <tr><th>Action</th><th>Shortcut</th></tr>
    <tr><td>Show / Hide Window (anywhere)</td><td><span class="key">Ctrl</span> + <span class="key">Shift</span> + <span class="key">A</span></td></tr>
    <tr><td>New Chat (anywhere)</td><td><span class="key">Ctrl</span> + <span class="key">Shift</span> + <span class="key">N</span></td></tr>
    <tr><td>New Chat</td><td><span class="key">Cmd/Ctrl</span> + <span class="key">N</span></td></tr>
    <tr><td>Always on Top</td><td><span class="key">Cmd/Ctrl</span> + <span class="key">T</span></td></tr>
    <tr><td>Find in Page</td><td><span class="key">Cmd/Ctrl</span> + <span class="key">F</span></td></tr>
    <tr><td>Reload</td><td><span class="key">Cmd/Ctrl</span> + <span class="key">R</span></td></tr>
    <tr><td>Zoom In / Out / Reset</td><td><span class="key">Cmd/Ctrl</span> + <span class="key">=</span> / <span class="key">-</span> / <span class="key">0</span></td></tr>
    <tr><td>Switch Mode</td><td>View menu</td></tr>
    <tr><td>Quit</td><td><span class="key">Cmd/Ctrl</span> + <span class="key">Q</span></td></tr>
  </table>
  <div class="footer">(Press Esc to close)</div>
  <script>
    document.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') location.href = 'about:blank#close';
    });
  </script>
</body>
</html>"#;

/// Response served by the `shortcuts://` custom URI scheme protocol.
pub fn html_response() -> Response<&'static [u8]> {
    Response::builder()
        .header("Content-Type", "text/html; charset=utf-8")
        .body(SHORTCUTS_HTML.as_bytes())
        .expect("valid HTTP response")
}

pub fn show_window<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window(WINDOW) {
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }

    if let Err(error) = create_window(app) {
        eprintln!("failed to open shortcuts window: {error}");
    }
}

fn create_window<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let url = SHORTCUTS_URL.parse().expect("valid shortcuts URL");
    let app_handle = app.clone();
    let mut builder = WebviewWindowBuilder::new(app, WINDOW, WebviewUrl::CustomProtocol(url))
        .title("Keyboard Shortcuts")
        .inner_size(500.0, 420.0)
        .resizable(false)
        .minimizable(false)
        .maximizable(false)
        .on_navigation(move |url| {
            if url.fragment() == Some("close") {
                if let Some(window) = app_handle.get_webview_window(WINDOW) {
                    let _ = window.close();
                }
                false
            } else {
                true
            }
        });

    if let Some(main) = window::main_window(app) {
        builder = builder.parent(&main)?;
    }

    let window = builder.build()?;
    #[cfg(not(target_os = "macos"))]
    let _ = window.remove_menu();
    #[cfg(target_os = "macos")]
    let _ = window;

    Ok(())
}

/// Registers system-wide shortcuts (`Ctrl+Shift+A` and `Ctrl+Shift+N`).
/// Conflicts with other apps are logged and skipped so startup never fails.
pub fn register_global<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let modifiers = Some(Modifiers::CONTROL | Modifiers::SHIFT);
    let toggle = Shortcut::new(modifiers, Code::KeyA);
    let new_chat = Shortcut::new(modifiers, Code::KeyN);

    if let Err(error) = app.global_shortcut().on_shortcut(toggle, |app, _, event| {
        if event.state == ShortcutState::Pressed {
            window::toggle_main(app);
        }
    }) {
        eprintln!("failed to register Ctrl+Shift+A: {error}");
    }

    if let Err(error) = app
        .global_shortcut()
        .on_shortcut(new_chat, |app, _, event| {
            if event.state == ShortcutState::Pressed {
                window::new_chat(app);
            }
        })
    {
        eprintln!("failed to register Ctrl+Shift+N: {error}");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::html_response;

    #[test]
    fn html_response_serves_utf8_html() {
        let response = html_response();
        assert_eq!(response.status(), 200);
        assert_eq!(
            response.headers().get("Content-Type").unwrap(),
            "text/html; charset=utf-8"
        );
        let body = std::str::from_utf8(response.body()).unwrap();
        assert!(body.contains("Keyboard Shortcuts"));
        assert!(body.contains("Ctrl"));
    }
}
