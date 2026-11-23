// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod links;
mod mode;
mod tray;
mod window;

use std::sync::Mutex;

use tauri::{Manager, WindowEvent};

use crate::mode::CurrentMode;

fn main() {
    tauri::Builder::default()
        // Must come first: a second launch only brings the running app forward.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            window::show_main(app);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let handle = app.handle();
            let mode = mode::load(handle);
            app.manage(CurrentMode(Mutex::new(mode)));
            window::create_main(handle, mode)?;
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
