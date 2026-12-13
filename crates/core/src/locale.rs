//! Author diagnostics are independent of the document language.

use std::sync::OnceLock;

/// Language used for human-readable diagnostics throughout one process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiagnosticLanguage {
    /// Chinese (all regional variants).
    Chinese,
    /// English, also used for unsupported or missing locales.
    English,
    /// Japanese.
    Japanese,
}

impl DiagnosticLanguage {
    /// Resolve once so all compiler stages and watch cycles agree.
    pub fn current() -> Self {
        static LANGUAGE: OnceLock<DiagnosticLanguage> = OnceLock::new();
        *LANGUAGE.get_or_init(|| {
            ["LC_ALL", "LC_MESSAGES", "LANG"]
                .into_iter()
                .filter_map(|key| std::env::var(key).ok())
                .find(|value| !value.trim().is_empty())
                .map(|value| Self::from_locale(&value))
                .unwrap_or_else(system_default)
        })
    }

    fn from_locale(value: &str) -> Self {
        let primary = value
            .trim()
            .split(['-', '_', '.', '@'])
            .next()
            .unwrap_or_default();
        if primary.eq_ignore_ascii_case("zh") {
            Self::Chinese
        } else if primary.eq_ignore_ascii_case("ja") {
            Self::Japanese
        } else {
            Self::English
        }
    }
}

#[cfg(windows)]
fn system_default() -> DiagnosticLanguage {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    // SAFETY: This parameterless Win32 function returns a LANGID by value.
    // Its low ten bits hold the primary language, independent of region.
    match unsafe { GetUserDefaultUILanguage() } & 0x03ff {
        0x04 => DiagnosticLanguage::Chinese,
        0x11 => DiagnosticLanguage::Japanese,
        _ => DiagnosticLanguage::English,
    }
}

#[cfg(not(windows))]
fn system_default() -> DiagnosticLanguage {
    DiagnosticLanguage::English
}

/// Select a Chinese, English or Japanese diagnostic template. Prefix the
/// literals with `format` to check all three formats and interpolate only the
/// selected one. Keep user data outside the translated templates.
#[macro_export]
macro_rules! tr {
    ($zh:literal, $en:literal, $ja:literal $(,)?) => {
        match $crate::DiagnosticLanguage::current() {
            $crate::DiagnosticLanguage::Chinese => $zh,
            $crate::DiagnosticLanguage::English => $en,
            $crate::DiagnosticLanguage::Japanese => $ja,
        }
    };
    (format, $zh:literal, $en:literal, $ja:literal $(, $arg:expr)* $(,)?) => {
        match $crate::DiagnosticLanguage::current() {
            $crate::DiagnosticLanguage::Chinese => format!($zh $(, $arg)*),
            $crate::DiagnosticLanguage::English => format!($en $(, $arg)*),
            $crate::DiagnosticLanguage::Japanese => format!($ja $(, $arg)*),
        }
    };
}
