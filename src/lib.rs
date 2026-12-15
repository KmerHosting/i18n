//! The shared KmerHosting locale contract, in Rust.
//!
//! The port of `@kmerhosting/i18n` (KmerHosting/i18n): the same 25 locales in the same order, the same
//! default (`en`), cookie name (`kh_locale`), right-to-left set, language-picker entries and common
//! interface messages, and the same normalisation rules as the TypeScript functions
//! `normalizeLocale`, `resolveLocale`, `isRtl` and `localeCookie`.
//!
//! ```
//! use kmerhosting_i18n::{Candidate, KmerLocale, locale_cookie, normalize_locale, resolve_locale};
//!
//! assert_eq!(normalize_locale("fr-CM"), Some(KmerLocale::Fr));
//! assert_eq!(normalize_locale("zh-CN"), Some(KmerLocale::ZhHans));
//! assert_eq!(normalize_locale("cs"), None);
//! // A cookie value first, then the browser language, then the default.
//! let cookie: Option<&str> = None;
//! assert_eq!(resolve_locale([Candidate::from(cookie), Candidate::from("ta-IN")]), KmerLocale::Ta);
//! assert_eq!(KmerLocale::Fr.messages().sign_in, "Se connecter");
//! assert_eq!(
//!     locale_cookie(KmerLocale::Fr, Some(".kmerhosting.com")),
//!     "kh_locale=fr; Path=/; Max-Age=31536000; SameSite=Lax; Secure; Domain=.kmerhosting.com"
//! );
//! ```
//!
//! With the `serde` feature, [`KmerLocale`] serialises as its code (`"zh-Hans"`), and [`LocaleInfo`]
//! and [`CommonMessages`] use the TypeScript field names (`nativeLabel`, `signIn`, ...).

#![forbid(unsafe_code)]

mod messages;

use std::fmt;
use std::str::FromStr;

pub use messages::{COMMON_MESSAGES, CommonMessages, common_messages};

/// A locale KmerHosting supports (TypeScript `KmerLocale`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum KmerLocale {
    /// `en`
    En,
    /// `fr`
    Fr,
    /// `es`
    Es,
    /// `pt`
    Pt,
    /// `de`
    De,
    /// `zh-Hans`
    ZhHans,
    /// `ar`
    Ar,
    /// `hi`
    Hi,
    /// `bn`
    Bn,
    /// `id`
    Id,
    /// `ja`
    Ja,
    /// `ru`
    Ru,
    /// `it`
    It,
    /// `ko`
    Ko,
    /// `tr`
    Tr,
    /// `vi`
    Vi,
    /// `ur`
    Ur,
    /// `nl`
    Nl,
    /// `pl`
    Pl,
    /// `fa`
    Fa,
    /// `ta`
    Ta,
    /// `te`
    Te,
    /// `mr`
    Mr,
    /// `gu`
    Gu,
    /// `pa`
    Pa,
}

/// Every supported locale, in the order of the TypeScript `SUPPORTED_LOCALES`.
pub const SUPPORTED_LOCALES: [KmerLocale; 25] = [
    KmerLocale::En,
    KmerLocale::Fr,
    KmerLocale::Es,
    KmerLocale::Pt,
    KmerLocale::De,
    KmerLocale::ZhHans,
    KmerLocale::Ar,
    KmerLocale::Hi,
    KmerLocale::Bn,
    KmerLocale::Id,
    KmerLocale::Ja,
    KmerLocale::Ru,
    KmerLocale::It,
    KmerLocale::Ko,
    KmerLocale::Tr,
    KmerLocale::Vi,
    KmerLocale::Ur,
    KmerLocale::Nl,
    KmerLocale::Pl,
    KmerLocale::Fa,
    KmerLocale::Ta,
    KmerLocale::Te,
    KmerLocale::Mr,
    KmerLocale::Gu,
    KmerLocale::Pa,
];

/// The locale used when nothing else matches.
pub const DEFAULT_LOCALE: KmerLocale = KmerLocale::En;

/// The name of the cookie that remembers a visitor's locale across KmerHosting sites.
pub const LOCALE_COOKIE: &str = "kh_locale";

/// The right-to-left locales: Arabic, Persian and Urdu.
pub const RTL_LOCALES: [KmerLocale; 3] = [KmerLocale::Ar, KmerLocale::Fa, KmerLocale::Ur];

/// One entry of the language picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct LocaleInfo {
    pub code: KmerLocale,
    pub flag: &'static str,
    /// The language's English name.
    pub label: &'static str,
    /// The language's name in that language.
    pub native_label: &'static str,
}

/// The language picker entries, in the order of [`SUPPORTED_LOCALES`].
pub const LOCALES: [LocaleInfo; 25] = [
    LocaleInfo {
        code: KmerLocale::En,
        flag: "🇬🇧",
        label: "English",
        native_label: "English",
    },
    LocaleInfo {
        code: KmerLocale::Fr,
        flag: "🇫🇷",
        label: "French",
        native_label: "Français",
    },
    LocaleInfo {
        code: KmerLocale::Es,
        flag: "🇪🇸",
        label: "Spanish",
        native_label: "Español",
    },
    LocaleInfo {
        code: KmerLocale::Pt,
        flag: "🇵🇹",
        label: "Portuguese",
        native_label: "Português",
    },
    LocaleInfo {
        code: KmerLocale::De,
        flag: "🇩🇪",
        label: "German",
        native_label: "Deutsch",
    },
    LocaleInfo {
        code: KmerLocale::ZhHans,
        flag: "🇨🇳",
        label: "Chinese Simplified",
        native_label: "简体中文",
    },
    LocaleInfo {
        code: KmerLocale::Ar,
        flag: "🇸🇦",
        label: "Arabic",
        native_label: "العربية",
    },
    LocaleInfo {
        code: KmerLocale::Hi,
        flag: "🇮🇳",
        label: "Hindi",
        native_label: "हिन्दी",
    },
    LocaleInfo {
        code: KmerLocale::Bn,
        flag: "🇧🇩",
        label: "Bengali",
        native_label: "বাংলা",
    },
    LocaleInfo {
        code: KmerLocale::Id,
        flag: "🇮🇩",
        label: "Indonesian",
        native_label: "Bahasa Indonesia",
    },
    LocaleInfo {
        code: KmerLocale::Ja,
        flag: "🇯🇵",
        label: "Japanese",
        native_label: "日本語",
    },
    LocaleInfo {
        code: KmerLocale::Ru,
        flag: "🇷🇺",
        label: "Russian",
        native_label: "Русский",
    },
    LocaleInfo {
        code: KmerLocale::It,
        flag: "🇮🇹",
        label: "Italian",
        native_label: "Italiano",
    },
    LocaleInfo {
        code: KmerLocale::Ko,
        flag: "🇰🇷",
        label: "Korean",
        native_label: "한국어",
    },
    LocaleInfo {
        code: KmerLocale::Tr,
        flag: "🇹🇷",
        label: "Turkish",
        native_label: "Türkçe",
    },
    LocaleInfo {
        code: KmerLocale::Vi,
        flag: "🇻🇳",
        label: "Vietnamese",
        native_label: "Tiếng Việt",
    },
    LocaleInfo {
        code: KmerLocale::Ur,
        flag: "🇵🇰",
        label: "Urdu",
        native_label: "اردو",
    },
    LocaleInfo {
        code: KmerLocale::Nl,
        flag: "🇳🇱",
        label: "Dutch",
        native_label: "Nederlands",
    },
    LocaleInfo {
        code: KmerLocale::Pl,
        flag: "🇵🇱",
        label: "Polish",
        native_label: "Polski",
    },
    LocaleInfo {
        code: KmerLocale::Fa,
        flag: "🇮🇷",
        label: "Persian / Farsi",
        native_label: "فارسی",
    },
    LocaleInfo {
        code: KmerLocale::Ta,
        flag: "🇮🇳",
        label: "Tamil",
        native_label: "தமிழ்",
    },
    LocaleInfo {
        code: KmerLocale::Te,
        flag: "🇮🇳",
        label: "Telugu",
        native_label: "తెలుగు",
    },
    LocaleInfo {
        code: KmerLocale::Mr,
        flag: "🇮🇳",
        label: "Marathi",
        native_label: "मराठी",
    },
    LocaleInfo {
        code: KmerLocale::Gu,
        flag: "🇮🇳",
        label: "Gujarati",
        native_label: "ગુજરાતી",
    },
    LocaleInfo {
        code: KmerLocale::Pa,
        flag: "🇮🇳",
        label: "Punjabi",
        native_label: "ਪੰਜਾਬੀ",
    },
];

impl KmerLocale {
    /// The locale code (`"en"`, `"zh-Hans"`, ...).
    pub const fn as_str(self) -> &'static str {
        match self {
            KmerLocale::En => "en",
            KmerLocale::Fr => "fr",
            KmerLocale::Es => "es",
            KmerLocale::Pt => "pt",
            KmerLocale::De => "de",
            KmerLocale::ZhHans => "zh-Hans",
            KmerLocale::Ar => "ar",
            KmerLocale::Hi => "hi",
            KmerLocale::Bn => "bn",
            KmerLocale::Id => "id",
            KmerLocale::Ja => "ja",
            KmerLocale::Ru => "ru",
            KmerLocale::It => "it",
            KmerLocale::Ko => "ko",
            KmerLocale::Tr => "tr",
            KmerLocale::Vi => "vi",
            KmerLocale::Ur => "ur",
            KmerLocale::Nl => "nl",
            KmerLocale::Pl => "pl",
            KmerLocale::Fa => "fa",
            KmerLocale::Ta => "ta",
            KmerLocale::Te => "te",
            KmerLocale::Mr => "mr",
            KmerLocale::Gu => "gu",
            KmerLocale::Pa => "pa",
        }
    }

    /// The locale whose code is exactly `code` (case-sensitive, no normalisation).
    pub fn from_code(code: &str) -> Option<Self> {
        SUPPORTED_LOCALES.into_iter().find(|l| l.as_str() == code)
    }

    /// Whether the locale is written right to left.
    pub fn is_rtl(self) -> bool {
        RTL_LOCALES.contains(&self)
    }

    /// The language picker entry of the locale.
    pub fn info(self) -> &'static LocaleInfo {
        &LOCALES[self.index()]
    }

    /// The common interface messages of the locale.
    pub fn messages(self) -> &'static CommonMessages {
        &COMMON_MESSAGES[self.index()]
    }

    /// The position of the locale in [`SUPPORTED_LOCALES`].
    pub fn index(self) -> usize {
        SUPPORTED_LOCALES
            .iter()
            .position(|l| *l == self)
            .expect("every locale is supported")
    }
}

impl fmt::Display for KmerLocale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The error of parsing an unsupported locale code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsupportedLocale(pub String);

impl fmt::Display for UnsupportedLocale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unsupported locale: {}", self.0)
    }
}

impl std::error::Error for UnsupportedLocale {}

/// Parses a value with [`normalize_locale`] (so `"fr-CM"` gives `fr`).
impl FromStr for KmerLocale {
    type Err = UnsupportedLocale;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        normalize_locale(s).ok_or_else(|| UnsupportedLocale(s.to_string()))
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for KmerLocale {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for KmerLocale {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let code = <std::borrow::Cow<'de, str>>::deserialize(deserializer)?;
        KmerLocale::from_code(&code).ok_or_else(|| serde::de::Error::custom(UnsupportedLocale(code.into_owned())))
    }
}

/// JavaScript's `String.prototype.trim`: removes ECMAScript white space and line terminators
/// (including U+FEFF, excluding U+0085, which Rust's `str::trim` would remove).
fn js_trim(value: &str) -> &str {
    let js_space = |c: char| c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}');
    value.trim_matches(js_space)
}

/// The supported locale a raw value names, or `None` (TypeScript `normalizeLocale`).
///
/// In order: an exact supported code (`"zh-Hans"`), a legacy Chinese alias (`zh`, `zh-CN`, `zh-SG`, any
/// case), then the language part before the first `-` or `_`, lower-cased (`"fr-CM"` and `"FR_ca"` give
/// `fr`). Surrounding white space is ignored. Anything else, including other Chinese variants such as
/// `zh-TW` or a lower-case `zh-hans`, is unsupported.
pub fn normalize_locale(value: &str) -> Option<KmerLocale> {
    let raw = js_trim(value);
    if let Some(locale) = KmerLocale::from_code(raw) {
        return Some(locale);
    }
    let lower = raw.to_lowercase();
    if matches!(lower.as_str(), "zh" | "zh-cn" | "zh-sg") {
        return Some(KmerLocale::ZhHans);
    }
    let language = lower.split(['-', '_']).next().unwrap_or("");
    KmerLocale::from_code(language)
}

/// A value given to [`resolve_locale`]: a value that may be missing, or a list of values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Candidate<'a> {
    /// A missing value (`undefined`, `null` or an empty string in TypeScript).
    Missing,
    /// One raw value, normalised with [`normalize_locale`].
    Value(&'a str),
    /// A list, such as the languages of an `Accept-Language` header in order of preference.
    List(Vec<Candidate<'a>>),
}

impl<'a> From<&'a str> for Candidate<'a> {
    fn from(value: &'a str) -> Self {
        Candidate::Value(value)
    }
}

impl<'a> From<&'a String> for Candidate<'a> {
    fn from(value: &'a String) -> Self {
        Candidate::Value(value)
    }
}

impl<'a, T: Into<Candidate<'a>>> From<Option<T>> for Candidate<'a> {
    fn from(value: Option<T>) -> Self {
        value.map(Into::into).unwrap_or(Candidate::Missing)
    }
}

impl<'a> From<&'a [&'a str]> for Candidate<'a> {
    fn from(values: &'a [&'a str]) -> Self {
        Candidate::List(values.iter().map(|v| Candidate::Value(v)).collect())
    }
}

impl<'a> From<Vec<&'a str>> for Candidate<'a> {
    fn from(values: Vec<&'a str>) -> Self {
        Candidate::List(values.into_iter().map(Candidate::Value).collect())
    }
}

/// The first candidate that names a supported locale, else [`DEFAULT_LOCALE`] (TypeScript
/// `resolveLocale`).
///
/// A list is resolved recursively; as in TypeScript, a list counts only when it resolves to something
/// other than the default locale, so `[["en"], "fr"]` gives `fr`.
pub fn resolve_locale<'a, I>(candidates: I) -> KmerLocale
where
    I: IntoIterator,
    I::Item: Into<Candidate<'a>>,
{
    for candidate in candidates {
        match candidate.into() {
            Candidate::Missing => {}
            Candidate::Value(value) => {
                if let Some(locale) = normalize_locale(value) {
                    return locale;
                }
            }
            Candidate::List(list) => {
                let resolved = resolve_locale(list);
                if resolved != DEFAULT_LOCALE {
                    return resolved;
                }
            }
        }
    }
    DEFAULT_LOCALE
}

/// Whether a raw value names a right-to-left locale (TypeScript `isRtl`).
pub fn is_rtl(locale: &str) -> bool {
    normalize_locale(locale).is_some_and(KmerLocale::is_rtl)
}

/// The `Set-Cookie` value that remembers `locale` for a year (TypeScript `localeCookie`). With a
/// non-empty `domain`, the cookie is shared with that domain's sites.
pub fn locale_cookie(locale: KmerLocale, domain: Option<&str>) -> String {
    let scope = match domain {
        Some(domain) if !domain.is_empty() => format!("; Domain={domain}"),
        _ => String::new(),
    };
    // Every locale code is made of characters encodeURIComponent leaves unchanged.
    format!(
        "{LOCALE_COOKIE}={}; Path=/; Max-Age=31536000; SameSite=Lax; Secure{scope}",
        locale.as_str()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_exactly_the_kmerhosting_locales() {
        assert_eq!(SUPPORTED_LOCALES.len(), 25);
        for indian in ["hi", "bn", "ta", "te", "mr", "gu", "pa"] {
            assert!(SUPPORTED_LOCALES.iter().any(|l| l.as_str() == indian));
        }
        assert!(SUPPORTED_LOCALES.contains(&KmerLocale::ZhHans));
        for (i, locale) in SUPPORTED_LOCALES.iter().enumerate() {
            assert_eq!(locale.index(), i);
            assert_eq!(locale.info().code, *locale);
            assert_eq!(KmerLocale::from_code(locale.as_str()), Some(*locale));
        }
    }

    #[test]
    fn normalizes_browser_and_legacy_chinese_values_without_accepting_unsupported_locales() {
        assert_eq!(normalize_locale("fr-CM"), Some(KmerLocale::Fr));
        assert_eq!(normalize_locale("zh-CN"), Some(KmerLocale::ZhHans));
        assert_eq!(normalize_locale("cs"), None);
        assert_eq!(normalize_locale("ta-IN"), Some(KmerLocale::Ta));
        assert_eq!(normalize_locale("pa-Guru-IN"), Some(KmerLocale::Pa));
        assert_eq!(resolve_locale(["cs", "xx"]), DEFAULT_LOCALE);
        assert_eq!("fr-CM".parse::<KmerLocale>(), Ok(KmerLocale::Fr));
        assert!("cs".parse::<KmerLocale>().is_err());
    }

    #[test]
    fn marks_the_three_rtl_locales() {
        assert!(is_rtl("ar"));
        assert!(is_rtl("fa"));
        assert!(is_rtl("ur"));
        assert!(!is_rtl("fr"));
        assert!(!is_rtl("he"));
    }

    #[test]
    fn keeps_cookie_and_shared_catalogue_contracts_stable() {
        assert!(locale_cookie(KmerLocale::Fr, Some(".kmerhosting.com")).contains("kh_locale=fr"));
        assert!(locale_cookie(KmerLocale::Fr, Some(".kmerhosting.com")).contains("Domain=.kmerhosting.com"));
        assert!(!locale_cookie(KmerLocale::Fr, Some("")).contains("Domain"));
        for locale in SUPPORTED_LOCALES {
            let m = locale.messages();
            assert!(!m.sign_in.is_empty() && !m.language.is_empty() && !m.help.is_empty() && !m.live_chat.is_empty());
            assert_eq!(common_messages(locale), m);
        }
    }

    #[test]
    fn resolves_lists_like_the_typescript_function() {
        assert_eq!(
            resolve_locale([Candidate::from(vec!["xx", "de"]), Candidate::from("fr")]),
            KmerLocale::De
        );
        assert_eq!(resolve_locale([Candidate::from(vec!["en"]), Candidate::from("fr")]), KmerLocale::Fr);
        assert_eq!(resolve_locale([Candidate::Missing, Candidate::from(Some("ja-JP"))]), KmerLocale::Ja);
        assert_eq!(resolve_locale(Vec::<Candidate>::new()), DEFAULT_LOCALE);
    }
}
