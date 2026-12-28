// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod find;
mod links;
mod menu;
mod mode;
mod proxy;
mod reset;
mod settings;
mod shortcuts;
mod tray;
mod updater;
mod window;
mod window_state;

use std::sync::{atomic::AtomicBool, Mutex};

use tauri::{Manager, WindowEvent};

use crate::{
    mode::CurrentMode,
    settings::SettingsState,
    window::{PendingFocus, Zoom},
    window_state::WindowState,
};

fn main() {
    tauri::Builder::default()
        // Must come first: a second launch only brings the running app forward.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            window::show_main(app);
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![settings::AUTOSTART_ARG]),
        ))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .register_uri_scheme_protocol(shortcuts::PROTOCOL, |ctx, _request| {
            shortcuts::html_response(ctx.app_handle())
        })
        .invoke_handler(tauri::generate_handler![
            settings::get_settings,
            settings::set_shortcut,
            settings::reset_shortcuts,
            settings::set_recording,
            settings::set_launch_at_login,
            settings::set_proxy,
            settings::close_settings,
        ])
        .on_menu_event(|app, event| menu::handle(app, event.id().as_ref()))
        .setup(|app| {
            let handle = app.handle();
            reset::finish_pending(handle);
            let mode = mode::load(handle);
            app.manage(CurrentMode(Mutex::new(mode)));
            app.manage(PendingFocus(AtomicBool::new(false)));
            app.manage(Zoom(Mutex::new(1.0)));
            app.manage(SettingsState(Mutex::new(settings::load(handle))));
            app.manage(WindowState::default());
            app.manage(updater::Busy::default());
            #[cfg(target_os = "macos")]
            proxy::apply(handle);
            window::create_main(handle, mode, !settings::launched_at_login())?;

            let app_menu = menu::build(handle)?;
            #[cfg(target_os = "macos")]
            app.set_menu(app_menu)?;
            #[cfg(not(target_os = "macos"))]
            if let Some(main) = window::main_window(handle) {
                main.set_menu(app_menu)?;
            }

            shortcuts::reregister(handle);
            tray::create(handle)?;
            mode::ask_on_first_run(handle);
            updater::check(handle, false);
            Ok(())
        })
        // Closing the main window hides it; the app keeps running in the tray.
        .on_window_event(|window, event| {
            if window.label() != window::MAIN {
                return;
            }
            match event {
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    window_state::save(window.app_handle());
                    let _ = window.hide();
                }
                WindowEvent::Moved(_) | WindowEvent::Resized(_) => window_state::track(window),
                _ => {}
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building the application")
        .run(|app, event| match event {
            tauri::RunEvent::ExitRequested { .. } => window_state::save(app),
            // macOS: clicking the Dock icon shows the hidden window again.
            #[cfg(target_os = "macos")]
            tauri::RunEvent::Reopen { .. } => window::show_main(app),
            _ => {}
        });
}
