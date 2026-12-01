import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";

const root = resolve(import.meta.dirname, "..");
const web = resolve(root, "web");
const noticesPath = resolve(root, "THIRD_PARTY_NOTICES.md");
const sourcemapBuild = resolve(process.env.OMSTR_TEST_OUT ?? resolve(root, "tmp/W0a"), "third-party-sourcemap");
const check = process.argv.includes("--check");

function run(command, args, cwd = root) {
  return execFileSync(command, args, { cwd, encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] });
}

function rustCrates() {
  const tree = run("cargo", [
    "tree",
    "--manifest-path",
    "core/Cargo.toml",
    "-p",
    "omstr-wasm",
    "-e",
    "normal,no-proc-macro",
    "--target",
    "wasm32-unknown-unknown",
    "--prefix",
    "none",
  ]);
  const crates = new Map();
  for (const line of tree.split("\n")) {
    if (!line.trim() || line.startsWith("omstr-") || line.includes("(*)")) continue;
    const [name, version] = line.trim().split(/\s+/);
    crates.set(`${name} ${version}`, { name, version: version.replace(/^v/, "") });
  }
  return [...crates.values()].sort((a, b) => a.name.localeCompare(b.name));
}

function mapFiles(dir) {
  return readdirSync(dir, { withFileTypes: true, recursive: true })
    .filter((entry) => entry.isFile() && entry.name.endsWith(".map"))
    .map((entry) => join(entry.parentPath, entry.name));
}

function npmPackagesInArtifact() {
  run(resolve(web, "node_modules/.bin/vite"), ["build", "--sourcemap", "--logLevel", "warn", "--emptyOutDir", "--outDir", sourcemapBuild], web);
  const packages = new Set();
  for (const map of mapFiles(sourcemapBuild)) {
    for (const source of JSON.parse(readFileSync(map, "utf8")).sources ?? []) {
      const matches = [...source.matchAll(/node_modules\/((?:@[^/]+\/)?[^/]+)\//g)];
      const last = matches.at(-1);
      if (last) packages.add(last[1]);
    }
  }
  return [...packages].sort();
}

function npmProductionLicenses() {
  const output = run("pnpm", ["--dir", web, "licenses", "list", "--prod", "--json"]).trim();
  if (!output.startsWith("{")) return [];
  return Object.values(JSON.parse(output))
    .flat()
    .map((entry) => entry.name)
    .sort();
}

const rust = rustCrates();
const npm = npmPackagesInArtifact();
const npmProduction = npmProductionLicenses();

console.log("Rust（境界の crate が WebAssembly に入れるもの）:");
for (const { name, version } of rust) console.log(`  ${name} ${version}`);
console.log("npm（配信の成果物の sourcemap に出るもの）:");
for (const name of npm) console.log(`  ${name}`);
if (npm.length === 0) console.log("  （なし）");
const notInArtifact = npmProduction.filter((name) => !npm.includes(name));
if (notInArtifact.length > 0) {
  console.log(`npm の本番の依存のうち成果物に出ないもの: ${notInArtifact.join(", ")}`);
}

if (check) {
  const lines = readFileSync(noticesPath, "utf8").split("\n");
  const listed = (name, version) =>
    lines.some((line) => line.startsWith("|") && line.includes(`\`${name}\``) && (version === undefined || line.includes(`| ${version} |`)));
  const missing = [
    ...rust.filter(({ name, version }) => !listed(name, version)).map(({ name, version }) => `${name} ${version}`),
    ...[...new Set([...npm, ...npmProduction])].filter((name) => !listed(name)),
  ];
  const purplePen = readFileSync(noticesPath, "utf8").includes("Copyright (c) 2006-2008, Peter Golde");
  if (!purplePen) missing.push("Purple Pen の著作権表示");
  if (missing.length > 0) {
    console.error(`THIRD_PARTY_NOTICES.md に無いもの: ${missing.join(", ")}`);
    process.exit(1);
  }
  console.log("THIRD_PARTY_NOTICES.md に全部ある");
}
