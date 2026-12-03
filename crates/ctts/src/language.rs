// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

use std::fmt;
use std::str::FromStr;

/// The languages the library normalises and speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Language {
    #[default]
    En,
    De,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::En, Language::De];

    /// The two-letter code (`"en"`, `"de"`).
    pub fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::De => "de",
        }
    }
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// A tag that names no supported language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownLanguage(pub String);

impl fmt::Display for UnknownLanguage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown language {:?}; expected en or de", self.0)
    }
}

impl std::error::Error for UnknownLanguage {}

impl FromStr for Language {
    type Err = UnknownLanguage;

    /// `en`, `en-US`, `en_GB`, `de`, `de-CH`, ...: the part before the first
    /// `-` or `_` decides; case does not matter.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let t = s.trim().to_ascii_lowercase();
        match t.split(['-', '_']).next().unwrap_or("") {
            "en" | "eng" | "english" => Ok(Language::En),
            "de" | "deu" | "ger" | "german" | "deutsch" => Ok(Language::De),
            _ => Err(UnknownLanguage(s.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_parse() {
        for (s, l) in [
            ("en", Language::En),
            ("EN-us", Language::En),
            ("en_GB", Language::En),
            ("de", Language::De),
            ("de-CH", Language::De),
            (" Deutsch ", Language::De),
        ] {
            assert_eq!(s.parse::<Language>().unwrap(), l, "{s:?}");
        }
        assert!("fr".parse::<Language>().is_err());
        assert!("".parse::<Language>().is_err());
        assert_eq!(Language::De.to_string(), "de");
    }
}
