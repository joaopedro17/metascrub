//! Every sentence a user reads, in English and Brazilian Portuguese. The core
//! only returns codes; the wording lives in `locales/*.ftl` (Fluent).

mod language;
pub mod report;

use std::fmt;
use std::path::Path;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use metascrub_core::Command;
use metascrub_core::model::{
    Decision, Disposition, FailureKind, Finding, FindingKind, FormatId, KeepReason, Outcome, Risk,
    RunReport, SkipReason, Value,
};
use unic_langid::LanguageIdentifier;

pub use language::Language;

const MAX_VALUE_CHARS: usize = 80;

const ENGLISH: &str = include_str!("../locales/en.ftl");
const PORTUGUESE: &str = include_str!("../locales/pt-BR.ftl");

/// When the action happens, relative to the command being run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tense {
    /// `inspect` and `verify`: what `clean` would do.
    Future,
    /// `clean --dry-run`.
    Conditional,
    /// `clean`.
    Past,
}

impl Tense {
    fn key(self) -> &'static str {
        match self {
            Self::Future => "future",
            Self::Conditional => "conditional",
            Self::Past => "past",
        }
    }
}

/// The catalog for one language.
pub struct Text {
    language: Language,
    bundle: FluentBundle<FluentResource>,
}

impl fmt::Debug for Text {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Text")
            .field("language", &self.language)
            .finish_non_exhaustive()
    }
}

impl Text {
    pub fn new(language: Language) -> Self {
        let source = match language {
            Language::English => ENGLISH,
            Language::Portuguese => PORTUGUESE,
        };
        let id: LanguageIdentifier = language.tag().parse().unwrap_or_default();
        let mut bundle = FluentBundle::new_concurrent(vec![id]);
        // Unicode isolation marks around values would reach terminals and
        // copied reports as invisible characters.
        bundle.set_use_isolating(false);
        // Both catalogs are compiled in and checked by the tests below.
        let resource = FluentResource::try_new(source.to_owned()).unwrap_or_else(|(r, _)| r);
        let _ = bundle.add_resource(resource);
        Self { language, bundle }
    }

    pub fn language(&self) -> Language {
        self.language
    }

    /// A message without arguments.
    pub fn get(&self, id: &str) -> String {
        self.render(id, None)
    }

    /// A message with arguments; numbers choose the plural form.
    pub fn get_with<'a>(&self, id: &str, args: &[(&'a str, FluentValue<'a>)]) -> String {
        let mut fluent = FluentArgs::new();
        for (name, value) in args {
            fluent.set(*name, value.clone());
        }
        self.render(id, Some(&fluent))
    }

    pub fn count(&self, id: &str, count: usize) -> String {
        self.get_with(id, &[("count", count.into())])
    }

    fn render(&self, id: &str, args: Option<&FluentArgs<'_>>) -> String {
        let Some(pattern) = self.bundle.get_message(id).and_then(|m| m.value()) else {
            debug_assert!(false, "no message `{id}`");
            return id.to_owned();
        };
        let mut errors = Vec::new();
        let text = self.bundle.format_pattern(pattern, args, &mut errors);
        debug_assert!(errors.is_empty(), "message `{id}`: {errors:?}");
        text.into_owned()
    }

    pub fn finding(&self, kind: FindingKind) -> String {
        use FindingKind::*;
        self.get(match kind {
            GpsLocation => "finding-gps-location",
            PersonName => "finding-person-name",
            DeviceSerial => "finding-device-serial",
            FilePath => "finding-file-path",
            DownloadUrl => "finding-download-url",
            Thumbnail => "finding-thumbnail",
            HiddenImage => "finding-hidden-image",
            TrailingData => "finding-trailing-data",
            TrackedChanges => "finding-tracked-changes",
            Comment => "finding-comment",
            EmbeddedFile => "finding-embedded-file",
            Macros => "finding-macros",
            EarlierVersions => "finding-earlier-versions",
            UnreadFile => "finding-unread-file",
            SymbolicLink => "finding-symbolic-link",
            FormData => "finding-form-data",
            TextTrack => "finding-text-track",
            HiddenContent => "finding-hidden-content",
            JunkFile => "finding-junk-file",
            Description => "finding-description",
            Organization => "finding-organization",
            CustomProperty => "finding-custom-property",
            FileAttribute => "finding-file-attribute",
            DeviceModel => "finding-device-model",
            Software => "finding-software",
            Timestamp => "finding-timestamp",
            FileName => "finding-file-name",
            DocumentId => "finding-document-id",
            UnknownMetadata => "finding-unknown-metadata",
            ColorProfile => "finding-color-profile",
            Orientation => "finding-orientation",
            CoverArt => "finding-cover-art",
            TechnicalInfo => "finding-technical-info",
            ExtensionMismatch => "finding-extension-mismatch",
            _ => "finding-other",
        })
    }

    pub fn risk(&self, risk: Risk) -> String {
        self.get(match risk {
            Risk::High => "risk-high",
            Risk::Medium => "risk-medium",
            _ => "risk-low",
        })
    }

    pub fn disposition(&self, kind: FindingKind, disposition: Disposition, tense: Tense) -> String {
        let id = match disposition {
            // Left alone only because the option that fixes them wasn't given.
            Disposition::Warn if kind == FindingKind::JunkFile => "disposition-junk-left",
            Disposition::Warn if kind == FindingKind::FileName => "disposition-name-left",
            Disposition::Remove => "disposition-remove",
            Disposition::Normalize => "disposition-reset",
            Disposition::Keep(KeepReason::RequiredToRender) => "disposition-keep-to-render",
            Disposition::Keep(KeepReason::StandardColorProfile) => {
                "disposition-keep-standard-profile"
            }
            Disposition::Keep(KeepReason::UserRequested) => "disposition-keep-asked",
            Disposition::Keep(KeepReason::NotWritten) => "disposition-keep-not-written",
            Disposition::Keep(KeepReason::RequiredToPlay) => "disposition-keep-to-play",
            Disposition::Keep(KeepReason::PartOfImage) => "disposition-keep-part-of-image",
            Disposition::Warn => "disposition-warn",
            Disposition::Blocks(_) => "disposition-blocks",
        };
        self.get_with(id, &[("tense", tense.key().into())])
    }

    pub fn removed_or_reset(&self, tense: Tense) -> String {
        self.get_with(
            "disposition-remove-or-reset",
            &[("tense", tense.key().into())],
        )
    }

    /// What to do about a file that needs a decision.
    pub fn decision(&self, decision: Decision) -> String {
        match decision {
            Decision::TrackedChanges => self.get("decision-tracked-changes"),
        }
    }

    pub fn value(&self, finding: &Finding) -> Option<String> {
        let text = match finding.value.as_ref()? {
            Value::Text(text) => text.clone(),
            Value::Integer(n) => {
                let id = match finding.kind {
                    FindingKind::Orientation => return Some(self.orientation(*n)),
                    FindingKind::TechnicalInfo
                    | FindingKind::UnknownMetadata
                    | FindingKind::DocumentId
                    | FindingKind::CustomProperty => "value-fields",
                    FindingKind::TrackedChanges => "value-changes",
                    FindingKind::EarlierVersions => "value-earlier-versions",
                    FindingKind::Macros => "value-scripts",
                    _ => return Some(truncate(&n.to_string())),
                };
                self.get_with(id, &[("count", (*n).into())])
            }
            // Always with a dot, so they can be pasted into a map.
            Value::Coordinates {
                latitude,
                longitude,
            } => format!("{latitude:.5}, {longitude:.5}"),
            Value::Bytes(len) => self.size(*len),
        };
        Some(truncate(&text))
    }

    fn orientation(&self, value: i64) -> String {
        self.get(match value {
            1 => "orientation-upright",
            3 => "orientation-180",
            6 => "orientation-clockwise",
            8 => "orientation-counterclockwise",
            2 | 4 | 5 | 7 => "orientation-mirrored",
            _ => "orientation-unknown",
        })
    }

    fn size(&self, bytes: u64) -> String {
        const UNITS: [&str; 4] = ["bytes", "KB", "MB", "GB"];
        let mut value = bytes as f64;
        let mut unit = 0;
        while value >= 1000.0 && unit < UNITS.len() - 1 {
            value /= 1000.0;
            unit += 1;
        }
        match (unit, UNITS.get(unit)) {
            (0, _) | (_, None) => self.get_with("size-bytes", &[("count", bytes.into())]),
            (_, Some(name)) => {
                let number = format!("{value:.1}");
                let number = match self.language {
                    Language::English => number,
                    Language::Portuguese => number.replace('.', ","),
                };
                format!("{number} {name}")
            }
        }
    }

    pub fn format(&self, format: FormatId) -> String {
        self.get(format_id(format))
    }

    pub fn skip_reason(&self, reason: SkipReason, format: Option<FormatId>) -> String {
        match (reason, format) {
            (SkipReason::UnsupportedFormat, Some(FormatId::Compound)) => {
                self.get("skip-old-office")
            }
            (SkipReason::UnsupportedFormat, Some(format)) => self.get_with(
                "skip-unsupported",
                &[("format", self.format(format).into())],
            ),
            (SkipReason::UnsupportedFormat, None) => self.get("skip-unknown"),
            (SkipReason::NotRegularFile, _) => self.get("skip-not-regular"),
            (SkipReason::SymbolicLink, _) => self.get("skip-symbolic-link"),
            (SkipReason::AlreadyCleaned, _) => self.get("skip-already-cleaned"),
            (SkipReason::Encrypted, _) => self.get("skip-encrypted"),
        }
    }

    pub fn failure(&self, kind: FailureKind) -> String {
        self.get(match kind {
            FailureKind::Io => "failure-io",
            FailureKind::Malformed => "failure-malformed",
            FailureKind::LimitExceeded => "failure-limit",
            FailureKind::Unsupported => "failure-unsupported",
            FailureKind::UnsafePath => "failure-unsafe-path",
            FailureKind::Cancelled => "failure-cancelled",
            FailureKind::Incomplete => "failure-incomplete",
        })
    }
}

impl Text {
    /// The parts of the summary line, to be joined with ", ".
    pub fn summary(&self, report: &RunReport, command: Command, dry_run: bool) -> Vec<String> {
        let summary = report.summary();
        let mut parts = match command {
            Command::Verify => vec![self.get_with(
                "summary-verified",
                &[
                    ("count", summary.verified.into()),
                    ("remaining", summary.remaining_metadata.into()),
                ],
            )],
            Command::Clean => {
                let (cleaned, copied, removed) = if dry_run {
                    (
                        "summary-would-clean",
                        "summary-would-copy",
                        "summary-junk-would-remove",
                    )
                } else {
                    ("summary-cleaned", "summary-copied", "summary-junk-removed")
                };
                let mut parts = vec![self.count(cleaned, summary.cleaned)];
                if summary.copied > 0 {
                    parts.push(self.count(copied, summary.copied));
                }
                if summary.removed > 0 {
                    parts.push(self.count(removed, summary.removed));
                }
                parts
            }
            _ => {
                let with_metadata = report
                    .files
                    .iter()
                    .filter(|f| {
                        f.outcome == Outcome::Inspected
                            && f.findings
                                .iter()
                                .any(|finding| !finding.disposition.is_acceptable_after_cleaning())
                    })
                    .count();
                vec![self.get_with(
                    "summary-inspected",
                    &[
                        ("count", summary.inspected.into()),
                        ("metadata", with_metadata.into()),
                    ],
                )]
            }
        };
        if summary.skipped > 0 {
            parts.push(self.count("summary-skipped", summary.skipped));
        }
        // Counted as failed in JSON, but nothing went wrong.
        let decisions = report
            .files
            .iter()
            .filter(|f| matches!(f.outcome, Outcome::NeedsDecision(_)))
            .count();
        if decisions > 0 {
            parts.push(self.count("summary-decisions", decisions));
        }
        let failed = summary.failed.saturating_sub(decisions);
        if failed > 0 {
            parts.push(self.count("summary-failed", failed));
        }
        if summary.cancelled > 0 {
            parts.push(self.count("summary-cancelled", summary.cancelled));
        }
        parts
    }

    /// Every message that takes no arguments, for interfaces that show
    /// them as they are (the desktop app's labels and buttons).
    pub fn plain_messages(&self) -> Vec<(String, String)> {
        let source = match self.language {
            Language::English => ENGLISH,
            Language::Portuguese => PORTUGUESE,
        };
        source
            .lines()
            .filter_map(|line| line.split_once(" =").map(|(id, _)| id))
            .filter(|id| {
                id.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            })
            .filter_map(|id| {
                let pattern = self.bundle.get_message(id)?.value()?;
                let mut errors = Vec::new();
                let text = self.bundle.format_pattern(pattern, None, &mut errors);
                errors
                    .is_empty()
                    .then(|| (id.to_owned(), text.into_owned()))
            })
            .collect()
    }
}

fn format_id(format: FormatId) -> &'static str {
    match format {
        FormatId::Jpeg => "format-jpeg",
        FormatId::Png => "format-png",
        FormatId::Webp => "format-webp",
        FormatId::Pdf => "format-pdf",
        FormatId::Docx => "format-docx",
        FormatId::Xlsx => "format-xlsx",
        FormatId::Pptx => "format-pptx",
        FormatId::Zip => "format-zip",
        FormatId::Tar => "format-tar",
        FormatId::Gzip => "format-gzip",
        FormatId::Mp4 => "format-mp4",
        FormatId::Mov => "format-mov",
        FormatId::M4a => "format-m4a",
        FormatId::Mp3 => "format-mp3",
        FormatId::Flac => "format-flac",
        FormatId::Ogg => "format-ogg",
        FormatId::Gif => "format-gif",
        FormatId::Bmp => "format-bmp",
        FormatId::Tiff => "format-tiff",
        FormatId::Dng => "format-dng",
        FormatId::Mkv => "format-mkv",
        FormatId::Webm => "format-webm",
        FormatId::Odt => "format-odt",
        FormatId::Ods => "format-ods",
        FormatId::Odp => "format-odp",
        FormatId::Odg => "format-odg",
        FormatId::Epub => "format-epub",
        FormatId::Wav => "format-wav",
        FormatId::Heic => "format-heic",
        FormatId::Avif => "format-avif",
        FormatId::Compound => "format-compound",
        FormatId::Folder => "format-folder",
        _ => "format-file",
    }
}

/// Text from a file (values, names, paths) can contain control characters or
/// bidirectional overrides that would rewrite the terminal or disguise the
/// report. They are shown as `�` instead.
pub fn sanitize(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_control() || is_bidi_control(c) {
                char::REPLACEMENT_CHARACTER
            } else {
                c
            }
        })
        .collect()
}

fn is_bidi_control(c: char) -> bool {
    matches!(c, '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

pub fn path(path: &Path) -> String {
    sanitize(&path.display().to_string())
}

fn truncate(text: &str) -> String {
    let single_line = sanitize(&text.split_whitespace().collect::<Vec<_>>().join(" "));
    if single_line.chars().count() <= MAX_VALUE_CHARS {
        return single_line;
    }
    let mut short: String = single_line.chars().take(MAX_VALUE_CHARS - 1).collect();
    short.push('…');
    short
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use fluent_syntax::ast::Entry;

    use super::*;

    fn message_ids(source: &str) -> BTreeSet<String> {
        let resource = match FluentResource::try_new(source.to_owned()) {
            Ok(resource) => resource,
            Err((_, errors)) => panic!("catalog doesn't parse: {errors:?}"),
        };
        resource
            .entries()
            .filter_map(|entry| match entry {
                Entry::Message(message) => Some(message.id.name.to_owned()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn both_languages_have_the_same_messages() {
        let english = message_ids(ENGLISH);
        let portuguese = message_ids(PORTUGUESE);
        assert!(!english.is_empty());
        assert_eq!(
            english.difference(&portuguese).collect::<Vec<_>>(),
            Vec::<&String>::new(),
            "missing in pt-BR.ftl"
        );
        assert_eq!(
            portuguese.difference(&english).collect::<Vec<_>>(),
            Vec::<&String>::new(),
            "missing in en.ftl"
        );
    }

    #[test]
    fn plain_messages_leave_out_those_with_arguments() {
        let messages = Text::new(Language::Portuguese).plain_messages();
        assert!(messages.contains(&("risk-high".to_owned(), "Risco alto".to_owned())));
        assert!(!messages.iter().any(|(id, _)| id == "summary-cleaned"));
        assert!(!messages.iter().any(|(id, _)| id == "disposition-remove"));
    }

    #[test]
    fn plurals_follow_each_language() {
        let en = Text::new(Language::English);
        let pt = Text::new(Language::Portuguese);
        assert_eq!(en.count("summary-cleaned", 1), "1 file cleaned");
        assert_eq!(en.count("summary-cleaned", 0), "0 files cleaned");
        assert_eq!(pt.count("summary-cleaned", 1), "1 arquivo limpo");
        // In Portuguese 0 takes the singular form unless the catalog says otherwise.
        assert_eq!(pt.count("summary-cleaned", 0), "0 arquivos limpos");
        assert_eq!(pt.count("summary-cleaned", 2), "2 arquivos limpos");
    }

    #[test]
    fn values_are_not_wrapped_in_invisible_marks() {
        let text = Text::new(Language::English);
        let message = text.get_with("error-folder", &[("path", "photos".into())]);
        assert_eq!(
            message,
            "'photos' is a folder. Use -r to process folders and everything inside them."
        );
    }

    #[test]
    fn formats_sizes_for_people() {
        let en = Text::new(Language::English);
        let pt = Text::new(Language::Portuguese);
        assert_eq!(en.size(512), "512 bytes");
        assert_eq!(en.size(12_345), "12.3 KB");
        assert_eq!(en.size(3_400_000), "3.4 MB");
        assert_eq!(pt.size(12_345), "12,3 KB");
    }

    #[test]
    fn control_characters_cannot_reach_the_terminal() {
        assert_eq!(
            sanitize("\u{1b}]0;title\u{7}\u{1b}[2Jtext"),
            "\u{FFFD}]0;title\u{FFFD}\u{FFFD}[2Jtext"
        );
        assert_eq!(sanitize("photo\u{202E}gpj.exe"), "photo\u{FFFD}gpj.exe");
        assert_eq!(sanitize("café ✓"), "café ✓");
    }

    #[test]
    fn long_values_are_shortened_to_one_line() {
        assert_eq!(truncate("two\nlines"), "two lines");
        let long = "x".repeat(200);
        assert_eq!(truncate(&long).chars().count(), MAX_VALUE_CHARS);
        assert!(truncate(&long).ends_with('…'));
    }
}
