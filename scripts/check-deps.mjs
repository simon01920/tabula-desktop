// Dependency rules cargo-deny cannot see. Usage: node scripts/check-deps.mjs
//   1. no paid @tiptap-pro/* package in any package.json or lockfile
//   2. nothing comes from reference/
//   3. npm packages installed by the root workspace carry an allowed licence
//   4. NOTICE names the version of every npm package that the interface is built with
import assert from "node:assert";
import { execSync } from "node:child_process";
import { readFileSync } from "node:fs";

const run = (command) => execSync(command, { encoding: "utf8", maxBuffer: 1 << 26 });
// Tracked and new files; ignored ones (node_modules, target, reference/) are left out.
const files = run("git ls-files --cached --others --exclude-standard").split("\n").filter(Boolean);
const manifests = files.filter((f) =>
  /(^|\/)(package\.json|pnpm-lock\.yaml|pnpm-workspace\.yaml|package-lock\.json|yarn\.lock|Cargo\.toml|Cargo\.lock)$/.test(f),
);
assert(manifests.includes("pnpm-lock.yaml") && manifests.includes("Cargo.lock"), "lockfiles not found");

const isPaid = (text) => text.includes("@tiptap-pro/");
const fromReference = (text) => /(^|[\s"'=:/\\])reference[/\\]/m.test(text);
// self-check of the two patterns
assert(isPaid('"@tiptap-pro/extension-x": "1"') && !isPaid('"@tiptap/core": "1"'));
assert(fromReference('path = "../../reference/x"') && !fromReference('"preference/x"'));

const bad = files.filter((f) => f.startsWith("reference/")).map((f) => `${f}: file under reference/`);
for (const file of manifests) {
  const text = readFileSync(file, "utf8");
  if (isPaid(text)) bad.push(`${file}: paid @tiptap-pro package`);
  if (fromReference(text)) bad.push(`${file}: points into reference/`);
}

const allowed = new Set([
  "MIT", "MIT-0", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "ISC", "0BSD", "Zlib", "Unicode-3.0", "BlueOak-1.0.0",
  "Apache-2.0 OR MIT", "MIT OR Apache-2.0",
  "MPL-2.0", // file-level copyleft, AGPL compatible
]);
const licences = JSON.parse(run("pnpm -r licenses list --json"));
assert(Object.keys(licences).length > 0, "pnpm reported no packages: run pnpm install");
for (const [licence, packages] of Object.entries(licences)) {
  if (!allowed.has(licence)) bad.push(`licence "${licence}": ${packages.map((p) => p.name).join(", ")}`);
}

const notice = readFileSync("NOTICE", "utf8");
for (const [name, version] of Object.entries(JSON.parse(readFileSync("apps/desktop/package.json", "utf8")).dependencies)) {
  if (!notice.includes(version)) bad.push(`NOTICE: no notice for ${name} ${version}`);
}

if (bad.length) {
  console.error(bad.join("\n"));
  process.exit(1);
}
console.log(`dependency rules ok: ${manifests.length} manifests, ${Object.keys(licences).join(", ")}`);
