//! `metascrub` command-line tool.

mod args;
mod docs;
mod exit;
mod logging;
mod progress;

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::OnceLock;

use clap::{CommandFactory, Parser, error::ErrorKind};
use metascrub_core::model::RunReport;
use metascrub_core::{
    CancelToken, Command as CoreCommand, Options, OutputMode, Request, TrackedChanges,
};

use args::{Cli, Command, KeepArgs, KeepItem, OutputArgs};
use metascrub_text::report::{self, Mode, Settings, Verbosity};
use metascrub_text::{self as messages, Language, Text};
use progress::Progress;

static TEXT: OnceLock<Text> = OnceLock::new();

fn main() -> ExitCode {
    let cli = Cli::parse();
    let text = TEXT.get_or_init(|| Text::new(Language::detect()));
    if cli.output.no_color {
        anstream::ColorChoice::Never.write_global();
    }

    let (mode, mut request) = match cli.command {
        Command::Completions { shell } => {
            return printed(docs::completions(shell, &mut io::stdout().lock()));
        }
        Command::Man { page } => return printed(docs::manual(page, &mut io::stdout().lock())),
        Command::Inspect {
            paths,
            recursive,
            keep,
        } => (
            Mode::Inspect,
            Request {
                options: options(&keep, TrackedChanges::Undecided),
                recursive,
                ..Request::new(CoreCommand::Inspect, paths)
            },
        ),
        Command::Clean {
            paths,
            recursive,
            output,
            in_place,
            dry_run,
            accept_changes,
            reject_changes,
            remove_junk,
            rename,
            keep,
        } => {
            if remove_junk && output.is_none() && !in_place {
                usage_error(&text.get("error-remove-junk"));
            }
            let tracked_changes = match (accept_changes, reject_changes) {
                (true, _) => TrackedChanges::Accept,
                (_, true) => TrackedChanges::Reject,
                _ => TrackedChanges::Undecided,
            };
            let output = match (output, in_place) {
                (Some(dir), _) => OutputMode::Directory(dir),
                (None, true) => OutputMode::InPlace,
                (None, false) => OutputMode::NextToOriginal,
            };
            (
                Mode::Clean { dry_run },
                Request {
                    options: options(&keep, tracked_changes),
                    output,
                    dry_run,
                    recursive,
                    remove_junk,
                    rename,
                    ..Request::new(CoreCommand::Clean, paths)
                },
            )
        }
        Command::Verify {
            paths,
            recursive,
            keep,
        } => (
            Mode::Verify,
            Request {
                options: options(&keep, TrackedChanges::Undecided),
                recursive,
                ..Request::new(CoreCommand::Verify, paths)
            },
        ),
    };
    if !request.recursive {
        reject_folders(&request.paths, text);
    }
    request.checksums = cli.output.checksums;
    request.log_names = cli.output.show_values;
    let log = logging::init(cli.output.log.as_deref(), cli.output.show_values, text)
        .unwrap_or_else(|message| usage_error(&message));
    request.ignore.extend(log.clone());

    let progress = Progress::new(!cli.output.quiet);
    let cancel = CancelToken::new();
    stop_on_ctrl_c(&cancel, &progress, text);
    let report = metascrub_core::run(&request, &progress, &cancel);
    progress.finish();
    let settings = settings(mode, &cli.output, text);
    // A closed pipe (e.g. `| head`) is not an error worth reporting.
    let _ = print(&report, &settings, cli.output.json);
    if let Some(log) = log {
        eprintln!("{} {}", text.get("log-written"), messages::path(&log));
    }
    exit::exit_code(&report)
}

/// A closed pipe (e.g. `| head`) is not an error worth reporting.
fn printed(result: io::Result<()>) -> ExitCode {
    match result {
        Err(e) if e.kind() != io::ErrorKind::BrokenPipe => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
        _ => ExitCode::SUCCESS,
    }
}

fn options(keep: &KeepArgs, tracked_changes: TrackedChanges) -> Options {
    Options {
        keep_color_profile: keep.keep.contains(&KeepItem::ColorProfile),
        keep_file_times: keep.keep.contains(&KeepItem::FileTimes),
        strip_orientation: keep.strip_orientation,
        keep_comments: keep.keep.contains(&KeepItem::Comments),
        keep_attachments: keep.keep.contains(&KeepItem::Attachments),
        keep_book_info: keep.keep.contains(&KeepItem::BookInfo),
        keep_location: keep.keep.contains(&KeepItem::Location),
        tracked_changes,
    }
}

fn settings(mode: Mode, output: &OutputArgs, text: &'static Text) -> Settings<'static> {
    let verbosity = if output.quiet {
        Verbosity::Quiet
    } else if output.verbose {
        Verbosity::Verbose
    } else {
        Verbosity::Normal
    };
    Settings {
        text,
        mode,
        show_values: output.show_values,
        verbosity,
    }
}

fn print(report: &RunReport, settings: &Settings<'_>, json: bool) -> io::Result<()> {
    if json {
        let mut out = io::stdout().lock();
        serde_json::to_writer_pretty(&mut out, &report::json::render(report, settings))?;
        writeln!(out)
    } else {
        report::human::render(report, settings, &mut anstream::stdout().lock())
    }
}

fn reject_folders(paths: &[PathBuf], text: &Text) {
    if let Some(folder) = paths.iter().find(|p| p.is_dir()) {
        usage_error(&text.get_with("error-folder", &[("path", messages::path(folder).into())]));
    }
}

fn usage_error(message: &str) -> ! {
    Cli::command()
        .error(ErrorKind::InvalidValue, message)
        .exit()
}

/// The first Ctrl+C lets the files in progress finish, so no output is left
/// half-written. A second one stops at once and may leave a temporary
/// `.metascrub-*.tmp` file behind.
fn stop_on_ctrl_c(cancel: &CancelToken, progress: &Progress, text: &Text) {
    let cancel = cancel.clone();
    let progress = progress.clone();
    let stopping = text.get("stopping");
    // Without a handler, Ctrl+C still stops the program the usual way.
    let _ = ctrlc::set_handler(move || {
        if cancel.is_cancelled() {
            std::process::exit(exit::INTERRUPTED.into());
        }
        cancel.cancel();
        progress.notice(&stopping);
    });
}
