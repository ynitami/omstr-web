import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { count, mentions, resultsOf, rowsOf, sections } from "./testPortTables.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");

const fixed = {
  doc: "docs/test-port/W5a-2.md",
  sent: "docs/test-port/W5a-1.md",
  progress: "docs/progress.md",
  swift: "tmp/swift/e1a0687/Tests",
};
const required = ["results", "listed", "ignored", "webkit-skips-before"];
const optional = ["dump"];

function readOptions(argv) {
  const options = Object.fromEntries(Object.entries(fixed).map(([name, path]) => [name, resolve(root, path)]));
  for (let i = 0; i < argv.length; i += 2) {
    const name = argv[i].replace(/^--/, "");
    if (!(name in fixed || required.includes(name) || optional.includes(name)) || argv[i + 1] === undefined) throw new Error(`unknown or incomplete flag: ${argv[i]}`);
    options[name] = resolve(process.cwd(), argv[i + 1]);
  }
  for (const name of required) if (!options[name]) throw new Error(`--${name} is required`);
  return options;
}

const options = readOptions(process.argv.slice(2));
const failures = [];
const fail = (message) => failures.push(message);

const STAGE = "W5a-2";
const START = "^Start W5a-2";
const SENT_LATER = "後の段";
const SENT_OTHERS = "ほかのファイルから足したメソッド";
const EXPORT_TESTS = "ExportTests";
const ASSIGNED_FILES = ["DescriptionSheetTests", "SheetPDFTests", "SheetBaselinePictureTests", "SplitExportTests", "SplitRangeSheetTests", "WholeWindowSheetPictureTests"];
const OWNER_PRINT_AREA_DECISION = "持ち主の決定（印刷範囲は用紙の枠を動かすだけ）";
const UNNEEDED_KINDS = ["ux4", "実地図", "Swift だけの仕組み", OWNER_PRINT_AREA_DECISION];
const STAGE_SCOPES = {
  W5b: ["IOF", ".ocd"],
  WX: ["652292d"],
};
const OWN_SCOPE = ["定義表", "シート", "紙の絵", "PDF の下絵", "割り当て", "印刷の下見"];
const DESTINATIONS = ["この段の流れ", "書き写した", "上流で済み", "後の段", "不要"];
const EXPECTED_COUNTS = { rows: 35, methods: 35 };
const REAL_MAPS = "environment_paths";
const FIX_FLOWS = [
  ["web/tests/editor-description-table.spec.ts", "PastingTheTableInACornerPutsItThereAndItIsDrawnOnlyWithTheTableTool"],
  ["web/tests/editor-description-table.spec.ts", "DraggingTheTableOnTheMapMovesItAndFreesItsCorner"],
  ["web/tests/editor-description-table.spec.ts", "AMovedTableShowsTheFreeCornerAndRepastingKeepsItsPlaceWithTheNewCellSize"],
  ["web/tests/editor-description-table.spec.ts", "TheTableCoversTheCourseBelowIt"],
  ["web/tests/editor-description-table.spec.ts", "TheTablePanelSaysWhichVariationItShows"],
  ["web/tests/editor-print-preview.spec.ts", "ThePrintPreviewDrawsThePastedTableAndTheLabelAvoidsIt"],
  ["web/tests/editor-print-preview.spec.ts", "AForkedCoursePreviewSaysThePdfIsTheOverview"],
  ["web/tests/editor-paper-picture.spec.ts", "ThePaperPictureIsBuiltInAWorkerAndKeyedByTheSheet"],
  ["web/tests/editor-paper-picture.spec.ts", "ThePaperPictureIsTheSheetPdfPage"],
  ["web/tests/editor-description-grid.spec.ts", "EveryDescriptionSymbolPictureIsTheRustPainterOutput"],
];

function read(path) {
  if (!existsSync(path)) {
    fail(`missing input: ${path}`);
    return "";
  }
  return readFileSync(path, "utf8");
}

function table(all, name) {
  if (!all[name]) {
    fail(`missing section "## ${name}"`);
    return [];
  }
  return rowsOf(all[name]);
}

const keyLine = (key) => {
  const match = key.match(/^(docs\/test-port\/[^:]+):(\d+)$/);
  if (!match) return null;
  const path = resolve(root, match[1]);
  if (!existsSync(path)) return null;
  const lines = readFileSync(path, "utf8").split("\n");
  return { path: match[1], file: basename(match[1]), lines, index: Number(match[2]) - 1, text: lines[Number(match[2]) - 1] ?? "" };
};

const methodsIn = (text) => [...text.matchAll(/func (test\w+)\(/g)].map((match) => match[1]);
const swiftFiles = (dir) =>
  readdirSync(dir, { withFileTypes: true }).flatMap((entry) => (entry.isDirectory() ? swiftFiles(resolve(dir, entry.name)) : entry.name.endsWith(".swift") ? [resolve(dir, entry.name)] : []));
const swiftClasses = new Map();
const classesOfFile = new Map();
for (const path of existsSync(options.swift) ? swiftFiles(options.swift) : []) {
  const file = basename(path, ".swift");
  const parts = readFileSync(path, "utf8").split(/^(?=.*\bclass \w+\s*:\s*XCTestCase)/m);
  for (const part of parts) {
    const name = part.match(/\bclass (\w+)\s*:\s*XCTestCase/)?.[1];
    if (!name) continue;
    swiftClasses.set(name, [...(swiftClasses.get(name) ?? []), ...methodsIn(part)]);
    if (path.includes(`/${EXPORT_TESTS}/`)) classesOfFile.set(file, [...(classesOfFile.get(file) ?? []), name]);
  }
}
const isSwiftTest = (key) => {
  const [group, method] = key.split(".");
  return swiftClasses.has(group) && swiftClasses.get(group).includes(method);
};

const progressRows = () => rowsOf(read(options.progress).split("\n"));
function laterStages() {
  const names = progressRows().map((row) => row["段"]);
  const at = names.indexOf(STAGE);
  if (at < 0) fail(`${STAGE} is not in the stage list of ${fixed.progress}`);
  return new Set(names.slice(at + 1));
}
const startCommit = () => progressRows().find((found) => found["段"] === STAGE)?.["起こしたときのコミット"] ?? "";

const sent = sections(read(options.sent));
const sentRows = [
  ...table(sent, SENT_LATER).filter((row) => (row["段"] ?? "").split("・").includes(STAGE)),
  ...table(sent, SENT_OTHERS).filter((row) => row["行き先"] === STAGE),
].map((row) => {
  const upstream = keyLine(row["鍵"]);
  return { key: row["鍵"], text: `${upstream?.text ?? ""} ${Object.values(row).join(" ")}` };
});
const sentKeys = new Set(Object.values(sent).flatMap((lines) => rowsOf(lines).map((row) => row["鍵"])).filter((key) => key));

const rows = sentRows;
const methods = ASSIGNED_FILES.flatMap((file) => (classesOfFile.get(file) ?? []).flatMap((group) => (swiftClasses.get(group) ?? []).map((method) => `${group}.${method}`)));
const actualCounts = { rows: rows.length, methods: methods.length };
for (const [name, expected] of Object.entries(EXPECTED_COUNTS)) if (actualCounts[name] !== expected) fail(`input ${name} has ${actualCounts[name]} keys, expected ${expected}`);

const rowsNaming = (method) => rows.filter((row) => mentions(row.text, method.split(".").pop())).map((row) => row.key);
const named = new Map(methods.map((method) => [method, rowsNaming(method)]).filter(([, found]) => found.length > 0));

if (options.dump) {
  writeFileSync(options.dump, JSON.stringify({ rows, methods, named: Object.fromEntries(named) }, null, 2));
}

const doc = sections(read(options.doc));
const copied = table(doc, "書き写した");
const flows = table(doc, "この段の流れ");
const done = table(doc, "上流で済み");
const later = table(doc, "後の段");
const unneeded = table(doc, "不要");
const inRows = table(doc, "1 の行に出るメソッド");
const notices = table(doc, "知らせ（ファイルの割り当てで済む）");
const others = table(doc, "ほかのファイルから足したメソッド");

const splitKeys = (text) => (text ?? "").split("、").map((key) => key.trim()).filter((key) => key !== "");
const placed = [
  ...copied.map((row) => row["鍵"]),
  ...flows.flatMap((row) => splitKeys(row["元の行の鍵"])),
  ...done.map((row) => row["鍵"]),
  ...later.map((row) => row["鍵"]),
  ...unneeded.map((row) => row["鍵"]),
  ...inRows.map((row) => row["鍵"]),
  ...notices.map((row) => row["鍵"]),
];
const expected = [...rows.map((row) => row.key), ...methods];
for (const [key, times] of count(placed)) if (times > 1) fail(`"${key}" appears ${times} times`);
for (const [key, times] of count(expected)) if (times > 1) fail(`source key "${key}" comes from ${times} sources`);
const placedSorted = [...new Set(placed)].sort((a, b) => a.localeCompare(b));
const expectedSorted = [...new Set(expected)].sort((a, b) => a.localeCompare(b));
for (const key of expectedSorted) if (!placedSorted.includes(key)) fail(`"${key}" is not placed`);
for (const key of placedSorted) if (!expectedSorted.includes(key)) fail(`"${key}" is not a source key`);

for (const row of inRows) {
  const found = named.get(row["鍵"]);
  if (!found) fail(`"${row["鍵"]}" is listed as named by a row, but no row names it`);
  else if (!found.includes(row["行の鍵"])) fail(`"${row["鍵"]}" points to ${row["行の鍵"]}, which does not name it (${found.join(", ")} do)`);
}
const inRowKeys = new Set(inRows.map((row) => row["鍵"]));
for (const [method, found] of named) if (!inRowKeys.has(method)) fail(`"${method}" is named by ${found.join(", ")} and belongs in "1 の行に出るメソッド"`);

const stagesAfter = laterStages();
const namesTheScopeOf = (stage, text) => stage in STAGE_SCOPES && STAGE_SCOPES[stage].some((word) => text.includes(word));
for (const row of [...later, ...unneeded, ...notices]) if ((row["理由"] ?? "") === "") fail(`"${row["鍵"]}" has no reason`);
for (const row of later) {
  const reason = row["理由"] ?? "";
  for (const stage of (row["段"] ?? "").split("・")) {
    if (!stagesAfter.has(stage)) fail(`"${row["鍵"]}" goes to "${stage}", which is not a stage after ${STAGE}`);
    else if (!namesTheScopeOf(stage, reason)) fail(`"${row["鍵"]}" goes to ${stage} without naming its scope (${(STAGE_SCOPES[stage] ?? ["no known scope"]).join("・")})`);
  }
}

const copiedNames = new Set(copied.map((row) => row["Rust のテスト名"]));
for (const row of unneeded) {
  const reason = row["理由"] ?? "";
  if (!UNNEEDED_KINDS.some((kind) => reason.startsWith(kind))) fail(`"${row["鍵"]}" is unneeded for a reason that does not start with ${UNNEEDED_KINDS.join(" / ")}`);
  if (!reason.startsWith(OWNER_PRINT_AREA_DECISION)) continue;
  const kept = [...reason.matchAll(/`([a-z0-9_]+)`/g)].map((match) => match[1]);
  if (kept.length === 0) fail(`"${row["鍵"]}" does not name the rust test that keeps its checks that do not depend on the paper choice`);
  for (const name of kept) if (!copiedNames.has(name)) fail(`"${row["鍵"]}" keeps its other checks in "${name}", which is not a copied rust test`);
}

for (const row of notices) {
  const goesTo = row["行き先"] ?? "";
  const reason = row["理由"] ?? "";
  if (goesTo === STAGE) {
    if (!OWN_SCOPE.some((word) => reason.includes(word))) fail(`notice "${row["鍵"]}" stays in ${STAGE} without naming what it holds (${OWN_SCOPE.join("・")})`);
  } else if (!stagesAfter.has(goesTo) || !namesTheScopeOf(goesTo, reason)) {
    fail(`notice "${row["鍵"]}" goes to "${goesTo}", which is neither ${STAGE} nor a later stage named with its scope`);
  }
}

for (const row of done) {
  const key = row["鍵"];
  const upstreamRow = keyLine(row["上流の行"]);
  if (!upstreamRow || upstreamRow.text === "") {
    fail(`"${key}" points to a missing upstream line ${row["上流の行"]}`);
    continue;
  }
  if ((row["Rust のテスト名"] ?? "") === "") fail(`"${key}" names no rust test`);
  else if (!upstreamRow.text.includes(row["Rust のテスト名"])) fail(`${row["上流の行"]} does not name the rust test ${row["Rust のテスト名"]}`);
}

const git = (...args) => execFileSync("git", args, { cwd: root, encoding: "utf8", maxBuffer: 1 << 28 });
const starts = git("log", "--grep", START, "--format=%H").trim().split("\n").filter((line) => line !== "");
const start = starts.at(-1) ?? "";
if (start === "") fail(`no commit starts ${STAGE}`);
const changedSpecs = new Set(start === "" ? [] : git("diff", "--name-only", `${start}^..HEAD`, "--", "web/tests").split("\n").filter((line) => line !== ""));

for (const [name, times] of count(flows.map((row) => row["Playwright のテスト名"]))) if (times > 1) fail(`flow "${name}" appears ${times} times`);
for (const row of flows) {
  const file = row["spec のファイル"];
  const title = row["Playwright のテスト名"];
  if (!changedSpecs.has(file)) fail(`flow "${title}" lives in ${file}, which this stage did not add or change`);
  else if (!read(resolve(root, file)).includes(`"${title}"`)) fail(`flow "${title}" is not in ${file}`);
}

function rustBody(file, name) {
  const lines = read(resolve(root, file)).split("\n");
  const at = lines.findIndex((line) => new RegExp(`\\bfn ${name}\\(`).test(line));
  if (at < 0) return null;
  const end = lines.findIndex((line, index) => index > at && line === "}");
  return { from: at + 1, to: end < 0 ? lines.length : end + 1, text: lines.slice(at, end < 0 ? undefined : end + 1).join("\n") };
}
function changedLines(file) {
  if (start === "") return [];
  const hunks = git("diff", "-U0", `${start}^..HEAD`, "--", file).split("\n").filter((line) => line.startsWith("@@"));
  return hunks.flatMap((hunk) => {
    const match = hunk.match(/\+(\d+)(?:,(\d+))?/);
    const first = Number(match[1]);
    const length = match[2] === undefined ? 1 : Number(match[2]);
    return Array.from({ length }, (_, offset) => first + offset);
  });
}
function checkCopiedTest(name, file, label) {
  const body = rustBody(file, name);
  if (!body) {
    fail(`rust test "${name}" of ${label} is not in ${file}`);
    return;
  }
  if (!changedLines(file).some((line) => line >= body.from && line <= body.to)) fail(`rust test "${name}" was not added or changed by this stage`);
  if (body.text.includes(REAL_MAPS)) fail(`rust test "${name}" reads real maps (${REAL_MAPS}), so it compares nothing on CI`);
}
for (const row of copied) checkCopiedTest(row["Rust のテスト名"], row["ファイル"], row["鍵"]);

const otherDestination = (text) => text.match(/^(\S+) の (\w+)$/);
for (const row of others) {
  const key = row["鍵"];
  if (!isSwiftTest(key)) fail(`other method "${key}" is not a func test of e1a0687`);
  if (methods.includes(key)) fail(`other method "${key}" belongs to an assigned file`);
  if (sentKeys.has(key)) fail(`other method "${key}" already has a destination in ${fixed.sent}`);
  if (rows.some((found) => mentions(found.text, key.split(".").pop()))) fail(`other method "${key}" is named by a row of input 1`);
  if ((row["理由"] ?? "") === "") fail(`other method "${key}" has no reason`);
  if (!DESTINATIONS.includes(row["振り分け"] ?? "")) fail(`other method "${key}" goes to "${row["振り分け"]}", not one of ${DESTINATIONS.join("・")}`);
  if (row["振り分け"] === "書き写した") {
    const target = otherDestination(row["行き先"] ?? "");
    if (!target) fail(`other method "${key}" is copied but its destination "${row["行き先"]}" is not "<file> の <rust test>"`);
    else {
      checkCopiedTest(target[2], target[1], key);
      copiedNames.add(target[2]);
    }
  }
}

const testName = (line) => line.replace(/: test$/, "").split("::").pop();
const rustNames = new Set([...copiedNames, ...done.map((row) => row["Rust のテスト名"])].filter((name) => (name ?? "") !== ""));
const listed = new Set(read(options.listed).split("\n").filter((line) => line.endsWith(": test")).map(testName));
for (const name of rustNames) if (!listed.has(name)) fail(`rust test "${name}" is not listed`);
const ignored = new Set(read(options.ignored).split("\n").filter((line) => line.endsWith(": test")).map(testName));
for (const name of rustNames) if (ignored.has(name)) fail(`rust test "${name}" is ignored`);

function skipsAt(commit) {
  const found = [];
  const files = git("ls-tree", "--name-only", commit, "web/tests/").split("\n").filter((path) => path.endsWith(".spec.ts"));
  for (const path of files) {
    const lines = git("show", `${commit}:${path}`).split("\n");
    const tests = [];
    lines.forEach((line, index) => {
      const match = line.match(/^(\s*)test\(\s*(["'`])(.+?)\2\s*,/);
      if (match) {
        const indent = match[1];
        const end = lines.findIndex((other, at) => at > index && other.startsWith(`${indent}});`));
        tests.push({ title: match[3], from: index, to: end < 0 ? lines.length : end });
      }
    });
    const file = basename(path);
    lines.forEach((line, index) => {
      if (!/\btest\.(skip|fixme)\(/.test(line)) return;
      const inside = tests.filter((test) => index > test.from && index < test.to);
      for (const test of inside.length > 0 ? inside : tests) found.push(`${file} ${test.title}`);
    });
  }
  return [...new Set(found)].sort((a, b) => a.localeCompare(b));
}
const startOfStage = startCommit() || (start === "" ? "" : `${start}^`);
if (startOfStage === "") fail(`${STAGE} has no start commit in ${fixed.progress} and no commit starts it`);
const before = new Set(startOfStage === "" ? [] : skipsAt(startOfStage));
writeFileSync(options["webkit-skips-before"], `${[...before].join("\n")}\n`);

const results = resultsOf(JSON.parse(read(options.results) || "{}"));
for (const row of flows) {
  const file = row["spec のファイル"];
  const title = row["Playwright のテスト名"];
  for (const browser of ["chromium", "webkit"]) {
    const runs = results.filter((result) => result.project === browser && result.title === title && `web/tests/${result.file}` === file);
    if (runs.length === 0 || runs.some((result) => result.status !== "passed")) fail(`flow "${title}" did not pass on ${browser} (${runs.map((result) => result.status).join(",") || "not run"})`);
  }
}
for (const [file, title] of FIX_FLOWS) {
  if (!flows.some((row) => row["spec のファイル"] === file && row["Playwright のテスト名"] === title)) fail(`W5a-2-fix flow "${title}" of ${file} is not in the list`);
  for (const browser of ["chromium", "webkit"]) {
    const runs = results.filter((result) => result.project === browser && result.title === title && `web/tests/${result.file}` === file);
    if (runs.length === 0 || runs.some((result) => result.status !== "passed")) fail(`W5a-2-fix flow "${title}" did not pass on ${browser} (${runs.map((result) => result.status).join(",") || "not run"})`);
  }
}
const skipped = new Set(results.filter((result) => result.project === "webkit" && result.status === "skipped").map((result) => `${basename(result.file)} ${result.title}`));
for (const title of skipped) if (!before.has(title)) fail(`webkit newly skips "${title}"`);
console.log(`webkit skipped: ${skipped.size} (may skip at ${startOfStage}: ${before.size})`);

console.log(`input: rows sent by W5a-1 ${rows.length}, methods ${methods.length} = ${expected.length} keys (${named.size} methods named by a row)`);
console.log(
  `placed: ${placed.length} (copied ${copied.length}, flows ${flows.length} rows, done upstream ${done.length}, later ${later.length}, unneeded ${unneeded.length}, named by a row ${inRows.length}, notices ${notices.length}); other files ${others.length}`,
);
if (failures.length > 0) {
  for (const message of failures) console.error(message);
  process.exit(1);
}
console.log(`${basename(fileURLToPath(import.meta.url), ".mjs")}: ok`);
