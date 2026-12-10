//! One run of inspect, clean or verify, with its progress turned into
//! events for the window. Kept apart from Tauri so tests can run it.

use std::path::{Path, PathBuf};

use metascrub_core::model::FileReport;
use metascrub_core::{
    CancelToken, Command, Observer, Options, OutputMode, Request, TrackedChanges,
};
use metascrub_text::{self as messages, Tense, Text};
use serde::{Deserialize, Serialize};

use crate::view::{self, FileView};

/// What the window asks for.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartRequest {
    pub command: CommandName,
    pub paths: Vec<PathBuf>,
    #[serde(default)]
    pub dry_run: bool,
    #[serde(default)]
    pub output: Output,
    #[serde(default)]
    pub options: AppOptions,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CommandName {
    Inspect,
    Clean,
    Verify,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Output {
    #[default]
    NextToOriginal,
    Folder {
        path: PathBuf,
    },
    InPlace,
}

#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Changes {
    #[default]
    Undecided,
    Accept,
    Reject,
}

#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppOptions {
    pub keep_color_profile: bool,
    pub keep_file_times: bool,
    pub strip_orientation: bool,
    pub keep_comments: bool,
    pub keep_attachments: bool,
    pub keep_book_info: bool,
    pub keep_location: bool,
    pub tracked_changes: Changes,
    pub remove_junk: bool,
    pub rename: bool,
    pub checksums: bool,
    pub show_values: bool,
}

impl StartRequest {
    pub fn to_core(&self) -> Request {
        let command = match self.command {
            CommandName::Inspect => Command::Inspect,
            CommandName::Clean => Command::Clean,
            CommandName::Verify => Command::Verify,
        };
        let o = &self.options;
        Request {
            options: Options {
                keep_color_profile: o.keep_color_profile,
                keep_file_times: o.keep_file_times,
                strip_orientation: o.strip_orientation,
                keep_comments: o.keep_comments,
                keep_attachments: o.keep_attachments,
                keep_book_info: o.keep_book_info,
                keep_location: o.keep_location,
                tracked_changes: match o.tracked_changes {
                    Changes::Undecided => TrackedChanges::Undecided,
                    Changes::Accept => TrackedChanges::Accept,
                    Changes::Reject => TrackedChanges::Reject,
                },
            },
            output: match &self.output {
                Output::NextToOriginal => OutputMode::NextToOriginal,
                Output::Folder { path } => OutputMode::Directory(path.clone()),
                Output::InPlace => OutputMode::InPlace,
            },
            dry_run: self.command == CommandName::Clean && self.dry_run,
            // A dropped folder means everything inside it.
            recursive: true,
            remove_junk: o.remove_junk,
            rename: o.rename,
            checksums: o.checksums,
            ..Request::new(command, self.paths.clone())
        }
    }

    fn tense(&self) -> Tense {
        match (self.command, self.dry_run) {
            (CommandName::Clean, true) => Tense::Conditional,
            (CommandName::Clean, false) => Tense::Past,
            _ => Tense::Future,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum RunEvent {
    Planned {
        total: usize,
    },
    FileStarted {
        path: String,
    },
    FileFinished {
        file: FileView,
    },
    /// `summary` reads like the command line's last line.
    Finished {
        summary: Vec<String>,
    },
}

struct Forward<'a> {
    text: &'a Text,
    tense: Tense,
    show_values: bool,
    emit: &'a (dyn Fn(RunEvent) + Sync),
}

impl Observer for Forward<'_> {
    fn planned(&self, total: usize) {
        (self.emit)(RunEvent::Planned { total });
    }

    fn file_started(&self, path: &Path) {
        (self.emit)(RunEvent::FileStarted {
            path: messages::path(path),
        });
    }

    fn file_finished(&self, report: &FileReport) {
        let file = view::file(report, self.text, self.tense, self.show_values);
        (self.emit)(RunEvent::FileFinished { file });
    }
}

/// Runs to the end (or until `cancel`), emitting progress on the way, and
/// returns the closing event so the caller can tidy up before sending it.
pub fn run(
    request: &StartRequest,
    text: &Text,
    cancel: &CancelToken,
    emit: &(dyn Fn(RunEvent) + Sync),
) -> RunEvent {
    let core = request.to_core();
    let forward = Forward {
        text,
        tense: request.tense(),
        show_values: request.options.show_values,
        emit,
    };
    let report = metascrub_core::run(&core, &forward, cancel);
    RunEvent::Finished {
        summary: text.summary(&report, core.command, core.dry_run),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

    use std::sync::Mutex;

    use metascrub_text::Language;

    use super::*;
    use crate::view::Status;

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/generated")
            .join(name)
    }

    fn inspect(paths: Vec<PathBuf>, show_values: bool) -> StartRequest {
        StartRequest {
            command: CommandName::Inspect,
            paths,
            dry_run: false,
            output: Output::NextToOriginal,
            options: AppOptions {
                show_values,
                ..AppOptions::default()
            },
        }
    }

    fn collect(request: &StartRequest, language: Language, cancel: &CancelToken) -> Vec<RunEvent> {
        let events = Mutex::new(Vec::new());
        let text = Text::new(language);
        let last = run(request, &text, cancel, &|event| {
            events.lock().unwrap().push(event);
        });
        let mut events = events.into_inner().unwrap();
        events.push(last);
        events
    }

    fn files(events: &[RunEvent]) -> Vec<&FileView> {
        events
            .iter()
            .filter_map(|e| match e {
                RunEvent::FileFinished { file } => Some(file),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn reports_progress_then_a_summary() {
        let request = inspect(vec![fixture("jpeg/camera.jpg")], false);
        let events = collect(&request, Language::English, &CancelToken::new());
        assert!(matches!(events[0], RunEvent::Planned { total: 1 }));
        assert!(matches!(events[1], RunEvent::FileStarted { .. }));
        let files = files(&events);
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].status, Status::Inspected);
        assert_eq!(files[0].kind, "JPEG image");
        assert!(!files[0].findings.is_empty());
        match events.last().unwrap() {
            RunEvent::Finished { summary } => {
                assert_eq!(summary, &["1 file inspected, 1 with hidden metadata"]);
            }
            other => panic!("expected the summary last, got {other:?}"),
        }
    }

    #[test]
    fn values_are_hidden_unless_asked() {
        let camera = fixture("jpeg/camera.jpg");
        let hidden = collect(
            &inspect(vec![camera.clone()], false),
            Language::English,
            &CancelToken::new(),
        );
        assert!(files(&hidden)[0].findings.iter().all(|f| f.value.is_none()));
        let shown = collect(
            &inspect(vec![camera], true),
            Language::English,
            &CancelToken::new(),
        );
        assert!(files(&shown)[0].findings.iter().any(|f| f.value.is_some()));
    }

    #[test]
    fn speaks_the_chosen_language() {
        let request = inspect(vec![fixture("jpeg/camera.jpg")], false);
        let events = collect(&request, Language::Portuguese, &CancelToken::new());
        assert_eq!(files(&events)[0].kind, "imagem JPEG");
    }

    #[test]
    fn stopping_before_the_start_processes_nothing() {
        let cancel = CancelToken::new();
        cancel.cancel();
        let request = inspect(
            vec![fixture("jpeg/camera.jpg"), fixture("png/text-chunks.png")],
            false,
        );
        let events = collect(&request, Language::English, &cancel);
        assert!(files(&events).iter().all(|f| f.status == Status::Cancelled));
        match events.last().unwrap() {
            RunEvent::Finished { summary } => {
                assert!(
                    summary.iter().any(|part| part.contains("not processed")),
                    "{summary:?}"
                );
            }
            other => panic!("expected the summary last, got {other:?}"),
        }
    }

    #[test]
    fn reads_what_the_window_sends() {
        let request: StartRequest = serde_json::from_str(
            r#"{
                "command": "clean",
                "paths": ["photos"],
                "dryRun": true,
                "output": { "kind": "folder", "path": "shared" },
                "options": { "keepLocation": true, "trackedChanges": "accept", "rename": true }
            }"#,
        )
        .unwrap();
        let core = request.to_core();
        assert_eq!(core.command, Command::Clean);
        assert!(core.dry_run && core.recursive && core.rename);
        assert!(core.options.keep_location);
        assert_eq!(core.options.tracked_changes, TrackedChanges::Accept);
        assert!(matches!(core.output, OutputMode::Directory(ref p) if p == Path::new("shared")));
    }

    #[test]
    fn only_clean_has_a_dry_run() {
        let mut request = inspect(vec![], false);
        request.dry_run = true;
        assert!(!request.to_core().dry_run);
    }
}
