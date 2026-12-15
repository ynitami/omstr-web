import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { basename, dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { cells, count, headerAbove, isSeparator, mentions, resultsOf, rowsOf, sections } from "./testPortTables.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");

const fixed = {
  "w4a-1": "docs/test-port/W4a-1.md",
  "w4a-2": "docs/test-port/W4a-2.md",
  "w4b-1": "docs/test-port/W4b-1.md",
  "w4b-2": "docs/test-port/W4b-2.md",
  doc: "docs/test-port/W4c.md",
  ported: "docs/test-port",
  progress: "docs/progress.md",
  swift: "tmp/swift/ddcd252/Tests/OmstrAppTests",
};
const required = ["results", "listed", "ignored", "webkit-skips-before"];

function readOptions(argv) {
  const options = Object.fromEntries(Object.entries(fixed).map(([name, path]) => [name, resolve(root, path)]));
  for (let i = 0; i < argv.length; i += 2) {
    const name = argv[i].replace(/^--/, "");
    if (!(name in fixed || required.includes(name)) || argv[i + 1] === undefined) throw new Error(`unknown or incomplete flag: ${argv[i]}`);
    options[name] = resolve(process.cwd(), argv[i + 1]);
  }
  for (const name of required) if (!options[name]) throw new Error(`--${name} is required`);
  return options;
}

const options = readOptions(process.argv.slice(2));
const failures = [];
const fail = (message) => failures.push(message);

const STAGE = "W4c";
const START = "^Start W4c";
const ASSIGNED_FILES = [
  "EveryCourseFindingsTests",
  "FindingMarkerTests",
  "FindingsNavigationTests",
  "ForkEditingUITests",
  "ForkTreeWindowTests",
  "RuleSetNoticeTests",
  "SheetAndClassPagesTests",
];
const EXPECTED_COUNTS = { w4a1: 34, w4b1: 33, w4a2: 0, w4b2: 0, upstream: 6, methods: 33 };
const DESTINATION_HEADERS = new Set(["扱い", "行き先", "引き取る段"]);
const W4_FILES = ["W4a-1.md", "W4a-2.md", "W4b-1.md", "W4b-2.md"];
const DONE_IN_W4 = [
  "EveryCourseFindingsTests.testAnEditReplacesTheListWithTheEditedEvent",
  "EveryCourseFindingsTests.testClosingTheDocumentStopsItsCheckOfEveryCourse",
  "FindingsNavigationTests.testTheTopBarOpensTheFindingsPageInEveryStageWithoutLeavingIt",
  "ForkTreeWindowTests.testTheSettingForControlsOutsideTheCourseLivesOnTheControlsPageOnly",
];
const MANY_KEYS = 4;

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
const swiftMethodsOf = (file) => methodsIn(read(resolve(options.swift, `${file}.swift`)));

function laterStages() {
  const names = rowsOf(read(options.progress).split("\n")).map((row) => row["段"]);
  const at = names.indexOf(STAGE);
  if (at < 0) fail(`${STAGE} is not in the stage list of ${fixed.progress}`);
  return new Set(names.slice(at + 1));
}

const rowText = (row) => Object.values(row).join(" | ");
function w4a1Rows() {
  const all = sections(read(options["w4a-1"]));
  const pick = (name, column, key) => table(all, name).filter((row) => row[column] === STAGE).map((row) => ({ key: key(row), text: rowText(row) }));
  return [
    ...pick("メソッドの振り分け", "引き取る段", (row) => `${row["組"]}.${row["メソッド"]}`),
    ...pick("ほかの段のメソッド", "引き取る段", (row) => `${row["組"]}.${row["メソッド"]}`),
    ...pick("上流の一覧の行", "行き先", (row) => row["鍵"]),
    ...pick("ux の行", "行き先", (row) => row["鍵"]),
    ...pick("メニューとキーの対応表", "Web 版の置き場", (row) => `メニュー:${row["項目"]}`),
    ...pick("移さなかった関数と行き先", "行き先", (row) => `関数:${row["Swift のファイル"]}:${row["関数・型"]}`),
  ];
}

const laterRowsOf = (path) =>
  table(sections(read(path)), "後の段")
    .filter((row) => row["段"] === STAGE)
    .map((row) => ({ key: row["鍵"], text: rowText(row) }));

export function upstreamLines(portedDir) {
  const own = new Set([...W4_FILES, "W4c.md"]);
  const hits = [];
  for (const file of readdirSync(portedDir).filter((name) => name.endsWith(".md") && !own.has(name)).sort()) {
    const lines = readFileSync(resolve(portedDir, file), "utf8").split("\n");
    lines.forEach((line, index) => {
      if (!line.includes(STAGE)) return;
      const header = line.startsWith("|") && !isSeparator(line) ? headerAbove(lines, index) : null;
      const taken = header !== null && header.some((title, column) => DESTINATION_HEADERS.has(title) && (cells(line)[column] ?? "").includes(STAGE));
      if (taken) hits.push({ key: `docs/test-port/${file}:${index + 1}`, text: line });
    });
  }
  return hits;
}

const w4a1 = w4a1Rows();
const w4b1 = laterRowsOf(options["w4b-1"]);
const w4a2 = laterRowsOf(options["w4a-2"]);
const w4b2 = laterRowsOf(options["w4b-2"]);
const rowKeys = new Set([...w4a1, ...w4b1, ...w4a2, ...w4b2].map((row) => row.key));
const upstream = upstreamLines(options.ported).filter((hit) => !rowKeys.has(hit.key));
const rows = [...w4a1, ...w4b1, ...w4a2, ...w4b2, ...upstream];
const methods = ASSIGNED_FILES.flatMap((file) => swiftMethodsOf(file).map((method) => `${file}.${method}`));

const actualCounts = { w4a1: w4a1.length, w4b1: w4b1.length, w4a2: w4a2.length, w4b2: w4b2.length, upstream: upstream.length, methods: methods.length };
for (const [name, expected] of Object.entries(EXPECTED_COUNTS)) if (actualCounts[name] !== expected) fail(`input ${name} has ${actualCounts[name]} keys, expected ${expected}`);

const textOfRow = (row) => `${row.text} ${keyLine(row.key)?.text ?? ""}`;
const rowsNaming = (method) => rows.filter((row) => mentions(textOfRow(row), method.split(".").pop())).map((row) => row.key);
const named = new Map(methods.map((method) => [method, rowsNaming(method)]).filter(([, found]) => found.length > 0));

const doc = sections(read(options.doc));
const splitKeys = (text) => (text ?? "").split("、").map((key) => key.trim()).filter((key) => key !== "");
const flows = table(doc, "この段の流れ");
const copied = table(doc, "書き写した");
const done = table(doc, "上流で済み");
const later = table(doc, "後の段");
const unneeded = table(doc, "不要");
const inRows = table(doc, "1 の行に出るメソッド");
const others = table(doc, "ほかのファイルから足したメソッド");

const placed = [
  ...flows.flatMap((row) => splitKeys(row["元の行の鍵"])),
  ...copied.flatMap((row) => splitKeys(row["元の行の鍵"])),
  ...done.map((row) => row["鍵"]),
  ...later.map((row) => row["鍵"]),
  ...unneeded.map((row) => row["鍵"]),
  ...inRows.map((row) => row["鍵"]),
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
for (const row of [...later, ...unneeded]) if ((row["理由"] ?? "") === "") fail(`"${row["鍵"]}" has no reason`);
for (const row of later) if (!stagesAfter.has(row["段"])) fail(`"${row["鍵"]}" goes to "${row["段"]}", which is not a stage after ${STAGE}`);
for (const row of flows) {
  const left = row["残り"] ?? "";
  if (left === "") continue;
  const match = left.match(/^残り: .+は ([^ ]+)$/);
  const names = match ? match[1].split("・") : [];
  if (names.length === 0 || names.some((name) => !stagesAfter.has(name))) fail(`flow "${row["Playwright のテスト名"]}" leaves "${left}", which does not name a later stage`);
}

const FLOW_SECTIONS = new Set(["この段の流れ", "流れ"]);
const sectionAt = (lines, index) => {
  for (let at = index; at >= 0; at -= 1) {
    const heading = lines[at].match(/^## (.+)$/);
    if (heading) return heading[1].trim();
  }
  return "";
};
for (const row of done) {
  const key = row["鍵"];
  const upstreamRow = keyLine(row["上流の行"]);
  if (!upstreamRow || upstreamRow.text === "") {
    fail(`"${key}" points to a missing upstream line ${row["上流の行"]}`);
    continue;
  }
  const method = key.split(".").pop();
  if (W4_FILES.includes(upstreamRow.file)) {
    if (!DONE_IN_W4.includes(key)) fail(`"${key}" is done in ${upstreamRow.file}, but only the listed methods may be`);
    const header = headerAbove(upstreamRow.lines, upstreamRow.index);
    if (!header || !FLOW_SECTIONS.has(sectionAt(upstreamRow.lines, upstreamRow.index)) || !header.includes("元の行の鍵")) {
      fail(`${row["上流の行"]} is not a flow row of ${upstreamRow.file}`);
      continue;
    }
    const flow = Object.fromEntries(cells(upstreamRow.text).map((cell, index) => [header[index], cell]));
    const sources = splitKeys(flow["元の行の鍵"]);
    if (!sources.some((source) => source === key || source.endsWith(`.${method}`) || mentions(keyLine(source)?.text ?? "", method))) fail(`${row["上流の行"]} does not carry ${key}`);
    const spec = resolve(root, flow["spec のファイル"] ?? "");
    if (!existsSync(spec) || !readFileSync(spec, "utf8").includes(`"${flow["Playwright のテスト名"]}"`)) fail(`${row["上流の行"]} names "${flow["Playwright のテスト名"]}", which is not in ${flow["spec のファイル"]}`);
  } else {
    if (key.includes(".") && !mentions(upstreamRow.text, method)) fail(`${row["上流の行"]} does not name ${method}`);
    const header = headerAbove(upstreamRow.lines, upstreamRow.index);
    const column = header?.findIndex((title) => DESTINATION_HEADERS.has(title)) ?? -1;
    const destination = column >= 0 ? cells(upstreamRow.text)[column] ?? "" : upstreamRow.text;
    if (destination.includes("W4")) fail(`${row["上流の行"]} still sends part of ${key} to W4`);
  }
}

function seesEachKey(row, name) {
  const keys = splitKeys(row["元の行の鍵"]);
  if (keys.length <= MANY_KEYS) return;
  const seen = new Map(
    (row["見る物"] ?? "")
      .split("；")
      .map((part) => part.split(" → ").map((text) => text.trim()))
      .filter((pair) => pair.length === 2 && pair[1] !== ""),
  );
  for (const key of keys) if (!seen.has(key)) fail(`${name} carries ${keys.length} keys but does not say what it sees for "${key}"`);
}
for (const row of flows) seesEachKey(row, `flow "${row["Playwright のテスト名"]}"`);
for (const row of copied) seesEachKey(row, `copied "${row["Rust のテスト名"]}"`);

const allSwift = new Map();
for (const row of others) {
  const [file, method] = row["鍵"].split(".");
  if (!allSwift.has(file)) allSwift.set(file, swiftMethodsOf(file));
  if (!allSwift.get(file).includes(method)) fail(`other method "${row["鍵"]}" is not a func test of ddcd252`);
  if (ASSIGNED_FILES.includes(file)) fail(`other method "${row["鍵"]}" belongs to an assigned file`);
  if ((row["理由"] ?? "") === "") fail(`other method "${row["鍵"]}" has no reason`);
}

const git = (...args) => execFileSync("git", args, { cwd: root, encoding: "utf8" });
const starts = git("log", "--grep", START, "--format=%H").trim().split("\n").filter((line) => line !== "");
const start = starts.at(-1) ?? "";
if (start === "") fail(`no commit starts ${STAGE}`);
const changedSpecs = new Set(start === "" ? [] : git("diff", "--name-only", `${start}..HEAD`, "--", "web/tests").split("\n").filter((line) => line !== ""));
const addedRustLines = start === "" ? [] : git("diff", `${start}..HEAD`, "--", "core").split("\n").filter((line) => line.startsWith("+"));

for (const [name, times] of count(flows.map((row) => row["Playwright のテスト名"]))) if (times > 1) fail(`flow "${name}" appears ${times} times`);
for (const row of flows) {
  const file = row["spec のファイル"];
  const title = row["Playwright のテスト名"];
  if (!changedSpecs.has(file)) fail(`flow "${title}" lives in ${file}, which this stage did not add or change`);
  else if (!read(resolve(root, file)).includes(`"${title}"`)) fail(`flow "${title}" is not in ${file}`);
  else if (!git("diff", `${start}..HEAD`, "--", file).includes(`"${title}"`)) fail(`flow "${title}" was not added or changed by this stage`);
}
for (const row of copied) {
  const name = row["Rust のテスト名"];
  if (!addedRustLines.some((line) => new RegExp(`\\bfn ${name}\\(`).test(line))) fail(`rust test "${name}" was not added by this stage`);
}

const testName = (line) => line.replace(/: test$/, "").split("::").pop();
const rustNames = new Set(copied.map((row) => row["Rust のテスト名"]));
const listed = new Set(read(options.listed).split("\n").filter((line) => line.endsWith(": test")).map(testName));
for (const name of rustNames) if (!listed.has(name)) fail(`rust test "${name}" is not listed`);
const ignored = new Set(read(options.ignored).split("\n").filter((line) => line.endsWith(": test")).map(testName));
for (const name of rustNames) if (ignored.has(name)) fail(`rust test "${name}" is ignored`);

const results = resultsOf(JSON.parse(read(options.results) || "{}"));
for (const row of flows) {
  const file = row["spec のファイル"];
  const title = row["Playwright のテスト名"];
  for (const browser of ["chromium", "webkit"]) {
    const runs = results.filter((result) => result.project === browser && result.title === title && `web/tests/${result.file}` === file);
    if (runs.length === 0 || runs.some((result) => result.status !== "passed")) fail(`flow "${title}" did not pass on ${browser} (${runs.map((result) => result.status).join(",") || "not run"})`);
  }
}
const skipped = new Set(results.filter((result) => result.project === "webkit" && result.status === "skipped").map((result) => `${result.file} ${result.title}`));
const before = new Set(read(options["webkit-skips-before"]).split("\n").filter((line) => line !== ""));
for (const title of skipped) if (!before.has(title)) fail(`webkit newly skips "${title}"`);
console.log(`webkit skipped: ${skipped.size} (before ${before.size})`);

console.log(
  `input: W4a-1 ${w4a1.length}, W4b-1 ${w4b1.length}, W4a-2 ${w4a2.length}, W4b-2 ${w4b2.length}, upstream ${upstream.length}, methods ${methods.length} = ${expected.length} keys (${named.size} methods named by a row)`,
);
console.log(
  `placed: ${placed.length} (flows ${flows.length} rows, copied ${copied.length}, done upstream ${done.length}, later ${later.length}, unneeded ${unneeded.length}, named by a row ${inRows.length}); other files ${others.length}`,
);
if (failures.length > 0) {
  for (const message of failures) console.error(message);
  process.exit(1);
}
console.log(`${basename(fileURLToPath(import.meta.url), ".mjs")}: ok`);
