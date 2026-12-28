//! User settings (global shortcuts, proxy; launch at login lives in the OS) saved as
//! `settings.json` in the app data folder, and the Settings window with the
//! only commands the app exposes over IPC.

use std::{fs, sync::Mutex};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Runtime, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_autostart::ManagerExt;

use crate::{
    mode::{data_file, write_data_file},
    proxy,
    shortcuts::{self, Action},
    window, window_state,
};

pub const WINDOW: &str = "settings";
pub(crate) const SETTINGS_FILE: &str = "settings.json";

/// Passed to the app when the OS starts it at login: it then stays in the tray.
pub const AUTOSTART_ARG: &str = "--autostart";

pub const DEFAULT_TOGGLE: &str = "Ctrl+Shift+A";
pub const DEFAULT_NEW_CHAT: &str = "Ctrl+Shift+N";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub toggle_shortcut: String,
    pub new_chat_shortcut: String,
    /// `scheme://host:port`, empty for none.
    pub proxy: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            toggle_shortcut: DEFAULT_TOGGLE.into(),
            new_chat_shortcut: DEFAULT_NEW_CHAT.into(),
            proxy: String::new(),
        }
    }
}

impl Settings {
    pub fn shortcut(&self, action: Action) -> &str {
        match action {
            Action::Toggle => &self.toggle_shortcut,
            Action::NewChat => &self.new_chat_shortcut,
        }
    }

    fn set_shortcut(&mut self, action: Action, accelerator: String) {
        match action {
            Action::Toggle => self.toggle_shortcut = accelerator,
            Action::NewChat => self.new_chat_shortcut = accelerator,
        }
    }

    fn reset_shortcuts(&mut self) {
        self.toggle_shortcut = DEFAULT_TOGGLE.into();
        self.new_chat_shortcut = DEFAULT_NEW_CHAT.into();
    }
}

pub struct SettingsState(pub Mutex<Settings>);

pub fn load<R: Runtime>(app: &AppHandle<R>) -> Settings {
    data_file(app, SETTINGS_FILE)
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn get<R: Runtime>(app: &AppHandle<R>) -> Settings {
    app.state::<SettingsState>().0.lock().unwrap().clone()
}

fn update<R: Runtime>(app: &AppHandle<R>, change: impl FnOnce(&mut Settings)) {
    let settings = {
        let state = app.state::<SettingsState>();
        let mut settings = state.0.lock().unwrap();
        change(&mut settings);
        settings.clone()
    };
    match serde_json::to_string_pretty(&settings) {
        Ok(json) => write_data_file(app, SETTINGS_FILE, &json),
        Err(error) => eprintln!("failed to save settings: {error}"),
    }
}

pub fn launched_at_login() -> bool {
    std::env::args().any(|arg| arg == AUTOSTART_ARG)
}

/// What the Settings page shows.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    toggle_shortcut: String,
    new_chat_shortcut: String,
    launch_at_login: bool,
    proxy: String,
}

fn view<R: Runtime>(app: &AppHandle<R>) -> SettingsView {
    let settings = get(app);
    SettingsView {
        toggle_shortcut: shortcuts::display(&settings.toggle_shortcut),
        new_chat_shortcut: shortcuts::display(&settings.new_chat_shortcut),
        launch_at_login: app.autolaunch().is_enabled().unwrap_or(false),
        proxy: settings.proxy,
    }
}

#[tauri::command]
pub fn get_settings(app: AppHandle) -> SettingsView {
    view(&app)
}

/// Registers `accelerator` for `action` and saves it. When the OS refuses it,
/// the previous shortcut stays and the error is shown in the window.
#[tauri::command]
pub fn set_shortcut(
    app: AppHandle,
    action: String,
    accelerator: String,
) -> Result<SettingsView, String> {
    let action = Action::parse(&action).ok_or("Unknown action.")?;
    let accelerator = shortcuts::change(&app, &get(&app), action, &accelerator)?;
    update(&app, |settings| settings.set_shortcut(action, accelerator));
    Ok(view(&app))
}

#[tauri::command]
pub fn reset_shortcuts(app: AppHandle) -> SettingsView {
    update(&app, Settings::reset_shortcuts);
    shortcuts::reregister(&app);
    view(&app)
}

/// While the window records a key, global shortcuts are off so the keys
/// reach the page instead of triggering an action.
#[tauri::command]
pub fn set_recording(app: AppHandle, recording: bool) {
    if recording {
        shortcuts::unregister_all(&app);
    } else {
        shortcuts::reregister(&app);
    }
}

#[tauri::command]
pub fn set_launch_at_login(app: AppHandle, enabled: bool) -> Result<SettingsView, String> {
    let autolaunch = app.autolaunch();
    let result = if enabled {
        autolaunch.enable()
    } else {
        autolaunch.disable()
    };
    result.map_err(|error| format!("Could not change Launch at Login: {error}"))?;
    Ok(view(&app))
}

/// Saves the proxy (empty: none) and restarts the app to use it. Returns only
/// when nothing changed.
#[tauri::command]
pub fn set_proxy(app: AppHandle, proxy: String) -> Result<SettingsView, String> {
    let proxy = proxy::normalize(&proxy)?;
    if proxy == get(&app).proxy {
        return Ok(view(&app));
    }
    if !proxy.is_empty() && !proxy::supported() {
        return Err("A proxy needs macOS 14 or later.".into());
    }
    update(&app, |settings| settings.proxy = proxy);
    window_state::save(&app);
    app.restart();
}

#[tauri::command]
pub fn close_settings(window: WebviewWindow) {
    let _ = window.close();
}

/// Turns launch at login off (Reset App Data).
pub fn disable_launch_at_login<R: Runtime>(app: &AppHandle<R>) {
    let autolaunch = app.autolaunch();
    if autolaunch.is_enabled().unwrap_or(false) {
        if let Err(error) = autolaunch.disable() {
            eprintln!("failed to disable launch at login: {error}");
        }
    }
}

pub fn show_window<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window(WINDOW) {
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    if let Err(error) = create_window(app) {
        eprintln!("failed to open settings window: {error}");
    }
}

fn create_window<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let mut builder =
        WebviewWindowBuilder::new(app, WINDOW, WebviewUrl::App("settings.html".into()))
            .title("Settings")
            .inner_size(460.0, 420.0)
            .resizable(false)
            .minimizable(false)
            .maximizable(false);
    if let Some(main) = window::main_window(app) {
        builder = builder.parent(&main)?;
    }
    let window = proxy::with_proxy(builder, app).build()?;

    // Closing the window mid-recording must not leave the shortcuts off.
    let app_handle = app.clone();
    window.on_window_event(move |event| {
        if let tauri::WindowEvent::Destroyed = event {
            shortcuts::reregister(&app_handle);
        }
    });

    #[cfg(not(target_os = "macos"))]
    let _ = window.remove_menu();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Settings;

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let settings: Settings = serde_json::from_str(r#"{"toggleShortcut":"Alt+Space"}"#).unwrap();
        assert_eq!(settings.toggle_shortcut, "Alt+Space");
        assert_eq!(
            settings.new_chat_shortcut,
            Settings::default().new_chat_shortcut
        );
        assert_eq!(settings.proxy, "");
    }

    #[test]
    fn resetting_shortcuts_keeps_the_proxy() {
        let mut settings = Settings {
            toggle_shortcut: "Alt+Space".into(),
            proxy: "socks5://127.0.0.1:1080".into(),
            ..Settings::default()
        };
        settings.reset_shortcuts();
        assert_eq!(settings.toggle_shortcut, super::DEFAULT_TOGGLE);
        assert_eq!(settings.proxy, "socks5://127.0.0.1:1080");
    }
}
