//! "Reset App Data": signs out (deletes the web view's cookies and storage),
//! forgets the chosen mode, the first-run answer, the settings (shortcuts,
//! proxy, launch at login) and the window place, then restarts the app.

use std::{fs, io::ErrorKind, path::Path};

use tauri::{AppHandle, Runtime};
use tauri_plugin_dialog::{
    DialogExt, MessageDialogButtons, MessageDialogKind, MessageDialogResult,
};

use crate::{mode, settings, window::main_window, window_state};

const RESET_LABEL: &str = "Reset & Restart";

pub fn confirm<R: Runtime>(app: &AppHandle<R>) {
    let mut dialog = app
        .dialog()
        .message("This will sign you out and reset your settings. The app will restart.")
        .title("Reset App Data?")
        .kind(MessageDialogKind::Warning)
        .buttons(MessageDialogButtons::OkCancelCustom(
            RESET_LABEL.into(),
            "Cancel".into(),
        ));
    if let Some(window) = main_window(app) {
        dialog = dialog.parent(&window);
    }

    let app = app.clone();
    dialog.show_with_result(move |result| {
        let confirmed = match result {
            MessageDialogResult::Ok => true,
            MessageDialogResult::Custom(label) => label == RESET_LABEL,
            _ => false,
        };
        if confirmed {
            reset_and_restart(&app);
        }
    });
}

fn remove_file(path: &Path) {
    if let Err(error) = fs::remove_file(path) {
        if error.kind() != ErrorKind::NotFound {
            eprintln!("failed to remove {}: {error}", path.display());
        }
    }
}

fn reset_and_restart<R: Runtime>(app: &AppHandle<R>) {
    window_state::forget(app);
    settings::disable_launch_at_login(app);
    for name in [
        mode::MODE_FILE,
        mode::FIRST_RUN_FILE,
        settings::SETTINGS_FILE,
        window_state::STATE_FILE,
    ] {
        if let Some(path) = mode::data_file(app, name) {
            remove_file(&path);
        }
    }
    clear_web_data_then_restart(app);
}

/// WebKit deletes website data asynchronously: restart only once it is done.
#[cfg(target_os = "macos")]
fn clear_web_data_then_restart<R: Runtime>(app: &AppHandle<R>) {
    use std::cell::Cell;

    use block2::RcBlock;
    use objc2::MainThreadMarker;
    use objc2_foundation::NSDate;
    use objc2_web_kit::{WKWebView, WKWebsiteDataStore};

    let Some(window) = main_window(app) else {
        app.restart();
    };
    let restart_app = app.clone();
    let result = window.with_webview(move |webview| {
        // Runs on the main thread, where `with_webview` calls back.
        let mtm = MainThreadMarker::new().expect("main thread");
        let restart_app = Cell::new(Some(restart_app));
        let done = RcBlock::new(move || {
            if let Some(app) = restart_app.take() {
                app.restart();
            }
        });
        // SAFETY: on macOS `inner()` is the window's live `WKWebView`.
        unsafe {
            let view: &WKWebView = &*webview.inner().cast();
            let store = view.configuration().websiteDataStore();
            let types = WKWebsiteDataStore::allWebsiteDataTypes(mtm);
            let since = NSDate::dateWithTimeIntervalSince1970(0.0);
            store.removeDataOfTypes_modifiedSince_completionHandler(&types, &since, &done);
        }
    });
    if let Err(error) = result {
        eprintln!("failed to clear website data: {error}");
        app.restart();
    }
}

/// WebView2 offers no way to wait for the deletion here, so its data folder is
/// also removed on the next launch, before any web view starts.
#[cfg(not(target_os = "macos"))]
fn clear_web_data_then_restart<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = main_window(app) {
        if let Err(error) = window.clear_all_browsing_data() {
            eprintln!("failed to clear browsing data: {error}");
        }
    }
    mode::write_data_file(app, PENDING_FILE, "true");
    app.restart();
}

#[cfg(not(target_os = "macos"))]
const PENDING_FILE: &str = "reset-web-data";

/// Finishes a reset started before the restart: deletes the WebView2 data
/// folder (`EBWebView` in the app's local data folder). Call before creating
/// any window.
pub fn finish_pending<R: Runtime>(_app: &AppHandle<R>) {
    #[cfg(not(target_os = "macos"))]
    {
        use tauri::Manager;

        let Some(flag) = mode::data_file(_app, PENDING_FILE) else {
            return;
        };
        if !flag.exists() {
            return;
        }
        if let Ok(dir) = _app.path().app_local_data_dir() {
            let web_data = dir.join("EBWebView");
            if let Err(error) = fs::remove_dir_all(&web_data) {
                if error.kind() != ErrorKind::NotFound {
                    eprintln!("failed to remove {}: {error}", web_data.display());
                }
            }
        }
        remove_file(&flag);
    }
}
