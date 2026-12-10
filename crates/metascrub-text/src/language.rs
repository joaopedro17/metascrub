//! Which language to speak: `METASCRUB_LANG`, else the system's, else English.

const ENV: &str = "METASCRUB_LANG";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    #[default]
    English,
    /// Brazilian Portuguese, also used for any other Portuguese.
    Portuguese,
}

impl Language {
    pub fn tag(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Portuguese => "pt-BR",
        }
    }

    /// Reads a language tag (`pt-BR`) or a POSIX locale (`pt_BR.UTF-8`).
    pub fn from_tag(tag: &str) -> Option<Self> {
        let primary = tag
            .split(['_', '-', '.', '@'])
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        match primary.as_str() {
            "en" => Some(Self::English),
            "pt" => Some(Self::Portuguese),
            _ => None,
        }
    }

    pub fn detect() -> Self {
        Self::detect_from(|name| std::env::var(name).ok(), system)
    }

    fn detect_from(env: impl Fn(&str) -> Option<String>, system: fn() -> Option<Self>) -> Self {
        // An unknown METASCRUB_LANG still beats the system language: it was
        // asked for explicitly, and English is the fallback.
        if let Some(tag) = env(ENV).filter(|t| !t.trim().is_empty()) {
            return Self::from_tag(tag.trim()).unwrap_or_default();
        }
        if cfg!(windows) {
            return system().unwrap_or_default();
        }
        // POSIX order: the first one set decides, even if it's "C".
        ["LC_ALL", "LC_MESSAGES", "LANG"]
            .into_iter()
            .find_map(|name| env(name).filter(|v| !v.is_empty()))
            .and_then(|locale| Self::from_tag(&locale))
            .unwrap_or_default()
    }
}

/// The Windows display language, not the regional format: someone with
/// English Windows and Brazilian dates reads English.
#[cfg(windows)]
#[allow(unsafe_code)]
fn system() -> Option<Language> {
    use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
    const LANG_ENGLISH: u16 = 0x09;
    const LANG_PORTUGUESE: u16 = 0x16;
    // SAFETY: takes no arguments and only returns a language ID.
    let id = unsafe { GetUserDefaultUILanguage() };
    match id & 0x3ff {
        LANG_ENGLISH => Some(Language::English),
        LANG_PORTUGUESE => Some(Language::Portuguese),
        _ => None,
    }
}

#[cfg(not(windows))]
fn system() -> Option<Language> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detect(vars: &[(&str, &str)]) -> Language {
        let vars: Vec<(String, String)> = vars
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        Language::detect_from(
            |name| vars.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone()),
            || None,
        )
    }

    #[test]
    fn reads_tags_and_locales() {
        assert_eq!(Language::from_tag("pt-BR"), Some(Language::Portuguese));
        assert_eq!(
            Language::from_tag("pt_BR.UTF-8"),
            Some(Language::Portuguese)
        );
        assert_eq!(Language::from_tag("pt_PT@euro"), Some(Language::Portuguese));
        assert_eq!(Language::from_tag("EN_us"), Some(Language::English));
        assert_eq!(Language::from_tag("C"), None);
        assert_eq!(Language::from_tag("de_DE.UTF-8"), None);
    }

    #[test]
    fn the_variable_overrides_the_system() {
        assert_eq!(
            detect(&[("METASCRUB_LANG", "en"), ("LANG", "pt_BR.UTF-8")]),
            Language::English
        );
        assert_eq!(
            detect(&[("METASCRUB_LANG", "pt-BR"), ("LANG", "C.UTF-8")]),
            Language::Portuguese
        );
        assert_eq!(
            detect(&[("METASCRUB_LANG", "klingon"), ("LANG", "pt_BR.UTF-8")]),
            Language::English
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn follows_posix_order() {
        assert_eq!(detect(&[("LANG", "pt_BR.UTF-8")]), Language::Portuguese);
        assert_eq!(
            detect(&[("LC_MESSAGES", "pt_BR.UTF-8"), ("LANG", "en_US.UTF-8")]),
            Language::Portuguese
        );
        assert_eq!(
            detect(&[("LC_ALL", "C"), ("LANG", "pt_BR.UTF-8")]),
            Language::English
        );
        assert_eq!(detect(&[("LANG", "fr_FR.UTF-8")]), Language::English);
        assert_eq!(detect(&[]), Language::English);
    }
}
