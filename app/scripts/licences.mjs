// Writes the licences of all libraries in the Windows app to licences/Libraries.txt.
// With --check it writes nothing, and fails if the file is not up to date.
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const app = join(import.meta.dirname, "..");
const to = join(app, "../licences/Libraries.txt");
const isLicence = (f) => /^(licen[cs]e|copying|copyright|notice|unlicense)/i.test(f) && !/\.(rs|json|toml|html|spdx)$/i.test(f);
const tidy = (s) => s.replace(/\r\n?/g, "\n").replace(/[ \t]+$/gm, "").trim();
const textsIn = (folder) => {
  if (!existsSync(folder)) return [];
  const files = readdirSync(folder, { withFileTypes: true });
  const own = files.filter((f) => f.isFile() && isLicence(f.name)).map((f) => join(folder, f.name));
  const more = files.filter((f) => f.isDirectory() && /^licen[cs]es?$/i.test(f.name)).flatMap((d) => readdirSync(join(folder, d.name)).map((f) => join(folder, d.name, f)));
  return [...own, ...more].sort().map((f) => tidy(readFileSync(f, "utf8"))).filter((s) => s !== "");
};

// What the Windows app is linked with. Tools that only build it are not in it.
const all = JSON.parse(execFileSync("cargo", ["metadata", "--format-version", "1", "--locked", "--filter-platform", "x86_64-pc-windows-msvc", "--manifest-path", join(app, "src-tauri/Cargo.toml")], { maxBuffer: 1 << 28 }));
const nodes = new Map(all.resolve.nodes.map((n) => [n.id, n]));
const seen = new Set();
const walk = (id) => {
  if (seen.has(id)) return;
  seen.add(id);
  nodes.get(id).deps.filter((d) => d.dep_kinds.some((k) => k.kind === null)).forEach((d) => walk(d.pkg));
};
walk(all.resolve.root);
const libraries = all.packages.filter((p) => seen.has(p.id) && p.source).map((p) => ({ name: `${p.name} ${p.version}`, licence: p.license ?? "see its text", from: p.repository, texts: textsIn(dirname(p.manifest_path)) }));

const npm = JSON.parse(readFileSync(join(app, "package-lock.json"), "utf8")).packages;
for (const [path, p] of Object.entries(npm)) {
  if (path === "" || p.dev || p.optional || p.peer) continue;
  libraries.push({ name: `${path.replace(/^.*node_modules\//, "")} ${p.version} (page)`, licence: p.license, from: null, texts: textsIn(join(app, path)) });
}
libraries.sort((a, b) => (a.name < b.name ? -1 : 1));

const byText = new Map();
for (const l of libraries) for (const t of l.texts) byText.set(t, [...(byText.get(t) ?? []), l.name]);
const line = "-".repeat(72);
const out = [
  "The libraries in the Nivid app for Windows, with their licences.",
  "This file is made by app/scripts/licences.mjs. Do not change it by hand.",
  "",
  ...libraries.map((l) => `${l.name}: ${l.licence}${l.texts.length === 0 ? ` (no text in the package${l.from ? `, see ${l.from}` : ""})` : ""}`),
  "",
  ...[...byText].flatMap(([text, names]) => [line, names.join(", "), line, "", text, ""]),
].join("\n");

if (process.argv.includes("--check")) {
  if (!existsSync(to) || tidy(readFileSync(to, "utf8")) !== tidy(out)) {
    console.error("licences/Libraries.txt is not up to date. Run: npm run licences");
    process.exit(1);
  }
} else writeFileSync(to, out);
console.log(`${libraries.length} libraries, ${byText.size} texts, ${libraries.filter((l) => l.texts.length === 0).length} without a text`);
