# kmerhosting-i18n

The shared KmerHosting locale contract, in Rust: the supported locales, how a raw value (a cookie, a browser language, a query parameter) becomes one of them, the locale cookie, the right-to-left locales, the language-picker entries and the interface words every KmerHosting site shares.

This is the Rust port of [`@kmerhosting/i18n`](https://github.com/KmerHosting/i18n) 0.4.0, for the Rust services of KmerHosting. The TypeScript package stays the reference for the web fronts; both give the same answers, and CI checks it against a fixture produced by the TypeScript code.

## Use it

```toml
[dependencies]
kmerhosting-i18n = { git = "https://github.com/KmerHosting/i18n-rust", branch = "main" }
# with serde support:
# kmerhosting-i18n = { git = "https://github.com/KmerHosting/i18n-rust", branch = "main", features = ["serde"] }
```

```rust
use kmerhosting_i18n::{Candidate, KmerLocale, LOCALE_COOKIE, locale_cookie, normalize_locale, resolve_locale};

// A cookie value first, then the browser language, then the default (en).
let cookie: Option<&str> = None;
let locale = resolve_locale([Candidate::from(cookie), Candidate::from("fr-CM")]);
assert_eq!(locale, KmerLocale::Fr);

assert_eq!(normalize_locale("zh-CN"), Some(KmerLocale::ZhHans));
assert!(KmerLocale::Ar.is_rtl());
assert_eq!(locale.messages().sign_in, "Se connecter");
assert_eq!(locale.info().native_label, "Français");

// Set-Cookie value shared by every *.kmerhosting.com site.
let header = locale_cookie(locale, Some(".kmerhosting.com"));
assert!(header.starts_with(LOCALE_COOKIE));
```

## What it contains

| Rust | TypeScript | |
| --- | --- | --- |
| `KmerLocale` | `KmerLocale` | the 25 locales: en, fr, es, pt, de, zh-Hans, ar, hi, bn, id, ja, ru, it, ko, tr, vi, ur, nl, pl, fa, ta, te, mr, gu, pa |
| `SUPPORTED_LOCALES` | `SUPPORTED_LOCALES` | same order |
| `DEFAULT_LOCALE` | `DEFAULT_LOCALE` | `en` |
| `LOCALE_COOKIE` | `LOCALE_COOKIE` | `kh_locale` |
| `RTL_LOCALES`, `KmerLocale::is_rtl`, `is_rtl` | `RTL_LOCALES`, `isRtl` | ar, fa, ur |
| `LOCALES`, `KmerLocale::info` | `LOCALES` | flag, English label, native label |
| `normalize_locale`, `str::parse::<KmerLocale>` | `normalizeLocale` | exact code, legacy Chinese aliases, then the language part |
| `resolve_locale`, `Candidate` | `resolveLocale` | first candidate that resolves, lists resolved recursively |
| `locale_cookie` | `localeCookie` | one year, `Path=/`, `SameSite=Lax`, `Secure`, optional `Domain` |
| `COMMON_MESSAGES`, `KmerLocale::messages`, `common_messages` | `COMMON_MESSAGES` | the 15 shared interface words in every locale |

With the `serde` feature, `KmerLocale` serialises as its code and `LocaleInfo` / `CommonMessages` use the TypeScript field names (`nativeLabel`, `signIn`, `createAccount`, `liveChat`). The crate has no dependency otherwise.

## Develop

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

`tests/fixtures/typescript-parity.json` holds what the TypeScript package returns for a list of tricky inputs, plus every constant and message. It was recorded once from KmerHosting/i18n (the TypeScript script that recorded it was removed so the repository holds only Rust; its history is in git). `cargo test --all-features` checks it.

Adding a locale means adding it to the TypeScript package and here (enum variant, `as_str`, `SUPPORTED_LOCALES`, `LOCALES`, `COMMON_MESSAGES`), then adding the new cases to the fixture.

See [PORTING.md](PORTING.md) for the parity table.
