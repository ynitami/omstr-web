import { execFileSync, spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "..");
const web = resolve(root, "web");
const noticesPath = resolve(root, "THIRD_PARTY_NOTICES.md");

const allowedLicenses = ["MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib", "Unlicense", "BSL-1.0", "Unicode-3.0", "MPL-2.0"];
const allowedFontLicenses = ["OFL-1.1", "Apache-2.0"];
const mapDataSuffixes = [".ocd", ".gpx", ".omap", ".xmap", ".ppen", ".omstr", ".omstrz"];
const mapDataHome = "fixtures/";
const allowedLicensesHint = `足してよいのは ${allowedLicenses.join("・")}（OR で選べるならそのどれか。MPL-2.0 は手を加えずに使う）。縛るのは直接の依存と、WebAssembly と npm の本番の依存に入る物だけ`;
const fontFiles = /^fonts\/[^/]+\.(?:ttf|otf|ttc|woff2?)$/i;
const exactCargoRequirement = /^=\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?$/;
const exactNpmVersion = /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/;
const purplePenSource = /https:\/\/github\.com\/[^/\s]+\/PurplePen, commit [0-9a-f]{40}/;

function run(command, args, cwd = root) {
  return execFileSync(command, args, { cwd, encoding: "utf8", stdio: ["ignore", "pipe", "inherit"], maxBuffer: 256 * 1024 * 1024 });
}

function trackedFiles() {
  return run("git", ["ls-files", "-z"]).split("\0").filter(Boolean);
}

function licenseTokens(expression) {
  return expression.replaceAll("/", " OR ").replace(/([()])/g, " $1 ").trim().split(/\s+/);
}

function licenseIsAllowed(expression, allowed) {
  if (typeof expression !== "string" || expression.trim() === "") return false;
  const tokens = licenseTokens(expression);
  let position = 0;
  const peekOperator = (operator) => tokens[position]?.toUpperCase() === operator;
  const anyOf = () => {
    let result = allOf();
    while (peekOperator("OR")) {
      position += 1;
      result = allOf() || result;
    }
    return result;
  };
  const allOf = () => {
    let result = single();
    while (peekOperator("AND")) {
      position += 1;
      result = single() && result;
    }
    return result;
  };
  const single = () => {
    const token = tokens[position++];
    if (token === "(") {
      const inner = anyOf();
      if (tokens[position++] !== ")") throw new Error(`括弧が閉じていない: ${expression}`);
      return inner;
    }
    if (token === undefined || token === ")") throw new Error(`読めない: ${expression}`);
    if (peekOperator("WITH")) position += 2;
    return allowed.includes(token);
  };
  try {
    const result = anyOf();
    return position === tokens.length && result;
  } catch {
    return false;
  }
}

function cargoMetadata(extraArgs = []) {
  return JSON.parse(run("cargo", ["metadata", "--manifest-path", "core/Cargo.toml", "--format-version", "1", "--locked", ...extraArgs]));
}

function cargoDependencyProblems() {
  const problems = [];
  const everyPlatform = cargoMetadata();
  const members = new Set(everyPlatform.workspace_members);
  const packages = new Map(everyPlatform.packages.map((entry) => [entry.id, entry]));
  const nodes = new Map(everyPlatform.resolve.nodes.map((node) => [node.id, node]));
  const describe = (entry) => `${entry.name} ${entry.version}（ライセンス: ${entry.license ?? "記載なし"}）`;

  for (const memberId of members) {
    const member = packages.get(memberId);
    for (const dependency of member.dependencies) {
      if (dependency.source !== null && !exactCargoRequirement.test(dependency.req)) {
        problems.push(`${member.name} の依存 ${dependency.name} の版が固定されていない（${dependency.req}）。core/Cargo.toml の [workspace.dependencies] に =x.y.z で書く`);
      }
    }
    for (const dependency of nodes.get(memberId).deps) {
      const entry = packages.get(dependency.pkg);
      if (!members.has(entry.id) && !licenseIsAllowed(entry.license, allowedLicenses)) {
        problems.push(`${member.name} が直接頼る ${describe(entry)} は、足してよいライセンスではない。${allowedLicensesHint}`);
      }
    }
  }

  const wasm = cargoMetadata(["--filter-platform", "wasm32-unknown-unknown"]);
  const wasmPackages = new Map(wasm.packages.map((entry) => [entry.id, entry]));
  const wasmNodes = new Map(wasm.resolve.nodes.map((node) => [node.id, node]));
  const boundary = wasm.packages.find((entry) => entry.name === "omstr-wasm" && members.has(entry.id));
  if (!boundary) return [...problems, "omstr-wasm が見つからない"];
  const shipped = new Set();
  const pending = [boundary.id];
  while (pending.length > 0) {
    const id = pending.pop();
    if (shipped.has(id)) continue;
    shipped.add(id);
    for (const dependency of wasmNodes.get(id).deps) {
      const compiledIn = dependency.dep_kinds.some((kind) => kind.kind === null);
      const runsOnlyAtBuild = wasmPackages.get(dependency.pkg).targets.some((target) => target.kind.includes("proc-macro"));
      if (compiledIn && !runsOnlyAtBuild) pending.push(dependency.pkg);
    }
  }
  for (const id of shipped) {
    const entry = wasmPackages.get(id);
    if (!members.has(id) && !licenseIsAllowed(entry.license, allowedLicenses)) {
      problems.push(`WebAssembly に入る ${describe(entry)} は、足してよいライセンスではない。${allowedLicensesHint}`);
    }
  }
  return problems;
}

function pnpmLicenses(extraArgs = []) {
  const output = run("pnpm", ["--dir", web, "licenses", "list", "--json", ...extraArgs]).trim();
  if (!output.startsWith("{")) return [];
  return Object.values(JSON.parse(output)).flat();
}

function npmDependencyProblems() {
  const problems = [];
  const manifest = JSON.parse(readFileSync(resolve(web, "package.json"), "utf8"));
  const direct = { ...manifest.dependencies, ...manifest.devDependencies };
  for (const [name, version] of Object.entries(direct)) {
    if (!exactNpmVersion.test(version)) problems.push(`web/package.json の ${name} の版が固定されていない（${version}）。x.y.z で書く`);
  }
  const installed = new Map(pnpmLicenses().map((entry) => [entry.name, entry.license]));
  for (const name of Object.keys(direct)) {
    const license = installed.get(name);
    if (license === undefined) problems.push(`web/package.json の ${name} のライセンスを pnpm licenses list で読めない`);
    else if (!licenseIsAllowed(license, allowedLicenses)) problems.push(`web/package.json が直接頼る ${name}（ライセンス: ${license}）は、足してよいライセンスではない。${allowedLicensesHint}`);
  }
  for (const entry of pnpmLicenses(["--prod"])) {
    if (!licenseIsAllowed(entry.license, allowedLicenses)) {
      problems.push(`配信に入る npm の ${entry.name} ${entry.versions.join(", ")}（ライセンス: ${entry.license}）は、足してよいライセンスではない。${allowedLicensesHint}`);
    }
  }
  return problems;
}

function markdownSection(text, heading) {
  const start = text.indexOf(`\n${heading}\n`);
  if (start < 0) return null;
  const level = heading.match(/^#+/)[0];
  const rest = text.slice(start + heading.length + 2);
  const end = rest.search(new RegExp(`\\n#{1,${level.length}} `));
  return end < 0 ? rest : rest.slice(0, end);
}

function tableRows(section) {
  const lines = section.split("\n").filter((line) => line.startsWith("|"));
  const cells = (line) => line.slice(1, line.lastIndexOf("|")).split("|").map((cell) => cell.trim());
  const [header, , ...rows] = lines.map(cells);
  return rows.map((row) => Object.fromEntries((header ?? []).map((name, index) => [name, row[index] ?? ""])));
}

function quotedNames(cell) {
  return [...cell.matchAll(/`([^`]+)`/g)].map((match) => match[1]);
}

function fontLicenseProblems(notices, tracked) {
  const section = markdownSection(notices, "## Bundled fonts");
  if (section === null) return ["THIRD_PARTY_NOTICES.md に「## Bundled fonts」の節が無い"];
  const licenseOf = new Map();
  for (const row of tableRows(section)) for (const name of quotedNames(row.File ?? "")) licenseOf.set(name, row.License);
  return tracked
    .filter((path) => fontFiles.test(path))
    .flatMap((path) => {
      const name = path.slice("fonts/".length);
      const license = licenseOf.get(name);
      if (license === undefined) return [`${path} が THIRD_PARTY_NOTICES.md の「Bundled fonts」の表に無い`];
      if (!licenseIsAllowed(license, allowedFontLicenses)) return [`${path} のライセンス（${license}）は、同梱してよいフォントのライセンスではない。同梱してよいのは ${allowedFontLicenses.join("・")}`];
      return [];
    });
}

function isMapData(path) {
  return path.split("/").some((segment) => mapDataSuffixes.some((suffix) => segment.toLowerCase().endsWith(suffix)));
}

function mapDataProblems(tracked) {
  return tracked
    .filter((path) => isMapData(path) && !path.startsWith(mapDataHome))
    .map((path) => `${path} は地図のファイルか、地図を入れるプロジェクト。実地図とそこから作ったものはコミットせず、合成の見本だけを ${mapDataHome} の下に置く`);
}

function ignoredByGit(path) {
  const result = spawnSync("git", ["check-ignore", "-q", "--no-index", path], { cwd: root });
  if (result.status !== 0 && result.status !== 1) throw new Error(`git check-ignore が失敗した: ${path}`);
  return result.status === 0;
}

function ocdIgnoreProblems(tracked) {
  const problems = [];
  if (!tracked.some((path) => path.startsWith(mapDataHome) && path.toLowerCase().endsWith(".ocd"))) {
    problems.push(`${mapDataHome} の下に合成の .ocd が一つも無い`);
  }
  for (const path of ["map.ocd", "web/public/maps/map.ocd", "core/crates/omstr-ocad/tests/map.ocd"]) {
    if (!ignoredByGit(path)) problems.push(`.gitignore が ${path} を無視しない。*.ocd を無視する行を残す`);
  }
  for (const path of ["fixtures/ocad/synthetic.ocd", "fixtures/canvas-scenes/scene/map.ocd"]) {
    if (ignoredByGit(path)) problems.push(`.gitignore が ${path} を無視する。${mapDataHome} の下の .ocd の例外（!fixtures/**/*.ocd）を残す`);
  }
  return problems;
}

function flattenedComment(text) {
  return text
    .split("\n")
    .map((line) => line.replace(/^\s*(?:\/\*+|\*\/|\*)?\s?/, "").replace(/\*\/\s*$/, ""))
    .join(" ")
    .replace(/\s+/g, " ")
    .trim();
}

function leadingBlockComment(text) {
  if (!text.startsWith("/*")) return null;
  const end = text.indexOf("*/");
  return end < 0 ? null : text.slice(0, end + 2);
}

function purplePenNoticeProblems(notices, tracked) {
  const problems = [];
  const noticeSection = markdownSection(notices, "### Notice for the ported code");
  const noticeText = noticeSection?.match(/```\n([\s\S]*?)```/)?.[1];
  if (!noticeText || !/^Copyright \(c\) 2006-2008, \S/m.test(noticeText) || !noticeText.includes("Redistribution and use in source and binary forms")) {
    return ["THIRD_PARTY_NOTICES.md の「Notice for the ported code」に Purple Pen の著作権表示とライセンス文が無い"];
  }
  const notice = flattenedComment(noticeText);
  const dataNoticeText = markdownSection(notices, "### Notice for the data converted from `symbols.xml`")?.match(/```\n([\s\S]*?)```/)?.[1] ?? "";
  const dataCopyright = dataNoticeText.split("\n").find((line) => line.startsWith("Copyright "));
  if (dataCopyright === undefined) problems.push("THIRD_PARTY_NOTICES.md の「Notice for the data converted from symbols.xml」に著作権表示が無い");
  const coverage = tableRows(markdownSection(notices, "## Purple Pen") ?? "");
  const portedCode = coverage.filter((row) => row.Files?.includes("(ported code)")).flatMap((row) => quotedNames(row.Files));
  const convertedData = coverage.filter((row) => row.Files?.includes("(data converted")).flatMap((row) => quotedNames(row.Files).filter((name) => name.endsWith(".json")));
  if (portedCode.length === 0) problems.push("THIRD_PARTY_NOTICES.md の「Which notice covers which files」に移植したファイルの行が無い");
  if (convertedData.length === 0) problems.push("THIRD_PARTY_NOTICES.md の「Which notice covers which files」に symbols.xml から変換したデータの行が無い");

  for (const path of portedCode) {
    if (!tracked.includes(path)) {
      problems.push(`THIRD_PARTY_NOTICES.md が挙げる移植したファイル ${path} が無い`);
      continue;
    }
    const header = leadingBlockComment(readFileSync(resolve(root, path), "utf8"));
    const flattened = header === null ? "" : flattenedComment(header);
    if (!flattened.includes(notice)) problems.push(`${path} の冒頭に Purple Pen の著作権表示とライセンス文が全部は残っていない`);
    if (!purplePenSource.test(flattened)) problems.push(`${path} の冒頭に Purple Pen の取得元（リポジトリとコミット）が無い`);
  }

  for (const path of tracked.filter((name) => name.startsWith("core/crates/") && name.endsWith(".rs"))) {
    const header = leadingBlockComment(readFileSync(resolve(root, path), "utf8"));
    if (header?.includes("Purple Pen") && !portedCode.includes(path)) {
      problems.push(`${path} は Purple Pen から移植したと冒頭に書くが、THIRD_PARTY_NOTICES.md の「Which notice covers which files」に無い`);
    }
  }

  for (const path of convertedData) {
    if (!tracked.includes(path)) {
      problems.push(`THIRD_PARTY_NOTICES.md が挙げる変換したデータ ${path} が無い`);
      continue;
    }
    const data = JSON.parse(readFileSync(resolve(root, path), "utf8"));
    if (dataCopyright === undefined || data.copyright !== dataCopyright.trim()) problems.push(`${path} の copyright に Purple Pen の著作権表示が無い`);
    if (!String(data.license ?? "").includes("Redistribution and use in source and binary forms")) problems.push(`${path} の license に Purple Pen のライセンス文が無い`);
    if (!/^[0-9a-f]{40}$/.test(String(data.sourceCommit ?? ""))) problems.push(`${path} の sourceCommit に取得元のコミットが無い`);
  }
  return problems;
}

const shellNameBeforeNonAscii = /\$[A-Za-z_][A-Za-z0-9_]*(?=[^\x00-\x7F])/g;

function shellVariableNameProblems(tracked) {
  return tracked
    .filter((path) => path.startsWith("scripts/") && path.endsWith(".sh"))
    .flatMap((path) =>
      readFileSync(resolve(root, path), "utf8")
        .split("\n")
        .flatMap((line, index) =>
          [...line.matchAll(shellNameBeforeNonAscii)].map(
            (match) => `${path}:${index + 1} の ${match[0]} の直後に ASCII でない文字が続く。macOS の /bin/sh（bash 3.2）は UTF-8 の locale でその文字を名前に含めて読む。\${${match[0].slice(1)}} と書く`,
          ),
        ),
    );
}

const checks = [
  ["依存のライセンスと版（Rust）", () => cargoDependencyProblems()],
  ["依存のライセンスと版（npm）", () => npmDependencyProblems()],
  ["同梱するフォントのライセンス", (notices, tracked) => fontLicenseProblems(notices, tracked)],
  ["地図のファイルは fixtures/ の合成の見本だけ", (_notices, tracked) => mapDataProblems(tracked)],
  [".gitignore の .ocd と fixtures/ の例外", (_notices, tracked) => ocdIgnoreProblems(tracked)],
  ["Purple Pen の著作権表示とライセンス文", (notices, tracked) => purplePenNoticeProblems(notices, tracked)],
  ["sh の変数の名前のすぐ後に ASCII でない文字を置かない", (_notices, tracked) => shellVariableNameProblems(tracked)],
];

const notices = readFileSync(noticesPath, "utf8");
const tracked = trackedFiles();
let failed = false;
for (const [name, check] of checks) {
  const problems = check(notices, tracked);
  console.log(`${problems.length === 0 ? "通った" : "落ちた"}: ${name}`);
  for (const problem of problems) console.error(`  ${problem}`);
  failed ||= problems.length > 0;
}
if (failed) process.exit(1);
