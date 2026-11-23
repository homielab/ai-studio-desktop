//! Remembers the main window's size, position and maximized state in
//! `window-state.json` (app data folder).

use std::{
    fs,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, Runtime, WebviewWindow, Window};

use crate::mode::{data_file, write_data_file};

pub(crate) const STATE_FILE: &str = "window-state.json";

const MIN_WIDTH: u32 = 400;
const MIN_HEIGHT: u32 = 300;

/// Physical pixels: outer position, inner size of the window when not
/// maximized.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Geometry {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub maximized: bool,
}

/// A monitor's rectangle in physical pixels: x, y, width, height.
type Rect = (i32, i32, u32, u32);

/// Last normal (not maximized, minimized or full screen) geometry; saving stops for good
/// once Reset App Data forgets the state.
#[derive(Default)]
pub struct WindowState {
    normal: Mutex<Option<Geometry>>,
    forgotten: AtomicBool,
}

/// The saved geometry is usable when it is large enough and the middle of its
/// title bar lies on one of the monitors.
fn fits(geometry: &Geometry, monitors: &[Rect]) -> bool {
    if geometry.width < MIN_WIDTH || geometry.height < MIN_HEIGHT {
        return false;
    }
    let px = i64::from(geometry.x) + i64::from(geometry.width) / 2;
    let py = i64::from(geometry.y) + 16;
    monitors.iter().any(|&(x, y, width, height)| {
        let (x, y) = (i64::from(x), i64::from(y));
        px >= x && px < x + i64::from(width) && py >= y && py < y + i64::from(height)
    })
}

fn load<R: Runtime>(app: &AppHandle<R>) -> Option<Geometry> {
    data_file(app, STATE_FILE)
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
}

/// Puts a just-built (hidden, centered) main window where it was last time.
/// A saved place on a monitor that is gone leaves it centered.
pub fn restore<R: Runtime>(window: &WebviewWindow<R>) {
    let app = window.app_handle();
    let state = app.state::<WindowState>();
    *state.normal.lock().unwrap() = current_geometry(&window.as_ref().window());
    let Some(saved) = load(app) else {
        return;
    };
    let monitors: Vec<Rect> = window
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|monitor| {
            let position = monitor.position();
            let size = monitor.size();
            (position.x, position.y, size.width, size.height)
        })
        .collect();
    if fits(&saved, &monitors) {
        let _ = window.set_size(PhysicalSize::new(saved.width, saved.height));
        let _ = window.set_position(PhysicalPosition::new(saved.x, saved.y));
        *state.normal.lock().unwrap() = Some(Geometry {
            maximized: false,
            ..saved
        });
    }
    if saved.maximized {
        let _ = window.maximize();
    }
}

/// Call on the main window's Moved / Resized events: keeps the last normal
/// geometry so a maximized window restores to it.
pub fn track<R: Runtime>(window: &Window<R>) {
    let visible = window.is_visible().unwrap_or(false);
    let maximized = window.is_maximized().unwrap_or(false);
    let minimized = window.is_minimized().unwrap_or(false);
    let fullscreen = window.is_fullscreen().unwrap_or(false);
    if !visible || maximized || minimized || fullscreen {
        return;
    }
    if let Some(geometry) = current_geometry(window) {
        *window.state::<WindowState>().normal.lock().unwrap() = Some(geometry);
    }
}

fn current_geometry<R: Runtime>(window: &Window<R>) -> Option<Geometry> {
    let position = window.outer_position().ok()?;
    let size = window.inner_size().ok()?;
    Some(Geometry {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
        maximized: false,
    })
}

/// Writes the main window's state; call when it hides and before quitting.
pub fn save<R: Runtime>(app: &AppHandle<R>) {
    let state = app.state::<WindowState>();
    if state.forgotten.load(Ordering::SeqCst) {
        return;
    }
    let Some(window) = crate::window::main_window(app) else {
        return;
    };
    let maximized = window.is_maximized().unwrap_or(false);
    let normal = *state.normal.lock().unwrap();
    let Some(geometry) = normal else {
        return;
    };
    let geometry = Geometry {
        maximized,
        ..geometry
    };
    if let Ok(json) = serde_json::to_string(&geometry) {
        write_data_file(app, STATE_FILE, &json);
    }
}

/// Reset App Data: stop saving for the rest of this run. The caller deletes
/// the file.
pub fn forget<R: Runtime>(app: &AppHandle<R>) {
    app.state::<WindowState>()
        .forgotten
        .store(true, Ordering::SeqCst);
}

#[cfg(test)]
mod tests {
    use super::{fits, Geometry};

    const MAIN: (i32, i32, u32, u32) = (0, 0, 2560, 1440);
    const LEFT: (i32, i32, u32, u32) = (-1920, 0, 1920, 1080);

    fn at(x: i32, y: i32) -> Geometry {
        Geometry {
            x,
            y,
            width: 1280,
            height: 800,
            maximized: false,
        }
    }

    #[test]
    fn fits_on_a_present_monitor() {
        assert!(fits(&at(100, 100), &[MAIN]));
        assert!(fits(&at(-1800, 50), &[MAIN, LEFT]));
    }

    #[test]
    fn off_screen_or_tiny_windows_do_not_fit() {
        assert!(!fits(&at(-1800, 50), &[MAIN]));
        assert!(!fits(&at(100, 2000), &[MAIN]));
        let tiny = Geometry {
            width: 100,
            height: 80,
            ..at(100, 100)
        };
        assert!(!fits(&tiny, &[MAIN]));
    }

    #[test]
    fn old_files_without_maximized_still_load() {
        let geometry: Geometry =
            serde_json::from_str(r#"{"x":1,"y":2,"width":1280,"height":800}"#).unwrap();
        assert!(!geometry.maximized);
    }
}
