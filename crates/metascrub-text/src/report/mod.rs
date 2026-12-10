//! Whole reports: the text the command line prints and its `--json`.

pub mod human;
pub mod json;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verbosity {
    Quiet,
    Normal,
    Verbose,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Inspect,
    Clean { dry_run: bool },
    Verify,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Inspect => "inspect",
            Self::Clean { .. } => "clean",
            Self::Verify => "verify",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Settings<'a> {
    pub text: &'a crate::Text,
    pub mode: Mode,
    pub show_values: bool,
    pub verbosity: Verbosity,
}
