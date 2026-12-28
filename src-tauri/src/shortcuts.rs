//! Keyboard Shortcuts reference window and the global shortcuts (keys saved
//! in `settings`).

use tauri::{http::Response, AppHandle, Manager, Runtime, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use crate::{
    proxy,
    settings::{self, Settings},
    window,
};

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
    <tr><td>Show / Hide Window (anywhere)</td><td>{{TOGGLE}}</td></tr>
    <tr><td>New Chat (anywhere)</td><td>{{NEW_CHAT}}</td></tr>
    <tr><td>New Chat</td><td><span class="key">Cmd/Ctrl</span> + <span class="key">N</span></td></tr>
    <tr><td>Always on Top</td><td><span class="key">Cmd/Ctrl</span> + <span class="key">T</span></td></tr>
    <tr><td>Find in Page</td><td><span class="key">Cmd/Ctrl</span> + <span class="key">F</span></td></tr>
    <tr><td>Reload</td><td><span class="key">Cmd/Ctrl</span> + <span class="key">R</span></td></tr>
    <tr><td>Zoom In / Out / Reset</td><td><span class="key">Cmd/Ctrl</span> + <span class="key">=</span> / <span class="key">-</span> / <span class="key">0</span></td></tr>
    <tr><td>Settings</td><td><span class="key">Cmd/Ctrl</span> + <span class="key">,</span></td></tr>
    <tr><td>Switch Mode</td><td>View menu</td></tr>
    <tr><td>Quit</td><td><span class="key">Cmd/Ctrl</span> + <span class="key">Q</span></td></tr>
  </table>
  <div class="footer">Change the global shortcuts in Settings. (Press Esc to close)</div>
  <script>
    document.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') location.href = 'about:blank#close';
    });
  </script>
</body>
</html>"#;

/// Response served by the `shortcuts://` custom URI scheme protocol, with
/// the global shortcuts in use.
pub fn html_response<R: Runtime>(app: &AppHandle<R>) -> Response<Vec<u8>> {
    let settings = settings::get(app);
    let html = render_html(&settings);
    Response::builder()
        .header("Content-Type", "text/html; charset=utf-8")
        .body(html.into_bytes())
        .expect("valid HTTP response")
}

fn render_html(settings: &Settings) -> String {
    SHORTCUTS_HTML
        .replace("{{TOGGLE}}", &key_spans(&settings.toggle_shortcut))
        .replace("{{NEW_CHAT}}", &key_spans(&settings.new_chat_shortcut))
}

fn key_spans(accelerator: &str) -> String {
    display(accelerator)
        .split('+')
        .map(|key| format!(r#"<span class="key">{key}</span>"#))
        .collect::<Vec<_>>()
        .join(" + ")
}

/// A global shortcut action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Toggle,
    NewChat,
}

impl Action {
    const ALL: [Action; 2] = [Action::Toggle, Action::NewChat];

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "toggle" => Some(Action::Toggle),
            "newChat" => Some(Action::NewChat),
            _ => None,
        }
    }

    fn other(self) -> Self {
        match self {
            Action::Toggle => Action::NewChat,
            Action::NewChat => Action::Toggle,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Action::Toggle => "Show / Hide Window",
            Action::NewChat => "New Chat",
        }
    }

    fn run<R: Runtime>(self, app: &AppHandle<R>) {
        match self {
            Action::Toggle => window::toggle_main(app),
            Action::NewChat => window::new_chat(app),
        }
    }
}

/// Readable form of a saved accelerator, with this OS's key names:
/// `Ctrl+Shift+A`, `Cmd+Option+Space`, `Win+Alt+F1`.
pub fn display(accelerator: &str) -> String {
    accelerator
        .split('+')
        .map(|part| {
            let upper = part.trim().to_ascii_uppercase();
            match upper.as_str() {
                "CTRL" | "CONTROL" => "Ctrl".to_string(),
                "SHIFT" => "Shift".to_string(),
                "ALT" | "OPTION" if cfg!(target_os = "macos") => "Option".to_string(),
                "ALT" | "OPTION" => "Alt".to_string(),
                "SUPER" | "CMD" | "COMMAND" if cfg!(target_os = "macos") => "Cmd".to_string(),
                "SUPER" | "CMD" | "COMMAND" => "Win".to_string(),
                _ => match (upper.strip_prefix("KEY"), upper.strip_prefix("DIGIT")) {
                    (Some(letter), _) if letter.len() == 1 => letter.to_string(),
                    (_, Some(digit)) if digit.len() == 1 => digit.to_string(),
                    _ => part.trim().to_string(),
                },
            }
        })
        .collect::<Vec<_>>()
        .join("+")
}

fn parse(accelerator: &str) -> Option<Shortcut> {
    accelerator.parse().ok()
}

/// Checks a new accelerator for `action`: it needs Ctrl, Alt or Cmd / Win and
/// must differ from the other action's.
fn validate(settings: &Settings, action: Action, accelerator: &str) -> Result<Shortcut, String> {
    let shortcut = parse(accelerator)
        .ok_or_else(|| format!("{} can't be used as a shortcut.", display(accelerator)))?;
    if (shortcut.mods - Modifiers::SHIFT).is_empty() {
        return Err("Use Ctrl, Alt or Cmd / Win with the key.".into());
    }
    let other = action.other();
    if parse(settings.shortcut(other)) == Some(shortcut) {
        return Err(format!(
            "{} is already used for {}.",
            display(accelerator),
            other.name()
        ));
    }
    Ok(shortcut)
}

fn register<R: Runtime>(
    app: &AppHandle<R>,
    action: Action,
    shortcut: Shortcut,
) -> Result<(), String> {
    app.global_shortcut()
        .on_shortcut(shortcut, move |app, _, event| {
            if event.state == ShortcutState::Pressed {
                action.run(app);
            }
        })
        .map_err(|error| error.to_string())
}

pub fn unregister_all<R: Runtime>(app: &AppHandle<R>) {
    if let Err(error) = app.global_shortcut().unregister_all() {
        eprintln!("failed to unregister global shortcuts: {error}");
    }
}

/// Registers the saved shortcuts again. Conflicts with other apps are logged
/// and skipped so startup never fails.
pub fn reregister<R: Runtime>(app: &AppHandle<R>) {
    unregister_all(app);
    let settings = settings::get(app);
    for action in Action::ALL {
        let accelerator = settings.shortcut(action);
        let result = parse(accelerator)
            .ok_or_else(|| "invalid shortcut".to_string())
            .and_then(|shortcut| register(app, action, shortcut));
        if let Err(error) = result {
            eprintln!("failed to register {accelerator}: {error}");
        }
    }
}

/// Moves `action` to `accelerator` and returns it to be saved. When the OS
/// refuses the new keys, the saved shortcuts are registered again.
pub fn change<R: Runtime>(
    app: &AppHandle<R>,
    settings: &Settings,
    action: Action,
    accelerator: &str,
) -> Result<String, String> {
    let shortcut = validate(settings, action, accelerator)?;
    unregister_all(app);
    if let Err(error) = register(app, action, shortcut) {
        eprintln!("failed to register {accelerator}: {error}");
        reregister(app);
        return Err(format!(
            "{} is in use by another app or the system. {} still works.",
            display(accelerator),
            display(settings.shortcut(action))
        ));
    }
    let other = action.other();
    if let Some(other_shortcut) = parse(settings.shortcut(other)) {
        if let Err(error) = register(app, other, other_shortcut) {
            eprintln!("failed to register {}: {error}", settings.shortcut(other));
        }
    }
    Ok(accelerator.to_string())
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

    let window = proxy::with_proxy(builder, app).build()?;
    #[cfg(not(target_os = "macos"))]
    let _ = window.remove_menu();
    #[cfg(target_os = "macos")]
    let _ = window;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{display, render_html, validate, Action};
    use crate::settings::Settings;

    #[test]
    fn html_lists_the_saved_global_shortcuts() {
        let settings = Settings {
            toggle_shortcut: "Alt+Shift+Space".into(),
            ..Settings::default()
        };
        let html = render_html(&settings);
        assert!(html.contains("Keyboard Shortcuts"));
        assert!(html.contains(r#"<span class="key">Space</span>"#));
        assert!(!html.contains("{{"));
    }

    #[test]
    fn display_uses_readable_key_names() {
        assert_eq!(display("Ctrl+Shift+KeyA"), "Ctrl+Shift+A");
        assert_eq!(display("Control+Digit1"), "Ctrl+1");
        assert_eq!(display("Ctrl+F5"), "Ctrl+F5");
        if cfg!(target_os = "macos") {
            assert_eq!(display("Super+Alt+Space"), "Cmd+Option+Space");
        } else {
            assert_eq!(display("Super+Alt+Space"), "Win+Alt+Space");
        }
    }

    #[test]
    fn validate_rejects_bad_or_duplicate_keys() {
        let settings = Settings::default();
        assert!(validate(&settings, Action::Toggle, "Ctrl+Shift+B").is_ok());
        assert!(validate(&settings, Action::Toggle, "Shift+B").is_err());
        assert!(validate(&settings, Action::Toggle, "B").is_err());
        assert!(validate(&settings, Action::Toggle, "Ctrl+Nope").is_err());
        let duplicate = validate(&settings, Action::Toggle, "Ctrl+Shift+N").unwrap_err();
        assert!(duplicate.contains("New Chat"));
    }
}
