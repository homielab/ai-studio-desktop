// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod find;
mod links;
mod menu;
mod mode;
mod reset;
mod shortcuts;
mod tray;
mod window;

use std::sync::{atomic::AtomicBool, Mutex};

use tauri::{Manager, WindowEvent};

use crate::{
    mode::CurrentMode,
    window::{PendingFocus, Zoom},
};

fn main() {
    tauri::Builder::default()
        // Must come first: a second launch only brings the running app forward.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            window::show_main(app);
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .register_uri_scheme_protocol(shortcuts::PROTOCOL, |_ctx, _request| {
            shortcuts::html_response()
        })
        .on_menu_event(|app, event| menu::handle(app, event.id().as_ref()))
        .setup(|app| {
            let handle = app.handle();
            reset::finish_pending(handle);
            let mode = mode::load(handle);
            app.manage(CurrentMode(Mutex::new(mode)));
            app.manage(PendingFocus(AtomicBool::new(false)));
            app.manage(Zoom(Mutex::new(1.0)));
            window::create_main(handle, mode)?;

            let app_menu = menu::build(handle)?;
            #[cfg(target_os = "macos")]
            app.set_menu(app_menu)?;
            #[cfg(not(target_os = "macos"))]
            if let Some(main) = window::main_window(handle) {
                main.set_menu(app_menu)?;
            }

            shortcuts::register_global(handle)?;
            tray::create(handle)?;
            mode::ask_on_first_run(handle);
            Ok(())
        })
        // Closing the main window hides it; the app keeps running in the tray.
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == window::MAIN {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building the application")
        .run(|_app, _event| {
            // macOS: clicking the Dock icon shows the hidden window again.
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = _event {
                window::show_main(_app);
            }
        });
}
