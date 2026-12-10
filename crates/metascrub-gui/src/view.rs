//! What the window shows about each file, already in the user's language,
//! so the frontend displays text and never translates or interprets codes.

use metascrub_core::model::{FailureKind, FileReport, Finding, Outcome, Risk};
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
    pub path: String,
    /// Where the cleaned copy went, when it isn't the original's place.
    pub output: Option<String>,
    pub kind: String,
    pub status: Status,
    /// A sentence about the outcome (why it was skipped, what to decide…).
    pub message: Option<String>,
    pub findings: Vec<FindingView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FindingView {
    pub level: Level,
    pub what: String,
    /// Only when the user asked to see values.
    pub value: Option<String>,
    pub outcome: String,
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
    let findings = file
        .findings
        .iter()
        .filter(|f| {
            file.outcome != Outcome::RemainingMetadata
                || !f.disposition.is_acceptable_after_cleaning()
        })
        .map(|f| finding(f, text, tense, show_values))
        .collect();
    FileView {
        path: messages::path(&file.path),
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
        findings,
    }
}

fn finding(finding: &Finding, text: &Text, tense: Tense, show_values: bool) -> FindingView {
    FindingView {
        level: match finding.risk {
            Risk::High => Level::High,
            Risk::Medium => Level::Medium,
            _ => Level::Low,
        },
        what: text.finding(finding.kind),
        value: if show_values {
            text.value(finding)
        } else {
            None
        },
        outcome: text.disposition(finding.kind, finding.disposition, tense),
    }
}
