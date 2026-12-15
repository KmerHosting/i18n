# Porting notes: @kmerhosting/i18n (TypeScript) to Rust

Source: KmerHosting/i18n at `e90afb4` (package version 0.4.0: 25 locales, including Tamil, Telugu, Marathi, Gujarati and Punjabi). Target: this crate, `kmerhosting-i18n` 0.4.0.

The package has no server side, no Supabase use and no deploy files: it is a library used by the KmerHosting web fronts. The Rust crate gives the Rust services the same contract. The web fronts keep using the TypeScript package (tarball) as before.

## Parity table

| Source (`src/index.ts`, `src/messages.ts`) | Rust | Status |
| --- | --- | --- |
| `SUPPORTED_LOCALES` (25, ordered) | `SUPPORTED_LOCALES: [KmerLocale; 25]` | ported, same order |
| `type KmerLocale` | `enum KmerLocale` (`as_str`, `from_code`, `Display`, `FromStr`) | ported |
| `DEFAULT_LOCALE` | `DEFAULT_LOCALE` | ported |
| `LOCALE_COOKIE` | `LOCALE_COOKIE` | ported |
| `RTL_LOCALES` (a `Set`) | `RTL_LOCALES` (an array), `KmerLocale::is_rtl` | ported |
| `LOCALES` (`code`, `flag`, `label`, `nativeLabel`) | `LOCALES: [LocaleInfo; 25]`, `KmerLocale::info` | ported, texts copied as-is |
| `normalizeLocale(value: unknown)` | `normalize_locale(&str)` | ported, same rules (JavaScript `trim` white space, case-sensitive exact match first, `zh`/`zh-cn`/`zh-sg` aliases, language part before `-` or `_`) |
| `resolveLocale(...candidates: unknown[])` | `resolve_locale(impl IntoIterator<Item: Into<Candidate>>)` | ported, including the rule that a nested list counts only when it resolves to a non-default locale |
| `isRtl(locale: unknown)` | `is_rtl(&str)` | ported |
| `localeCookie(locale, domain?)` | `locale_cookie(KmerLocale, Option<&str>)` | ported, byte-identical cookie string |
| `COMMON_MESSAGES`, `type CommonMessages` | `COMMON_MESSAGES`, `struct CommonMessages`, `KmerLocale::messages` | ported, every message copied as-is (generated from the TypeScript object, checked by test) |
| `tests/locale.test.ts` (4 tests) | unit tests in `src/lib.rs` | ported (and extended) |
| none | `tests/typescript_parity.rs` + fixture | added: compares constants, every message and 50+ normalisation, RTL, resolution and cookie cases with the TypeScript output |
| `dist/` build (`bun build`, `tsc --declaration`) | none | not applicable: a Rust crate is used from source |
| `serde` shapes (JSON of `LOCALES`, `COMMON_MESSAGES`) | optional `serde` feature | added, same field names as the TypeScript objects |

## Typing differences

The TypeScript functions take `unknown` and call `String(value || "")`, so `null`, `undefined`, `0` and `false` count as empty. In Rust a raw value is a `&str`; a value that may be missing is an `Option<&str>`, passed to `resolve_locale` as `Candidate::Missing`. Numbers and other JavaScript values have no Rust equivalent here.

One JavaScript accident is not reproduced: the legacy alias table was a plain object, so `normalizeLocale("constructor")` or `normalizeLocale("toString")` returned a function from `Object.prototype` instead of `null`. Rust returns `None` for these.

## Not in the source

The TypeScript package has no `Accept-Language` parser (no q-values, no list splitting): callers pass candidates to `resolveLocale` themselves. The Rust crate does the same and does not add one, so both stay identical. `normalize_locale("en-US,en;q=0.9")` gives `en`, as in TypeScript, because only the part before the first `-` is looked at.
