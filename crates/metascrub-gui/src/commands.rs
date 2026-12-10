//! The only things the window can ask the Rust side to do. Files are read
//! and written here, never by the window itself.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use metascrub_core::model::RunReport;
use metascrub_core::{CancelToken, Command};
use metascrub_text::Text;
use metascrub_text::report::{self, Mode, Verbosity};
use serde::Deserialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::{DialogExt, FilePath};

use crate::run::{self, Settings, StartRequest};

const EVENT: &str = "run";
const SETTINGS_FILE: &str = "settings.json";
const RELEASES: &str = "https://github.com/joaopedro17/metascrub/releases";

/// The results on screen, kept for exporting and for updating after a
/// decision.
#[derive(Debug)]
struct Shown {
    report: RunReport,
    command: Command,
    dry_run: bool,
}

#[derive(Debug)]
pub struct AppState {
    text: Arc<Text>,
    /// The run in progress, so Stop can reach it; one at a time.
    running: Arc<Mutex<Option<CancelToken>>>,
    shown: Arc<Mutex<Option<Shown>>>,
}

impl AppState {
    pub fn new(text: Text) -> Self {
        Self {
            text: Arc::new(text),
            running: Arc::new(Mutex::new(None)),
            shown: Arc::new(Mutex::new(None)),
        }
    }
}

/// Frees the slot even if the run panics, so the window isn't stuck busy.
struct Finish(Arc<Mutex<Option<CancelToken>>>);

impl Drop for Finish {
    fn drop(&mut self) {
        if let Ok(mut running) = self.0.lock() {
            *running = None;
        }
    }
}

/// Starts a run on its own thread; progress arrives as `run` events.
#[tauri::command]
pub fn start(
    app: AppHandle,
    state: State<'_, AppState>,
    request: StartRequest,
) -> Result<(), String> {
    let cancel = {
        let mut running = state
            .running
            .lock()
            .map_err(|_| state.text.get("app-busy"))?;
        if running.is_some() {
            return Err(state.text.get("app-busy"));
        }
        let cancel = CancelToken::new();
        *running = Some(cancel.clone());
        cancel
    };
    let text = Arc::clone(&state.text);
    let shown = Arc::clone(&state.shown);
    let finish = Finish(Arc::clone(&state.running));
    std::thread::spawn(move || {
        let emit = |event| {
            let _ = app.emit(EVENT, event);
        };
        let report = run::run(&request, &text, &cancel, &emit);
        let core = request.to_core();
        let finished = match shown.lock() {
            Ok(mut shown) => {
                let current = match shown.take() {
                    Some(mut current) if request.update => {
                        run::merge(&mut current.report, report);
                        current
                    }
                    _ => Shown {
                        report,
                        command: core.command,
                        dry_run: core.dry_run,
                    },
                };
                let event = run::finished(&current.report, current.command, current.dry_run, &text);
                *shown = Some(current);
                event
            }
            Err(_) => run::finished(&report, core.command, core.dry_run, &text),
        };
        // Free first: the window may start another run as soon as it hears.
        drop(finish);
        emit(finished);
    });
    Ok(())
}

/// Files already started finish; the rest are reported as not processed.
#[tauri::command]
pub fn stop(state: State<'_, AppState>) {
    if let Ok(running) = state.running.lock()
        && let Some(cancel) = running.as_ref()
    {
        cancel.cancel();
    }
}

/// Every label the window shows, in the user's language, and the version.
#[tauri::command]
pub fn ui_text(state: State<'_, AppState>) -> BTreeMap<String, String> {
    let mut labels: BTreeMap<String, String> = state.text.plain_messages().into_iter().collect();
    labels.insert(
        "language".to_owned(),
        state.text.language().tag().to_owned(),
    );
    labels.insert("version".to_owned(), env!("CARGO_PKG_VERSION").to_owned());
    labels
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Choose {
    Files,
    Folder,
}

/// The system's file chooser. Empty when cancelled.
#[tauri::command(async)]
pub fn choose(app: AppHandle, what: Choose) -> Vec<String> {
    let dialog = app.dialog().file();
    let picked = match what {
        Choose::Files => dialog.blocking_pick_files().unwrap_or_default(),
        Choose::Folder => dialog.blocking_pick_folder().into_iter().collect(),
    };
    picked.into_iter().filter_map(path_text).collect()
}

fn path_text(path: FilePath) -> Option<String> {
    path.into_path()
        .ok()
        .map(|p| p.to_string_lossy().into_owned())
}

/// Files given on the command line (or by the right-click menu, later),
/// to inspect as soon as the window opens.
#[tauri::command]
pub fn startup_paths() -> Vec<String> {
    let given = std::env::args_os().skip(1).map(PathBuf::from);
    #[cfg(feature = "e2e")]
    let given = given.chain(
        std::env::var_os("METASCRUB_E2E_OPEN")
            .map(|list| std::env::split_paths(&list).collect::<Vec<_>>())
            .unwrap_or_default(),
    );
    given
        .filter(|path| path.exists())
        .map(|path| path.to_string_lossy().into_owned())
        .collect()
}

fn settings_path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|dir| dir.join(SETTINGS_FILE))
}

/// The remembered options; the defaults if there are none or they can't
/// be read.
#[tauri::command]
pub fn load_settings(app: AppHandle) -> Settings {
    settings_path(&app)
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

#[tauri::command]
pub fn save_settings(app: AppHandle, settings: Settings) -> Result<(), String> {
    let path = settings_path(&app).ok_or("no settings folder")?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_vec_pretty(&settings).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExportFormat {
    Json,
    Text,
}

/// Saves the results on screen as the command line would print them, to
/// a file the user picks. Returns where it went, or nothing if cancelled.
#[tauri::command(async)]
pub fn export_report(
    app: AppHandle,
    state: State<'_, AppState>,
    format: ExportFormat,
    show_values: bool,
) -> Result<Option<String>, String> {
    let bytes = {
        let shown = state.shown.lock().map_err(|e| e.to_string())?;
        let shown = shown.as_ref().ok_or("nothing to export")?;
        render(shown, &state.text, format, show_values)?
    };
    let name = match format {
        ExportFormat::Json => "metascrub-report.json",
        ExportFormat::Text => "metascrub-report.txt",
    };
    let Some(path) = app
        .dialog()
        .file()
        .set_file_name(name)
        .blocking_save_file()
        .and_then(|p| p.into_path().ok())
    else {
        return Ok(None);
    };
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(Some(metascrub_text::path(&path)))
}

fn render(
    shown: &Shown,
    text: &Text,
    format: ExportFormat,
    show_values: bool,
) -> Result<Vec<u8>, String> {
    let mode = match shown.command {
        Command::Clean => Mode::Clean {
            dry_run: shown.dry_run,
        },
        Command::Verify => Mode::Verify,
        _ => Mode::Inspect,
    };
    let settings = report::Settings {
        text,
        mode,
        show_values,
        verbosity: Verbosity::Normal,
    };
    match format {
        ExportFormat::Json => {
            let mut bytes =
                serde_json::to_vec_pretty(&report::json::render(&shown.report, &settings))
                    .map_err(|e| e.to_string())?;
            bytes.push(b'\n');
            Ok(bytes)
        }
        ExportFormat::Text => {
            let mut styled = Vec::new();
            report::human::render(&shown.report, &settings, &mut styled)
                .map_err(|e| e.to_string())?;
            Ok(anstream::adapter::strip_bytes(&styled).into_vec())
        }
    }
}

/// Opens the releases page in the browser; the app itself never goes online.
/// The address is fixed, so nothing from the window reaches the command.
#[tauri::command]
pub fn open_releases() -> Result<(), String> {
    let opener = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    std::process::Command::new(opener)
        .arg(RELEASES)
        .spawn()
        .map(drop)
        .map_err(|e| e.to_string())
}
