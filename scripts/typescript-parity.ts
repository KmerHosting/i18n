// Regenerates tests/fixtures/typescript-parity.json from the TypeScript package.
// Usage (from this repository): bun scripts/typescript-parity.ts ../i18n/src/index.ts
// The first argument is the path to KmerHosting/i18n's src/index.ts.
const source = process.argv[2];
if (!source) throw new Error("usage: bun scripts/typescript-parity.ts <path to KmerHosting/i18n/src/index.ts>");
const output = new URL("../tests/fixtures/typescript-parity.json", import.meta.url).pathname;
const { SUPPORTED_LOCALES, LOCALES, COMMON_MESSAGES, DEFAULT_LOCALE, LOCALE_COOKIE, RTL_LOCALES, normalizeLocale, resolveLocale, isRtl, localeCookie } = await import(require("node:path").resolve(source));
const inputs = ["", " ", "en", "EN", " fr ", "fr-CM", "fr_CA", "FR-ca", "zh", "ZH", "zh-CN", "zh-cn", "zh-SG", "zh-sg", "zh-TW", "zh-Hans", "zh-hans", "ZH-HANS", "zh-Hans-CN", "zh_Hans", "pt-BR", "pt_br", "cs", "xx", "ta-IN", "pa-Guru-IN", "ar-EG", "fa-IR", "ur-PK", "he", "-fr", "fr-", "_", "en ", "﻿de", " it\n", "es-419", "en-US,en;q=0.9", "İt", "TR", "ko-KR", "ja-JP", "vi", "nl-BE", "pl-PL", "ru-RU", "id-ID", "bn-BD", "hi-IN", "gu", "mr", "te"];
const normalize = inputs.map(i => [i, normalizeLocale(i)]);
const rtl = inputs.map(i => [i, isRtl(i)]);
const resolve = [
  [["cs", "xx"], resolveLocale("cs", "xx")],
  [[undefined, "fr-CM"], resolveLocale(undefined, "fr-CM")],
  [[["xx", "de"], "fr"], resolveLocale(["xx", "de"], "fr")],
  [[["en"], "fr"], resolveLocale(["en"], "fr")],
  [[["xx"], "ja"], resolveLocale(["xx"], "ja")],
  [[[["ko"]], "ja"], resolveLocale([["ko"]], "ja")],
  [["en", "fr"], resolveLocale("en", "fr")],
  [[], resolveLocale()],
  [["", null, "ar"], resolveLocale("", null, "ar")],
];
const cookies = [["fr", null], ["fr", ".kmerhosting.com"], ["zh-Hans", ""], ["ar", "kmerhosting.com"]].map(([l, d]) => [l, d, localeCookie(l as any, (d ?? undefined) as any)]);
await Bun.write(output, JSON.stringify({ SUPPORTED_LOCALES, DEFAULT_LOCALE, LOCALE_COOKIE, RTL_LOCALES: [...RTL_LOCALES], LOCALES, COMMON_MESSAGES, normalize, rtl, resolve, cookies }, null, 2) + "\n");
