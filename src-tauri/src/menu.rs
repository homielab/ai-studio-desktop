//! Application menu bar and item handlers.

use tauri::{
    menu::{
        CheckMenuItem, CheckMenuItemBuilder, Menu, MenuBuilder, MenuItemBuilder,
        PredefinedMenuItem, SubmenuBuilder,
    },
    AppHandle, Manager, Runtime,
};
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
use tauri_plugin_opener::OpenerExt;

use crate::{find, mode, reset, settings, shortcuts, updater, window};

const ISSUES_URL: &str = "https://github.com/homielab/ai-studio-desktop/issues";

const NEW_CHAT: &str = "new-chat";
const SWITCH_MODE: &str = "switch-mode";
const RELOAD: &str = "reload";
const ZOOM_IN: &str = "zoom-in";
const ZOOM_OUT: &str = "zoom-out";
const ZOOM_RESET: &str = "zoom-reset";
const ALWAYS_ON_TOP: &str = "always-on-top";
const FIND: &str = "find";
const SHORTCUTS: &str = "shortcuts";
const REPORT_ISSUE: &str = "report-issue";
const CHECK_UPDATES: &str = "check-updates";
const RESET_DATA: &str = "reset-data";
const ABOUT: &str = "about";
const SETTINGS: &str = "settings";
const APP_QUIT: &str = "app-quit";

/// Kept in app state so the Always on Top checkmark always reflects the real
/// window state.
pub struct AlwaysOnTopItem<R: Runtime>(pub CheckMenuItem<R>);

pub fn build<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let new_chat = MenuItemBuilder::with_id(NEW_CHAT, "New Chat")
        .accelerator("CmdOrCtrl+N")
        .build(app)?;
    let switch_mode =
        MenuItemBuilder::with_id(SWITCH_MODE, "Switch Mode (AI Studio / Gemini)").build(app)?;
    let reload = MenuItemBuilder::with_id(RELOAD, "Reload")
        .accelerator("CmdOrCtrl+R")
        .build(app)?;
    let zoom_reset = MenuItemBuilder::with_id(ZOOM_RESET, "Actual Size")
        .accelerator("CmdOrCtrl+0")
        .build(app)?;
    let zoom_in = MenuItemBuilder::with_id(ZOOM_IN, "Zoom In")
        .accelerator("CmdOrCtrl+=")
        .build(app)?;
    let zoom_out = MenuItemBuilder::with_id(ZOOM_OUT, "Zoom Out")
        .accelerator("CmdOrCtrl+-")
        .build(app)?;
    let always_on_top = CheckMenuItemBuilder::with_id(ALWAYS_ON_TOP, "Always on Top")
        .checked(false)
        .accelerator("CmdOrCtrl+T")
        .build(app)?;
    let find = MenuItemBuilder::with_id(FIND, "Find")
        .accelerator("CmdOrCtrl+F")
        .build(app)?;
    let shortcuts_item = MenuItemBuilder::with_id(SHORTCUTS, "Keyboard Shortcuts").build(app)?;
    let report_issue = MenuItemBuilder::with_id(REPORT_ISSUE, "Report Issue").build(app)?;
    let check_updates =
        MenuItemBuilder::with_id(CHECK_UPDATES, "Check for Updates…").build(app)?;
    let reset_data = MenuItemBuilder::with_id(RESET_DATA, "Reset App Data…").build(app)?;
    let settings_item = MenuItemBuilder::with_id(SETTINGS, "Settings…")
        .accelerator("CmdOrCtrl+,")
        .build(app)?;

    #[cfg(target_os = "macos")]
    let app_menu = {
        let about =
            MenuItemBuilder::with_id(ABOUT, "About Google AI Studio (Unofficial)").build(app)?;
        let quit = MenuItemBuilder::with_id(APP_QUIT, "Quit")
            .accelerator("CmdOrCtrl+Q")
            .build(app)?;
        SubmenuBuilder::new(app, "Google AI Studio (Unofficial)")
            .item(&about)
            .separator()
            .item(&settings_item)
            .separator()
            .item(&PredefinedMenuItem::services(app, None)?)
            .separator()
            .item(&PredefinedMenuItem::hide(app, None)?)
            .item(&PredefinedMenuItem::hide_others(app, None)?)
            .item(&PredefinedMenuItem::show_all(app, None)?)
            .separator()
            .item(&quit)
            .build()?
    };

    let mut file_builder = SubmenuBuilder::new(app, "File").item(&new_chat).separator();
    #[cfg(target_os = "macos")]
    {
        file_builder = file_builder.item(&PredefinedMenuItem::close_window(app, None)?);
    }
    #[cfg(not(target_os = "macos"))]
    {
        let quit = MenuItemBuilder::with_id(APP_QUIT, "Quit")
            .accelerator("CmdOrCtrl+Q")
            .build(app)?;
        file_builder = file_builder.item(&settings_item).separator().item(&quit);
    }
    let file_menu = file_builder.build()?;

    let view_menu = SubmenuBuilder::new(app, "View")
        .item(&switch_mode)
        .separator()
        .item(&reload)
        .separator()
        .item(&zoom_reset)
        .item(&zoom_in)
        .item(&zoom_out)
        .separator()
        .item(&always_on_top)
        .build()?;

    let edit_menu = SubmenuBuilder::new(app, "Edit")
        .item(&PredefinedMenuItem::undo(app, None)?)
        .item(&PredefinedMenuItem::redo(app, None)?)
        .separator()
        .item(&PredefinedMenuItem::cut(app, None)?)
        .item(&PredefinedMenuItem::copy(app, None)?)
        .item(&PredefinedMenuItem::paste(app, None)?)
        .item(&PredefinedMenuItem::select_all(app, None)?)
        .separator()
        .item(&find)
        .build()?;

    let help_builder = SubmenuBuilder::new(app, "Help")
        .item(&shortcuts_item)
        .separator()
        .item(&report_issue)
        .item(&check_updates)
        .separator()
        .item(&reset_data);
    #[cfg(not(target_os = "macos"))]
    let help_builder = {
        let about = MenuItemBuilder::with_id(ABOUT, "About").build(app)?;
        help_builder.separator().item(&about)
    };
    let help_menu = help_builder.build()?;

    app.manage(AlwaysOnTopItem(always_on_top));

    let menu = MenuBuilder::new(app);
    #[cfg(target_os = "macos")]
    let menu = menu.item(&app_menu);
    menu.item(&file_menu)
        .item(&view_menu)
        .item(&edit_menu)
        .item(&help_menu)
        .build()
}

pub fn handle<R: Runtime>(app: &AppHandle<R>, id: &str) {
    match id {
        NEW_CHAT => window::new_chat(app),
        SWITCH_MODE => mode::switch(app),
        RELOAD => window::reload(app),
        ZOOM_IN => window::zoom(app, 1),
        ZOOM_OUT => window::zoom(app, -1),
        ZOOM_RESET => window::zoom(app, 0),
        ALWAYS_ON_TOP => {
            let on = window::toggle_always_on_top(app);
            let _ = app.state::<AlwaysOnTopItem<R>>().0.set_checked(on);
        }
        FIND => find::toggle(app),
        SHORTCUTS => shortcuts::show_window(app),
        SETTINGS => settings::show_window(app),
        REPORT_ISSUE => {
            if let Err(error) = app.opener().open_url(ISSUES_URL, None::<&str>) {
                eprintln!("failed to open issues page: {error}");
            }
        }
        CHECK_UPDATES => updater::check(app, true),
        RESET_DATA => reset::confirm(app),
        ABOUT => show_about(app),
        APP_QUIT => app.exit(0),
        _ => {}
    }
}

fn show_about<R: Runtime>(app: &AppHandle<R>) {
    let global = settings::get(app);
    let mut dialog = app
        .dialog()
        .message(format!(
            "Version: {}\n\nMode: {}\n\nShow / Hide: {}\nNew Chat: {}\n\nDeveloped by Homielab.com\nNot affiliated with Google.",
            app.package_info().version,
            mode::current(app).short_name(),
            shortcuts::display(&global.toggle_shortcut),
            shortcuts::display(&global.new_chat_shortcut),
        ))
        .title("Google AI Studio (Unofficial)")
        .kind(MessageDialogKind::Info);
    if let Some(window) = window::main_window(app) {
        dialog = dialog.parent(&window);
    }
    dialog.show(|_| {});
}
