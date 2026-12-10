//! The only things the window can ask the Rust side to do.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use metascrub_core::CancelToken;
use metascrub_text::Text;
use tauri::{AppHandle, Emitter, State};

use crate::run::{self, StartRequest};

const EVENT: &str = "run";

#[derive(Debug)]
pub struct AppState {
    text: Arc<Text>,
    /// The run in progress, so Stop can reach it; one at a time.
    running: Arc<Mutex<Option<CancelToken>>>,
}

impl AppState {
    pub fn new(text: Text) -> Self {
        Self {
            text: Arc::new(text),
            running: Arc::new(Mutex::new(None)),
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
    let finish = Finish(Arc::clone(&state.running));
    std::thread::spawn(move || {
        let emit = |event| {
            let _ = app.emit(EVENT, event);
        };
        let finished = run::run(&request, &text, &cancel, &emit);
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

/// Every label the window shows, in the user's language.
#[tauri::command]
pub fn ui_text(state: State<'_, AppState>) -> BTreeMap<String, String> {
    let mut labels: BTreeMap<String, String> = state.text.plain_messages().into_iter().collect();
    labels.insert(
        "language".to_owned(),
        state.text.language().tag().to_owned(),
    );
    labels
}
