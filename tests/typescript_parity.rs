//! Compares the crate with `tests/fixtures/typescript-parity.json`, which was produced by running the
//! TypeScript package (KmerHosting/i18n `e90afb4`, `src/index.ts`) with Bun: constants, picker entries,
//! every message, and the outputs of `normalizeLocale`, `isRtl`, `resolveLocale` and `localeCookie` for
//! a list of tricky inputs.

use kmerhosting_i18n::*;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("fixtures/typescript-parity.json")).unwrap()
}

fn locale(value: &Value) -> Option<KmerLocale> {
    value
        .as_str()
        .map(|code| KmerLocale::from_code(code).unwrap_or_else(|| panic!("unknown code {code}")))
}

#[test]
fn constants_match() {
    let f = fixture();
    let codes: Vec<&str> = SUPPORTED_LOCALES.iter().map(|l| l.as_str()).collect();
    let expected: Vec<&str> = f["SUPPORTED_LOCALES"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(codes, expected);
    assert_eq!(DEFAULT_LOCALE.as_str(), f["DEFAULT_LOCALE"]);
    assert_eq!(LOCALE_COOKIE, f["LOCALE_COOKIE"]);
    let rtl: Vec<&str> = RTL_LOCALES.iter().map(|l| l.as_str()).collect();
    assert_eq!(
        rtl,
        f["RTL_LOCALES"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect::<Vec<_>>()
    );
}

#[test]
fn language_picker_entries_match() {
    let f = fixture();
    let entries = f["LOCALES"].as_array().unwrap();
    assert_eq!(entries.len(), LOCALES.len());
    for (info, entry) in LOCALES.iter().zip(entries) {
        assert_eq!(info.code.as_str(), entry["code"]);
        assert_eq!(info.flag, entry["flag"]);
        assert_eq!(info.label, entry["label"]);
        assert_eq!(info.native_label, entry["nativeLabel"]);
    }
}

#[test]
fn every_message_matches() {
    let f = fixture();
    let catalogue = f["COMMON_MESSAGES"].as_object().unwrap();
    assert_eq!(catalogue.len(), SUPPORTED_LOCALES.len());
    for locale in SUPPORTED_LOCALES {
        let m = locale.messages();
        let e = &catalogue[locale.as_str()];
        let pairs = [
            (m.language, "language"),
            (m.open, "open"),
            (m.close, "close"),
            (m.save, "save"),
            (m.cancel, "cancel"),
            (m.loading, "loading"),
            (m.sign_in, "signIn"),
            (m.create_account, "createAccount"),
            (m.support, "support"),
            (m.help, "help"),
            (m.live_chat, "liveChat"),
            (m.home, "home"),
            (m.services, "services"),
            (m.products, "products"),
            (m.contact, "contact"),
        ];
        assert_eq!(e.as_object().unwrap().len(), pairs.len(), "{locale}");
        for (actual, key) in pairs {
            assert_eq!(actual, e[key], "{locale}.{key}");
        }
    }
}

#[test]
fn normalization_and_rtl_match() {
    let f = fixture();
    for case in f["normalize"].as_array().unwrap() {
        let input = case[0].as_str().unwrap();
        assert_eq!(normalize_locale(input), locale(&case[1]), "normalizeLocale({input:?})");
    }
    for case in f["rtl"].as_array().unwrap() {
        let input = case[0].as_str().unwrap();
        assert_eq!(is_rtl(input), case[1].as_bool().unwrap(), "isRtl({input:?})");
    }
}

fn candidate(value: &Value) -> Candidate<'_> {
    match value {
        Value::Null => Candidate::Missing,
        Value::String(s) => Candidate::Value(s),
        Value::Array(items) => Candidate::List(items.iter().map(candidate).collect()),
        other => panic!("unexpected candidate {other}"),
    }
}

#[test]
fn resolution_matches() {
    let f = fixture();
    for case in f["resolve"].as_array().unwrap() {
        // JSON.stringify turned `undefined` inside an array into null, which is also a missing value.
        let candidates: Vec<Candidate> = case[0].as_array().unwrap().iter().map(candidate).collect();
        assert_eq!(Some(resolve_locale(candidates)), locale(&case[1]), "resolveLocale({})", case[0]);
    }
}

#[test]
fn cookies_match() {
    let f = fixture();
    for case in f["cookies"].as_array().unwrap() {
        let l = locale(&case[0]).unwrap();
        assert_eq!(
            locale_cookie(l, case[1].as_str()),
            case[2].as_str().unwrap(),
            "localeCookie({}, {})",
            case[0],
            case[1]
        );
    }
}
