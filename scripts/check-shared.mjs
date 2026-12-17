// Checks the files both apps share (shared/) against each other and against the engine:
// every string in English is in Tamil with the same {placeholders}, every warning and error the
// engine can report has a sentence, and the presets only use settings the engine knows.
// Run: node scripts/check-shared.mjs
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";

const root = new URL("..", import.meta.url).pathname;
const read = (p) => JSON.parse(readFileSync(join(root, p), "utf8"));
let failures = 0;
const fail = (msg) => { console.error("✗ " + msg); failures++; };

// Strings
const en = read("shared/strings/en.json");
for (const file of readdirSync(join(root, "shared/strings"))) {
  if (file === "en.json") continue;
  const other = read(`shared/strings/${file}`);
  for (const key of Object.keys(en)) {
    if (!(key in other)) { fail(`${file} is missing "${key}"`); continue; }
    const want = new Set(en[key].match(/\{\w+\}/g) ?? []);
    const got = new Set(other[key].match(/\{\w+\}/g) ?? []);
    if ([...want].some((p) => !got.has(p)) || [...got].some((p) => !want.has(p))) fail(`${file} "${key}" has other {placeholders}`);
    if (!other[key].trim()) fail(`${file} "${key}" is empty`);
  }
  for (const key of Object.keys(other)) if (!(key in en)) fail(`${file} has "${key}", which English doesn't`);
}

// Every warning and error code in the engine has a sentence.
const src = readdirSync(join(root, "core/src")).map((f) => readFileSync(join(root, "core/src", f), "utf8")).join("\n");
const warnings = new Set([...src.matchAll(/warnings\.push\("(\w+)"/g)].map((m) => m[1]));
for (const w of warnings) if (!(`warning.${w}` in en)) fail(`engine warning "${w}" has no warning.${w} string`);
const errors = new Set([...src.matchAll(/Self::new\("(\w+)"/g), ...src.matchAll(/Error::new\("(\w+)"/g)].map((m) => m[1]));
for (const e of errors) if (!(`error.${e}` in en)) fail(`engine error "${e}" has no error.${e} string`);
if (warnings.size < 5 || errors.size < 5) fail(`found only ${warnings.size} warnings and ${errors.size} errors in the engine; the patterns may be out of date`);

// Presets use known settings, and every preset has a name.
const presets = read("shared/presets.json");
const known = new Set(["mode", "quality", "targetKb", "targetReduction", "format", "resize", "metadata", "colorProfile", "applyOrientation", "background", "keepOriginalIfLarger", "jpeg", "png", "webp", "avif"]);
for (const p of presets.presets) {
  if (!(`preset.${p.id}` in en)) fail(`preset "${p.id}" has no preset.${p.id} string`);
  for (const k of Object.keys(p.settings)) if (!known.has(k)) fail(`preset "${p.id}" uses unknown setting "${k}"`);
  if (!src.includes("pub quality: u8")) fail("settings.rs changed; update the known settings list here");
}
if (!presets.presets.some((p) => p.id === presets.default)) fail(`default preset "${presets.default}" doesn't exist`);

// Test cases parse and are not empty.
const naming = read("shared/tests/naming.json");
if (!naming.cases.length) fail("shared/tests/naming.json has no cases");
const formatting = read("shared/tests/formatting.json");
if (!formatting.bytes.length || !formatting.percent.length) fail("shared/tests/formatting.json has no cases");

// The Mac app reads the engine's header through a link; it must point at core/include.
const header = readFileSync(join(root, "core/include/slimmark.h"), "utf8");
for (const fn of ["slimmark_version", "slimmark_compress", "slimmark_probe", "slimmark_zip", "slimmark_free"]) {
  if (!header.includes(fn + "(")) fail(`slimmark.h has no ${fn}`);
  if (!src.includes(`fn ${fn}(`)) fail(`the engine has no ${fn}`);
}

if (failures) { console.error(`\n${failures} problem(s).`); process.exit(1); }
console.log(`✓ ${Object.keys(en).length} strings in every language, ${warnings.size} warnings and ${errors.size} errors covered, ${presets.presets.length} presets, ${naming.cases.length} naming and ${formatting.bytes.length + formatting.percent.length} formatting cases`);
