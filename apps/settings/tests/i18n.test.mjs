import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";
import test from "node:test";
import { transformWithEsbuild } from "vite";

const filename = fileURLToPath(new URL("../src/i18n.ts", import.meta.url));
const { code } = await transformWithEsbuild(readFileSync(filename, "utf8"), filename, { format: "cjs" });
const module = { exports: {} };
new Function("require", "module", "exports", code)(createRequire(filename), module, module.exports);
const { resolveLanguage, textsFor } = module.exports;

test("every language resolves to English only", () => {
  for (const [language, tag] of [
    ["auto", "es-PE"], ["auto", "en-GB"], ["auto", "fr-CA"], ["auto", "zh-Hans-CN"],
    ["auto", "hi-IN"], ["auto", "ar-SA"], ["auto", "bn-BD"], ["auto", "fa-IR"],
    ["auto", "pt-BR"], ["auto", "de-DE"], ["auto", "ja-JP"], ["auto", "ru-RU"],
    ["auto", "ko-KR"], ["auto", "constructor"], ["auto", ""],
    ["en", "de-DE"], ["en", "es-PE"],
  ]) assert.equal(resolveLanguage(language, tag), "en", `${language}/${tag}`);
  assert.equal(textsFor("en").language, "Language");
});

test("the only language offered in Settings is English, understood by the shared config and the Dock", () => {
  const { LANGUAGE_OPTIONS } = module.exports;
  assert.deepEqual(LANGUAGE_OPTIONS, [{ value: "en", label: "English" }]);
  const root = fileURLToPath(new URL("../../../", import.meta.url));
  const config = readFileSync(`${root}crates/muelle-config/src/config.rs`, "utf8");
  const variants = config.match(/pub enum Language \{([\s\S]*?)\n\}/)?.[1] ?? "";
  assert.match(variants, /^\s*En,/m, "muelle-config Language::En");
  assert.doesNotMatch(variants, /^\s*(Es|Fr|De|Zh|Hi|Ar|Bn|Pt|Ru|Ko|Fa),/m);
  assert.ok(
    readFileSync(`${root}apps/dock/src/strings.rs`, "utf8").includes("mod en;"),
    "apps/dock/src/strings/en.rs",
  );
});
