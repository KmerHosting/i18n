//! The `serde` feature: the same JSON shapes as the TypeScript objects.
#![cfg(feature = "serde")]

use kmerhosting_i18n::{KmerLocale, LOCALES};

#[test]
fn serializes_with_the_typescript_field_names() {
    assert_eq!(serde_json::to_string(&KmerLocale::ZhHans).unwrap(), "\"zh-Hans\"");
    assert_eq!(serde_json::from_str::<KmerLocale>("\"pa\"").unwrap(), KmerLocale::Pa);
    assert!(serde_json::from_str::<KmerLocale>("\"zh-CN\"").is_err());
    assert_eq!(
        serde_json::to_string(&LOCALES[1]).unwrap(),
        r#"{"code":"fr","flag":"🇫🇷","label":"French","nativeLabel":"Français"}"#
    );
    let fixture: serde_json::Value = serde_json::from_str(include_str!("fixtures/typescript-parity.json")).unwrap();
    assert_eq!(serde_json::to_value(LOCALES).unwrap(), fixture["LOCALES"]);
    for locale in kmerhosting_i18n::SUPPORTED_LOCALES {
        assert_eq!(
            serde_json::to_value(locale.messages()).unwrap(),
            fixture["COMMON_MESSAGES"][locale.as_str()]
        );
    }
}
