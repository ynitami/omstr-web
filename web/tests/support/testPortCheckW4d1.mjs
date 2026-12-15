import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { cells, count, headerAbove, isSeparator, mentions, resultsOf, rowsOf, sections } from "./testPortTables.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");

const fixed = {
  "w4a-1": "docs/test-port/W4a-1.md",
  "w4a-2": "docs/test-port/W4a-2.md",
  "w4b-1": "docs/test-port/W4b-1.md",
  "w4b-2": "docs/test-port/W4b-2.md",
  "w4c": "docs/test-port/W4c.md",
  doc: "docs/test-port/W4d-1.md",
  ported: "docs/test-port",
  progress: "docs/progress.md",
  swift: "tmp/swift/e1a0687/Tests",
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

const EXTRACT = "W4d";
const STAGE = "W4d-1";
const START = "^Start W4d-1";
const UI_TESTS = "OmstrAppTests";
const ASSIGNED_FILES = [
  "MaskEditingUITests",
  "MaskListKeysUITests",
  "MaskShiftClickUITests",
  "MaskSectionCardTests",
  "MaskWordingTests",
  "MaskUndoTests",
  "WhiteAndSpecialPagesTests",
  "MapSymbolsPanelTests",
  "SymbolHidingCanvasTests",
  "NorthLineOmissionUITests",
  "WholeMapInCirclesUITests",
  "MapScaleTests",
];
const CARRIED = [
  "WholeMapInCirclesRulesTests.testWhichCodesStayHiddenInsideTheCircles",
  "WholeMapInCirclesAreaTests.testOffMakesNoArea",
  "WholeMapInCirclesAreaTests.testTheAreaIsTheInsideOfTheStartControlAndFinishUpToTheLine",
  "WholeMapInCirclesAreaTests.testTheAreaIncludesTheInsideOfAMapExchangeCircle",
  "WholeMapInCirclesAreaTests.testTheWhiteIsTakenOutOfTheArea",
  "WholeMapInCirclesFormatTests.testTheFrozenVersionNineSampleOpensWithEveryCourseHidingInsideCirclesToo",
  "WholeMapInCirclesFormatTests.testTheVersionNineToTenMigrationWritesFalseIntoEveryCourse",
  "WholeMapInCirclesFormatTests.testEveryCourseWritesTheSettingEvenWhenItIsOff",
  "SymbolSizeFormatTests.testTheFrozenVersionTenSampleOpensWithEveryCourseAtFullSymbolSize",
  "SymbolSizeFormatTests.testTheVersionTenToElevenMigrationWritesOneHundredIntoEveryCourse",
  "CourseSymbolCatalogTests.testSprintScalesPrintTheControlCircleAtSixMillimetres",
  "CourseSymbolCatalogTests.testTheControlFootprintIsSeventyFiveMetresForForestScalesAndShrinksForSprintScales",
  "CourseSymbolCatalogTests.testTheSymbolSizePercentScalesEverySymbolOnTopOfTheScaleFactor",
  "MaskGenerationTests.testNewSectionsAndKeepClearStartAtTheControlFootprintOfTheCourseScale",
  "MaskGenerationTests.testLengthsScaledLikeCourseSymbolsFollowTheCourseSymbolSizePercent",
  "CourseLayoutTests.testTheCourseSymbolSizePercentShrinksTheDrawnCircle",
  "EventEditingTests.testTheSymbolSizePercentIsRefusedOutsideFiftyToTwoHundred",
  "ProjectFormatTests.testTheFirstRoundSubjectProjectsStillOpen",
  "ProjectFormatTests.testVersionIsAtTheTopLevelAndKeysAreSorted",
  "ProjectFormatTests.testOlderVersionsAreUpgradedStepByStep",
  "ProjectFormatTests.testMissingMigrationAndNewerVersionsAreRefused",
];
const LEFT_FOR_WX = ["MaskGenerationTests.testNewSectionsAndKeepClearStartAtTheControlFootprintOfTheCourseScale"];
const LATER_HALF = "W4d-2";
const LATER_HALF_PAGES = ["シート", "窓", "分割範囲", "印刷範囲", "定義表", "紙", "磁北線のシートの知らせ", "紙の凡例"];
const EXPECTED_COUNTS = { w4a1: 97, w4a2: 2, w4b1: 0, w4b2: 1, w4c: 3, upstream: 137, methods: 70, carried: 21 };
const DESTINATION_HEADERS = new Set(["扱い", "行き先", "引き取る段"]);
const W4_FILES = ["W4a-1.md", "W4a-2.md", "W4b-1.md", "W4b-2.md", "W4c.md"];
const DONE_IN_W4 = [
  "docs/test-port/W2b-1.md:138",
  "docs/test-port/W2b-2.md:143",
  "docs/test-port/W3a-1.md:197",
  "docs/test-port/W2b-1.md:147",
  "docs/test-port/W2b-2.md:153",
];
const MANY_KEYS = 4;
const REAL_MAPS = "environment_paths";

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
const isLineKey = (key) => /^docs\/test-port\/[^:]+:\d+$/.test(key);

const methodsIn = (text) => [...text.matchAll(/func (test\w+)\(/g)].map((match) => match[1]);
const swiftFiles = (dir) =>
  readdirSync(dir, { withFileTypes: true }).flatMap((entry) => (entry.isDirectory() ? swiftFiles(resolve(dir, entry.name)) : entry.name.endsWith(".swift") ? [resolve(dir, entry.name)] : []));
const swiftUiMethodsOf = (file) => methodsIn(read(resolve(options.swift, UI_TESTS, `${file}.swift`)));
const swiftClasses = new Map();
for (const path of existsSync(options.swift) ? swiftFiles(options.swift) : []) {
  const parts = readFileSync(path, "utf8").split(/^(?=.*\bclass \w+\s*:\s*XCTestCase)/m);
  for (const part of parts) {
    const name = part.match(/\bclass (\w+)\s*:\s*XCTestCase/)?.[1];
    if (name) swiftClasses.set(name, [...(swiftClasses.get(name) ?? []), ...methodsIn(part)]);
  }
  const file = basename(path, ".swift");
  swiftClasses.set(file, [...new Set([...(swiftClasses.get(file) ?? []), ...methodsIn(readFileSync(path, "utf8"))])]);
}
const isSwiftTest = (key) => {
  const [group, method] = key.split(".");
  return (swiftClasses.get(group) ?? []).includes(method);
};

const stageNames = () => rowsOf(read(options.progress).split("\n")).map((row) => row["段"]);
function laterStages() {
  const names = stageNames();
  const at = names.indexOf(STAGE);
  if (at < 0) fail(`${STAGE} is not in the stage list of ${fixed.progress}`);
  return new Set(names.slice(at + 1));
}
function startCommit() {
  const row = rowsOf(read(options.progress).split("\n")).find((found) => found["段"] === STAGE);
  return row?.["起こしたときのコミット"] ?? "";
}

const rowText = (row) => Object.values(row).join(" | ");
function w4a1Rows() {
  const all = sections(read(options["w4a-1"]));
  const pick = (name, column, key) => table(all, name).filter((row) => row[column] === EXTRACT).map((row) => ({ key: key(row), text: rowText(row) }));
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
    .filter((row) => row["段"] === EXTRACT)
    .map((row) => ({ key: row["鍵"], text: rowText(row) }));

function upstreamLines(portedDir) {
  const own = new Set([...W4_FILES, basename(fixed.doc)]);
  const hits = [];
  for (const file of readdirSync(portedDir).filter((name) => name.endsWith(".md") && !own.has(name)).sort()) {
    const lines = readFileSync(resolve(portedDir, file), "utf8").split("\n");
    lines.forEach((line, index) => {
      if (!line.includes(EXTRACT)) return;
      const header = line.startsWith("|") && !isSeparator(line) ? headerAbove(lines, index) : null;
      const taken = header !== null && header.some((title, column) => DESTINATION_HEADERS.has(title) && (cells(line)[column] ?? "").includes(EXTRACT));
      if (taken) hits.push({ key: `docs/test-port/${file}:${index + 1}`, text: line });
    });
  }
  return hits;
}

const w4a1 = w4a1Rows();
const w4a2 = laterRowsOf(options["w4a-2"]);
const w4b1 = laterRowsOf(options["w4b-1"]);
const w4b2 = laterRowsOf(options["w4b-2"]);
const w4c = laterRowsOf(options["w4c"]);
const rowKeys = new Set([...w4a1, ...w4a2, ...w4b1, ...w4b2, ...w4c].map((row) => row.key));
const upstream = upstreamLines(options.ported).filter((hit) => !rowKeys.has(hit.key));
const rows = [...w4a1, ...w4a2, ...w4b1, ...w4b2, ...w4c, ...upstream];
const methods = ASSIGNED_FILES.flatMap((file) => swiftUiMethodsOf(file).map((method) => `${file}.${method}`));

const actualCounts = { w4a1: w4a1.length, w4a2: w4a2.length, w4b1: w4b1.length, w4b2: w4b2.length, w4c: w4c.length, upstream: upstream.length, methods: methods.length, carried: CARRIED.length };
for (const [name, expected] of Object.entries(EXPECTED_COUNTS)) if (actualCounts[name] !== expected) fail(`input ${name} has ${actualCounts[name]} keys, expected ${expected}`);
for (const key of CARRIED) if (!isSwiftTest(key)) fail(`carried "${key}" is not a func test of e1a0687`);

const textOfRow = (row) => `${row.text} ${keyLine(row.key)?.text ?? ""}`;
const rowsNaming = (method) => rows.filter((row) => mentions(textOfRow(row), method.split(".").pop())).map((row) => row.key);
const named = new Map(methods.map((method) => [method, rowsNaming(method)]).filter(([, found]) => found.length > 0));

const doc = sections(read(options.doc));
const splitKeys = (text) => (text ?? "").split("、").map((key) => key.trim()).filter((key) => key !== "");
const flows = table(doc, "この段の流れ");
const carried = table(doc, "持ち込みのテスト");
const done = table(doc, "上流で済み");
const later = table(doc, "後の段");
const unneeded = table(doc, "不要");
const inRows = table(doc, "1 の行に出るメソッド");
const others = table(doc, "ほかのファイルから足したメソッド");
const copied = carried.filter((row) => row["振り分け"] === "書き写した");

const placed = [
  ...flows.flatMap((row) => splitKeys(row["元の行の鍵"])),
  ...carried.map((row) => row["鍵"]),
  ...done.map((row) => row["鍵"]),
  ...later.map((row) => row["鍵"]),
  ...unneeded.map((row) => row["鍵"]),
  ...inRows.map((row) => row["鍵"]),
];
const expected = [...rows.map((row) => row.key), ...methods, ...CARRIED];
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
const namesALaterHalfPage = (text) => LATER_HALF_PAGES.some((page) => text.includes(page));
const leftOver = (text) => {
  const match = (text ?? "").match(/^残り: (.+)は ([^ ]+)$/);
  return match ? { what: match[1], stages: match[2].split("・") } : null;
};
for (const row of [...later, ...unneeded]) if ((row["理由"] ?? "") === "") fail(`"${row["鍵"]}" has no reason`);
for (const row of later) {
  if (!stagesAfter.has(row["段"])) fail(`"${row["鍵"]}" goes to "${row["段"]}", which is not a stage after ${STAGE}`);
  if (row["段"] === LATER_HALF && !namesALaterHalfPage(row["理由"] ?? "")) fail(`"${row["鍵"]}" goes to ${LATER_HALF} without naming one of its pages (${LATER_HALF_PAGES.join("・")})`);
}
const checkLeftOver = (text, name, keys) => {
  if ((text ?? "") === "") return;
  const left = leftOver(text);
  if (!left || left.stages.some((stage) => !stagesAfter.has(stage))) fail(`${name} leaves "${text}", which does not name a later stage`);
  else {
    if (left.stages.includes(LATER_HALF) && !namesALaterHalfPage(left.what)) fail(`${name} leaves part to ${LATER_HALF} without naming one of its pages`);
    if (left.stages.includes("WX") && !keys.every((key) => LEFT_FOR_WX.includes(key))) fail(`${name} leaves part to WX, but only ${LEFT_FOR_WX.join(", ")} may`);
  }
};
for (const row of flows) checkLeftOver(row["残り"], `flow "${row["Playwright のテスト名"]}"`, splitKeys(row["元の行の鍵"]));
for (const row of carried) checkLeftOver(row["残り"], `carried "${row["鍵"]}"`, [row["鍵"]]);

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
  const method = isLineKey(key) ? null : key.split(".").pop();
  if (W4_FILES.includes(upstreamRow.file)) {
    if (!DONE_IN_W4.includes(key)) fail(`"${key}" is done in ${upstreamRow.file}, but only the listed keys may be`);
    const header = headerAbove(upstreamRow.lines, upstreamRow.index);
    if (!header || !FLOW_SECTIONS.has(sectionAt(upstreamRow.lines, upstreamRow.index)) || !header.includes("元の行の鍵")) {
      fail(`${row["上流の行"]} is not a flow row of ${upstreamRow.file}`);
      continue;
    }
    const flow = Object.fromEntries(cells(upstreamRow.text).map((cell, index) => [header[index], cell]));
    const sources = splitKeys(flow["元の行の鍵"]);
    if (!sources.some((source) => source === key || (method !== null && (source.endsWith(`.${method}`) || mentions(keyLine(source)?.text ?? "", method))))) fail(`${row["上流の行"]} does not carry ${key}`);
    const spec = resolve(root, flow["spec のファイル"] ?? "");
    if (!existsSync(spec) || !readFileSync(spec, "utf8").includes(`"${flow["Playwright のテスト名"]}"`)) fail(`${row["上流の行"]} names "${flow["Playwright のテスト名"]}", which is not in ${flow["spec のファイル"]}`);
  } else {
    if (method !== null && !mentions(upstreamRow.text, method)) fail(`${row["上流の行"]} does not name ${method}`);
    if (method === null) {
      const group = cells(keyLine(key)?.text ?? "")[0]?.split(/[（ ]/)[0] ?? "";
      if (group === "" || !upstreamRow.text.includes(group)) fail(`${row["上流の行"]} does not name ${group || "the group"} of ${key}`);
    }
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

for (const row of carried) {
  const how = row["振り分け"];
  if (!["書き写した", "上流で済み", "不要"].includes(how)) fail(`carried "${row["鍵"]}" has an unknown destination "${how}"`);
  if (how !== "不要" && (row["Rust のテスト名"] ?? "") === "") fail(`carried "${row["鍵"]}" names no rust test`);
  if (how === "不要" && (row["理由"] ?? "") === "") fail(`carried "${row["鍵"]}" has no reason`);
}

for (const row of others) {
  if (!isSwiftTest(row["鍵"])) fail(`other method "${row["鍵"]}" is not a func test of e1a0687`);
  if (ASSIGNED_FILES.includes(row["鍵"].split(".")[0])) fail(`other method "${row["鍵"]}" belongs to an assigned file`);
  if ((row["理由"] ?? "") === "") fail(`other method "${row["鍵"]}" has no reason`);
}

const git = (...args) => execFileSync("git", args, { cwd: root, encoding: "utf8", maxBuffer: 1 << 28 });
const starts = git("log", "--grep", START, "--format=%H").trim().split("\n").filter((line) => line !== "");
const start = starts.at(-1) ?? "";
if (start === "") fail(`no commit starts ${STAGE}`);
const changedSpecs = new Set(start === "" ? [] : git("diff", "--name-only", `${start}..HEAD`, "--", "web/tests").split("\n").filter((line) => line !== ""));

for (const [name, times] of count(flows.map((row) => row["Playwright のテスト名"]))) if (times > 1) fail(`flow "${name}" appears ${times} times`);
for (const row of flows) {
  const file = row["spec のファイル"];
  const title = row["Playwright のテスト名"];
  if (!changedSpecs.has(file)) fail(`flow "${title}" lives in ${file}, which this stage did not add or change`);
  else if (!read(resolve(root, file)).includes(`"${title}"`)) fail(`flow "${title}" is not in ${file}`);
  else if (!git("diff", `${start}..HEAD`, "--", file).includes(`"${title}"`)) fail(`flow "${title}" was not added or changed by this stage`);
}

function rustBody(file, name) {
  const lines = read(resolve(root, file)).split("\n");
  const at = lines.findIndex((line) => new RegExp(`\\bfn ${name}\\(`).test(line));
  if (at < 0) return null;
  const end = lines.findIndex((line, index) => index > at && line === "}");
  return { from: at + 1, to: (end < 0 ? lines.length : end + 1), text: lines.slice(at, end < 0 ? undefined : end + 1).join("\n") };
}
function changedLines(file) {
  if (start === "") return [];
  const hunks = git("diff", "-U0", `${start}..HEAD`, "--", file).split("\n").filter((line) => line.startsWith("@@"));
  return hunks.flatMap((hunk) => {
    const match = hunk.match(/\+(\d+)(?:,(\d+))?/);
    const first = Number(match[1]);
    const length = match[2] === undefined ? 1 : Number(match[2]);
    return Array.from({ length }, (_, offset) => first + offset);
  });
}
for (const row of copied) {
  const name = row["Rust のテスト名"];
  const file = row["ファイル"];
  const body = rustBody(file, name);
  if (!body) {
    fail(`rust test "${name}" is not in ${file}`);
    continue;
  }
  if (!changedLines(file).some((line) => line >= body.from && line <= body.to)) fail(`rust test "${name}" was not added or changed by this stage`);
  if (body.text.includes(REAL_MAPS)) fail(`rust test "${name}" reads real maps (${REAL_MAPS}), so it compares nothing on CI`);
}

const testName = (line) => line.replace(/: test$/, "").split("::").pop();
const rustNames = new Set(carried.filter((row) => row["振り分け"] !== "不要").map((row) => row["Rust のテスト名"]));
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
const startOfStage = startCommit();
if (startOfStage === "") fail(`${STAGE} has no start commit in ${fixed.progress}`);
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
const skipped = new Set(results.filter((result) => result.project === "webkit" && result.status === "skipped").map((result) => `${basename(result.file)} ${result.title}`));
for (const title of skipped) if (!before.has(title)) fail(`webkit newly skips "${title}"`);
console.log(`webkit skipped: ${skipped.size} (may skip at ${startOfStage}: ${before.size})`);

const sentToLaterHalf = new Map(ASSIGNED_FILES.map((file) => [file, 0]));
const laterHalfKeys = new Set(later.filter((row) => row["段"] === LATER_HALF).map((row) => row["鍵"]));
for (const method of methods) {
  const row = inRows.find((found) => found["鍵"] === method);
  if (laterHalfKeys.has(method) || (row && laterHalfKeys.has(row["行の鍵"]))) sentToLaterHalf.set(method.split(".")[0], sentToLaterHalf.get(method.split(".")[0]) + 1);
}
console.log(`methods sent to ${LATER_HALF}: ${[...sentToLaterHalf].map(([file, times]) => `${file} ${times}`).join(", ")}`);
console.log(
  `input: W4a-1 ${w4a1.length}, W4a-2 ${w4a2.length}, W4b-1 ${w4b1.length}, W4b-2 ${w4b2.length}, W4c ${w4c.length}, upstream ${upstream.length}, methods ${methods.length}, carried ${CARRIED.length} = ${expected.length} keys (${named.size} methods named by a row)`,
);
console.log(
  `placed: ${placed.length} (flows ${flows.length} rows, carried ${carried.length}, done upstream ${done.length}, later ${later.length}, unneeded ${unneeded.length}, named by a row ${inRows.length}); other files ${others.length}`,
);
if (failures.length > 0) {
  for (const message of failures) console.error(message);
  process.exit(1);
}
console.log(`${basename(fileURLToPath(import.meta.url), ".mjs")}: ok`);
