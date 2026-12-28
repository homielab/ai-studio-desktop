//! Automatic updates from the `latest.json` published with each GitHub
//! release. The app checks quietly at startup; Help › Check for Updates…
//! checks on demand and also reports "up to date" and errors. A downloaded
//! update asks Restart / Later.

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_dialog::{
    DialogExt, MessageDialogButtons, MessageDialogKind, MessageDialogResult,
};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::{proxy, window::main_window, window_state};

const RESTART_LABEL: &str = "Restart";
const LATER_LABEL: &str = "Later";

/// Set while a check or download runs, so a second request doesn't start
/// another download.
#[derive(Default)]
pub struct Busy(AtomicBool);

/// Checks for an update in the background. `manual` (from the menu) also
/// tells the user when there is nothing new or the check failed; the startup
/// check only logs those.
pub fn check<R: Runtime>(app: &AppHandle<R>, manual: bool) {
    if app.state::<Busy>().0.swap(true, Ordering::SeqCst) {
        if manual {
            message(
                app,
                "Checking for Updates",
                "An update check is already running.",
                MessageDialogKind::Info,
            );
        }
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(error) = run(&app, manual).await {
            eprintln!("update check failed: {error}");
            if manual {
                message(
                    &app,
                    "Update Check Failed",
                    &format!("Could not check for updates. Please try again later.\n\n{error}"),
                    MessageDialogKind::Error,
                );
            }
        }
        app.state::<Busy>().0.store(false, Ordering::SeqCst);
    });
}

async fn run<R: Runtime>(app: &AppHandle<R>, manual: bool) -> tauri_plugin_updater::Result<()> {
    let saver = app.clone();
    let mut builder = app
        .updater_builder()
        // Windows: the installer closes the app, so keep the window place first.
        .on_before_exit(move || window_state::save(&saver));
    if let Some(proxy) = proxy::for_updater(app) {
        builder = builder.proxy(proxy);
    }
    let Some(update) = builder.build()?.check().await? else {
        if manual {
            message(
                app,
                "No Updates",
                &format!(
                    "You are on the latest version ({}).",
                    app.package_info().version
                ),
                MessageDialogKind::Info,
            );
        }
        return Ok(());
    };

    if manual {
        message(
            app,
            "Update Available",
            &format!(
                "Version {} is downloading. You will be asked to restart when it is ready.",
                update.version
            ),
            MessageDialogKind::Info,
        );
    }
    let bytes = update.download(|_, _| {}, || {}).await?;
    ask_restart(app, update, bytes);
    Ok(())
}

fn ask_restart<R: Runtime>(app: &AppHandle<R>, update: Update, bytes: Vec<u8>) {
    let mut dialog = app
        .dialog()
        .message(format!(
            "Version {} has been downloaded. Restart the app to apply the update?",
            update.version
        ))
        .title("Update Ready")
        .kind(MessageDialogKind::Info)
        .buttons(MessageDialogButtons::OkCancelCustom(
            RESTART_LABEL.into(),
            LATER_LABEL.into(),
        ));
    if let Some(window) = main_window(app) {
        dialog = dialog.parent(&window);
    }

    let app = app.clone();
    dialog.show_with_result(move |result| {
        let restart = match result {
            MessageDialogResult::Ok => true,
            MessageDialogResult::Custom(label) => label == RESTART_LABEL,
            _ => false,
        };
        // macOS swaps the app bundle in place, so "Later" installs now and the
        // new version starts next time. Windows runs the installer, which
        // closes the app, so "Later" leaves it for the next startup check.
        if restart || cfg!(target_os = "macos") {
            if let Err(error) = update.install(&bytes) {
                eprintln!("update install failed: {error}");
                message(
                    &app,
                    "Update Failed",
                    &format!("The update could not be installed.\n\n{error}"),
                    MessageDialogKind::Error,
                );
                return;
            }
        }
        if restart {
            window_state::save(&app);
            app.restart();
        }
    });
}

fn message<R: Runtime>(app: &AppHandle<R>, title: &str, text: &str, kind: MessageDialogKind) {
    let mut dialog = app.dialog().message(text).title(title).kind(kind);
    if let Some(window) = main_window(app) {
        dialog = dialog.parent(&window);
    }
    dialog.show(|_| {});
}
