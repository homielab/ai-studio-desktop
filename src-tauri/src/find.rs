//! Floating find-in-page bar injected into the main window.

use tauri::{AppHandle, Runtime};

use crate::window::main_window;

const FIND_SCRIPT: &str = include_str!("find.js");

pub fn toggle<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = main_window(app) {
        let _ = window.eval(FIND_SCRIPT);
    }
}
