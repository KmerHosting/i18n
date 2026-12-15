<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/logo-inline-white.png">
  <img src=".github/assets/logo-inline-blue.png" alt="KmerHosting" height="56">
</picture>

# kmerhosting-i18n

**The shared KmerHosting locale contract, in Rust.**

[![CI](https://github.com/KmerHosting/i18n-rust/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/KmerHosting/i18n-rust/actions/workflows/ci.yml)
[![License: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-blue.svg)](LICENSE)
[![Rust 1.85+](https://img.shields.io/badge/rust-1.85%2B-orange.svg?logo=rust)](https://www.rust-lang.org)
[![Ubuntu 24.04](https://img.shields.io/badge/CI-Ubuntu%2024.04-e95420.svg?logo=ubuntu&logoColor=white)](.github/workflows/ci.yml)

[Development](docs/DEVELOPMENT.md) · [Porting notes](PORTING.md)

</div>

---

The 25 supported locales, how a cookie, browser language or query value becomes one of them,
the `kh_locale` cookie, right-to-left locales, language-picker entries and the interface words
every KmerHosting site shares. It gives the same answers as `@kmerhosting/i18n` 0.4.0, checked
in CI against a fixture recorded from the TypeScript package.

## Use

```toml
[dependencies]
kmerhosting-i18n = { git = "https://github.com/KmerHosting/i18n-rust", branch = "main" }
```

```rust
use kmerhosting_i18n::{Candidate, KmerLocale, normalize_locale, resolve_locale};

let locale = resolve_locale([Candidate::from(None::<&str>), Candidate::from("fr-CM")]);
assert_eq!(locale, KmerLocale::Fr);
assert_eq!(normalize_locale("zh-CN"), Some(KmerLocale::ZhHans));
assert!(KmerLocale::Ar.is_rtl());
assert_eq!(locale.messages().sign_in, "Se connecter");
```

No dependency by default; the `serde` feature uses the TypeScript field names.

## License

[GNU Affero General Public License v3.0](LICENSE).
