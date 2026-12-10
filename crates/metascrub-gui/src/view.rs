//! What the window shows about each file, already in the user's language,
//! so the frontend displays text and never translates or interprets codes.

use metascrub_core::model::{FailureKind, FileReport, Finding, Outcome, Risk};
use metascrub_text::report::human;
use metascrub_text::{self as messages, Tense, Text};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    Inspected,
    Cleaned,
    WouldClean,
    Copied,
    WouldCopy,
    Removed,
    WouldRemove,
    Verified,
    Remaining,
    Skipped,
    Failed,
    NeedsDecision,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Level {
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileView {
    /// For display: control characters are replaced.
    pub path: String,
    /// The path as given, to name this file in another run.
    pub source: String,
    /// Where the cleaned copy went, when it isn't the original's place.
    pub output: Option<String>,
    pub kind: String,
    pub status: Status,
    /// A sentence about the outcome (why it was skipped, what to decide…).
    pub message: Option<String>,
    /// How many pieces of hidden metadata cleaning removes (or removed).
    pub found: usize,
    pub findings: Vec<FindingView>,
    pub checksums: Option<ChecksumView>,
}

/// One line of the report: findings that read the same are merged, like
/// the command line does.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FindingView {
    pub level: Level,
    pub what: String,
    /// Empty unless values were asked for.
    pub values: Vec<String>,
    pub outcome: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChecksumView {
    pub before: String,
    pub after: Option<String>,
}

pub fn file(file: &FileReport, text: &Text, tense: Tense, show_values: bool) -> FileView {
    let status = match &file.outcome {
        Outcome::Inspected => Status::Inspected,
        Outcome::Cleaned => Status::Cleaned,
        Outcome::WouldClean => Status::WouldClean,
        Outcome::Copied => Status::Copied,
        Outcome::WouldCopy => Status::WouldCopy,
        Outcome::Removed => Status::Removed,
        Outcome::WouldRemove => Status::WouldRemove,
        Outcome::Verified => Status::Verified,
        Outcome::RemainingMetadata => Status::Remaining,
        Outcome::Skipped(_) => Status::Skipped,
        Outcome::Failed(f) if f.kind == FailureKind::Cancelled => Status::Cancelled,
        Outcome::Failed(_) => Status::Failed,
        Outcome::NeedsDecision(_) => Status::NeedsDecision,
    };
    let message = match &file.outcome {
        Outcome::Skipped(reason) => Some(text.skip_reason(*reason, file.format)),
        Outcome::Failed(failure) => Some(text.failure(failure.kind)),
        Outcome::NeedsDecision(decision) => Some(text.decision(*decision)),
        Outcome::Copied => Some(text.get("outcome-copied")),
        Outcome::WouldCopy => Some(text.get("outcome-would-copy")),
        Outcome::Removed => Some(text.get("outcome-removed")),
        Outcome::WouldRemove => Some(text.get("outcome-would-remove")),
        Outcome::Verified => Some(text.get("outcome-verified")),
        Outcome::RemainingMetadata => Some(text.get("outcome-remaining")),
        Outcome::Inspected | Outcome::Cleaned | Outcome::WouldClean if file.findings.is_empty() => {
            Some(text.get("outcome-nothing-found"))
        }
        _ => None,
    };
    // Nothing was written for a file waiting on a decision, so its findings
    // say what cleaning will do once decided.
    let tense = match (&file.outcome, tense) {
        (Outcome::NeedsDecision(_), Tense::Past) => Tense::Future,
        _ => tense,
    };
    let shown: Vec<&Finding> = file
        .findings
        .iter()
        .filter(|f| {
            file.outcome != Outcome::RemainingMetadata
                || !f.disposition.is_acceptable_after_cleaning()
        })
        .collect();
    let mut findings = Vec::new();
    for (risk, level) in [
        (Risk::High, Level::High),
        (Risk::Medium, Level::Medium),
        (Risk::Low, Level::Low),
    ] {
        let group: Vec<&Finding> = shown.iter().copied().filter(|f| f.risk == risk).collect();
        for line in human::lines(&group, text, false) {
            findings.push(FindingView {
                level,
                what: text.finding(line.kind),
                values: if show_values { line.values } else { Vec::new() },
                outcome: if line.also_reset {
                    text.removed_or_reset(tense)
                } else {
                    text.disposition(line.kind, line.disposition, tense)
                },
            });
        }
    }
    FileView {
        path: messages::path(&file.path),
        source: file.path.to_string_lossy().into_owned(),
        output: file
            .output
            .as_ref()
            .filter(|output| *output != &file.path)
            .map(|output| messages::path(output)),
        kind: match file.format {
            Some(format) => text.format(format),
            None => text.get("format-file"),
        },
        status,
        message,
        found: file
            .findings
            .iter()
            .filter(|f| !f.disposition.is_acceptable_after_cleaning())
            .count(),
        findings,
        checksums: file.checksums.as_ref().map(|c| ChecksumView {
            before: c.original.clone(),
            after: c.output.clone(),
        }),
    }
}
