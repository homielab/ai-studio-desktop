//! The two interfaces the app can show, the one chosen (saved in the app data
//! folder) and the first-run question.

use std::{fs, path::PathBuf, sync::Mutex};

use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogResult};

use crate::window::main_window;

pub(crate) const MODE_FILE: &str = "mode";
pub(crate) const FIRST_RUN_FILE: &str = "first-run-complete";

const LABEL_AISTUDIO: &str = "Google AI Studio";
const LABEL_GEMINI: &str = "Google Gemini";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    AiStudio,
    Gemini,
}

impl Mode {
    pub fn url(self) -> &'static str {
        match self {
            Mode::AiStudio => "https://aistudio.google.com",
            Mode::Gemini => "https://gemini.google.com",
        }
    }

    pub fn new_chat_url(self) -> &'static str {
        match self {
            Mode::AiStudio => "https://aistudio.google.com/prompts/new_chat",
            Mode::Gemini => "https://gemini.google.com/app",
        }
    }

    pub fn short_name(self) -> &'static str {
        match self {
            Mode::AiStudio => "AI Studio",
            Mode::Gemini => "Gemini",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Mode::AiStudio => "Google AI Studio (Unofficial)",
            Mode::Gemini => "Google Gemini (Unofficial)",
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Mode::AiStudio => "aistudio",
            Mode::Gemini => "gemini",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "aistudio" => Some(Mode::AiStudio),
            "gemini" => Some(Mode::Gemini),
            _ => None,
        }
    }

    fn other(self) -> Self {
        match self {
            Mode::AiStudio => Mode::Gemini,
            Mode::Gemini => Mode::AiStudio,
        }
    }
}

/// The mode in use, kept as app state.
#[derive(Default)]
pub struct CurrentMode(pub Mutex<Mode>);

pub(crate) fn data_file<R: Runtime>(app: &AppHandle<R>, name: &str) -> Option<PathBuf> {
    app.path().app_data_dir().ok().map(|dir| dir.join(name))
}

pub(crate) fn write_data_file<R: Runtime>(app: &AppHandle<R>, name: &str, contents: &str) {
    let Some(path) = data_file(app, name) else {
        return;
    };
    let result = path
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(&path, contents));
    if let Err(error) = result {
        eprintln!("failed to write {}: {error}", path.display());
    }
}

/// The saved mode, AI Studio when none was saved yet.
pub fn load<R: Runtime>(app: &AppHandle<R>) -> Mode {
    data_file(app, MODE_FILE)
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|value| Mode::parse(&value))
        .unwrap_or_default()
}

pub fn current<R: Runtime>(app: &AppHandle<R>) -> Mode {
    *app.state::<CurrentMode>().0.lock().unwrap()
}

/// Saves `mode`, loads its page in the main window and updates the title.
pub fn set<R: Runtime>(app: &AppHandle<R>, mode: Mode) {
    *app.state::<CurrentMode>().0.lock().unwrap() = mode;
    write_data_file(app, MODE_FILE, mode.as_str());
    if let Some(window) = main_window(app) {
        let _ = window.set_title(mode.title());
        let _ = window.navigate(mode.url().parse().expect("valid URL"));
    }
}

/// Switches between AI Studio and Gemini.
pub fn switch<R: Runtime>(app: &AppHandle<R>) {
    set(app, current(app).other());
}

/// On the very first launch, asks which interface to use. Closing the dialog
/// keeps AI Studio. The question is asked again only if the app quits before
/// it is answered.
pub fn ask_on_first_run<R: Runtime>(app: &AppHandle<R>) {
    let Some(flag) = data_file(app, FIRST_RUN_FILE) else {
        return;
    };
    if flag.exists() {
        return;
    }

    let mut dialog = app
        .dialog()
        .message("You can switch between them later in the View menu.")
        .title("Welcome! Which interface do you want to use?")
        .buttons(MessageDialogButtons::OkCancelCustom(
            LABEL_AISTUDIO.into(),
            LABEL_GEMINI.into(),
        ));
    if let Some(window) = main_window(app) {
        dialog = dialog.parent(&window);
    }

    let app = app.clone();
    dialog.show_with_result(move |result| {
        let mode = match result {
            MessageDialogResult::Custom(label) if label == LABEL_GEMINI => Mode::Gemini,
            _ => Mode::AiStudio,
        };
        if mode != current(&app) {
            set(&app, mode);
        } else {
            write_data_file(&app, MODE_FILE, mode.as_str());
        }
        write_data_file(&app, FIRST_RUN_FILE, "true");
    });
}

#[cfg(test)]
mod tests {
    use super::Mode;

    #[test]
    fn saved_value_round_trips() {
        for mode in [Mode::AiStudio, Mode::Gemini] {
            assert_eq!(Mode::parse(mode.as_str()), Some(mode));
        }
        assert_eq!(Mode::parse("gemini\n"), Some(Mode::Gemini));
        assert_eq!(Mode::parse("other"), None);
    }

    #[test]
    fn switch_alternates() {
        assert_eq!(Mode::AiStudio.other(), Mode::Gemini);
        assert_eq!(Mode::Gemini.other(), Mode::AiStudio);
    }

    #[test]
    fn new_chat_url_starts_with_mode_url() {
        for mode in [Mode::AiStudio, Mode::Gemini] {
            assert!(mode.new_chat_url().starts_with(mode.url()));
        }
    }
}
