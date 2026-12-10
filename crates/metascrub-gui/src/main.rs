//! The MetaScrub desktop app: a window over `metascrub-core`, with no
//! network access and no file access except through its own commands.

// No console window behind the app on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod run;
mod view;

use metascrub_text::{Language, Text};

fn main() {
    let text = Text::new(Language::detect());
    let app = tauri::Builder::default()
        .manage(commands::AppState::new(text))
        .invoke_handler(tauri::generate_handler![
            commands::start,
            commands::stop,
            commands::ui_text
        ])
        .run(tauri::generate_context!());
    if let Err(error) = app {
        eprintln!("MetaScrub couldn't start: {error}");
        std::process::exit(1);
    }
}
