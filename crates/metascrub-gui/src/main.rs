//! The MetaScrub desktop app: a window over `metascrub-core`, with no
//! network access and no file access except through its own commands.

// No console window behind the app on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(any(windows, test))]
mod cli_path;
mod commands;
mod run;
mod view;
mod window;

use metascrub_text::{Language, Text};

fn main() {
    #[cfg(windows)]
    // args() would panic on a file name that isn't valid Unicode.
    if let Some(request) = std::env::args_os()
        .nth(1)
        .as_deref()
        .and_then(std::ffi::OsStr::to_str)
        .and_then(cli_path::Request::from_arg)
    {
        std::process::exit(cli_path::run(request));
    }
    let text = Text::new(Language::detect());
    let app = tauri::Builder::default()
        // Its Rust side only: the window has no dialog permissions.
        .plugin(tauri_plugin_dialog::init())
        .manage(commands::AppState::new(text))
        .setup(|app| Ok(window::open(app)?))
        .invoke_handler(tauri::generate_handler![
            commands::start,
            commands::stop,
            commands::ui_text,
            commands::choose,
            commands::startup_paths,
            commands::load_settings,
            commands::save_settings,
            commands::export_report,
            commands::open_releases,
        ])
        .run(tauri::generate_context!());
    if let Err(error) = app {
        eprintln!("MetaScrub couldn't start: {error}");
        std::process::exit(1);
    }
}
