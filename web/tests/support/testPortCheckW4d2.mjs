import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { cells, count, headerAbove, isSeparator, mentions, resultsOf, rowsOf, sections } from "./testPortTables.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");

const fixed = {
  "w4d-1": "docs/test-port/W4d-1.md",
  doc: "docs/test-port/W4d-2.md",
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

const STAGE = "W4d-2";
const START = "^Start W4d-2";
const UI_TESTS = "OmstrAppTests";
const ASSIGNED_FILES = ["SheetStateTests", "PaperViewTests", "MapWindowTests", "PrintAreaWindowTests", "SplitUITests", "SplitWindowUITests", "PrintPaperTests"];
const TAKEN_BY_WC2 = [
  "MapWindowTests.testTheMapShowsOnlyWindowsOfTheTopBarCourseWithTheirTags",
  "MapWindowTests.testWindowMarksAnswerOnlyTheSelectTool",
  "MapWindowTests.testTheWindowTagWinsOverACourseControlUnderIt",
  "MapWindowTests.testThreeOverlappingTagsOfOneSheetBecomeOneAndTheSelectedTagStandsApart",
  "MapWindowTests.testTwoOverlappingTagsStackInsteadOfMerging",
  "SplitUITests.testTheCanvasTagMergesSplitsAtOnePlaceAndOpensTheCardOfTheYoungestRange",
];
const MAY_BE_DONE_UPSTREAM = [
  "docs/test-port/W3d.md:229",
  "docs/test-port/W3d.md:231",
  "docs/test-port/W3d.md:232",
  "docs/test-port/W3d.md:235",
  "docs/test-port/W3d.md:236",
  "docs/test-port/W3d.md:274",
  "SheetStateTests.testTheSheetsPageShowsTheSheetsEvenWithoutACourse",
  "SheetStateTests.testARowOpensTheSheetOnPaperAndLeavingThePageClosesItAndDropsTheWindow",
  "SheetStateTests.testPaperOpensTheFirstSheetWhenNoneWasOpenedAndIsRefusedWithoutSheets",
  "SheetStateTests.testMapKeepsThePageAndTheSelectedWindow",
  "SheetStateTests.testSelectingAWindowSwitchesTheCourseAndChangingTheCourseDropsTheWindow",
  "SheetStateTests.testChangingTheSelectedWindowsCourseMovesTheTopCourseAlongAndUndoBringsItBack",
  "SheetStateTests.testReturningToOutputBringsBackTheSheetViewAndWindowUnlessTheCourseChanged",
  "SheetStateTests.testDeletingTheOpenSheetClosesItAndUndoReopensItOnPaper",
  "SheetStateTests.testUndoingAddSheetClosesTheSheetItOpened",
  "SheetStateTests.testUndoingADeleteOutsideOutputStaysInTheStageAndOpensTheSheetOnReturn",
  "SheetStateTests.testAddingAWindowNeedsAPlainCourseAndSelectsTheNewWindow",
  "SheetStateTests.testTheToolIsRememberedPerViewAndFallsBackToSelectWhereItsDockLacksIt",
  "SheetStateTests.testRowsAndTheCourseWindowsLineNameThePaperWindowsAndThisCourse",
  "SheetStateTests.testSheetNoticesAreCountedInTheTopBarAndListedBeforeWarningsAndLeadToPaper",
  "SheetStateTests.testWithoutNoticesTheTopBarShowsOnlyWarnings",
  "SheetStateTests.testFindingsKeepTheSheetOnPaperWithItsWindowAndNeitherStageNorTool",
  "SheetStateTests.testLeavingFindingsForAnotherStagePutsTheCanvasBackOnTheMap",
];
const PRINT_PAPER = "PrintPaperTests";
const PRINT_PAPER_PDF_PART = "PrintPaperTests.testTheScreenTheWhiteThePdfAndTheOcadSettingPrintTheSameArea";
const OWNER_PRINT_AREA_DECISION = "持ち主の決定（印刷範囲は用紙の枠を動かすだけ）";
const UNNEEDED_KINDS = ["ux4", "実地図", "Swift だけの仕組み", OWNER_PRINT_AREA_DECISION];
const STAGE_SCOPES = {
  W5a: ["PDF", ".ocd", "紙の絵", "書き出", "descriptionTableArea", "DescriptionSheet"],
  W5b: ["PDF", ".ocd", "紙の絵", "書き出", "descriptionTableArea", "DescriptionSheet"],
  WX: ["652292d"],
};
const EXPECTED_COUNTS = { later: 111, flowsLeft: 5, upstream: 0, methods: 71 };
const DESTINATION_HEADERS = new Set(["扱い", "行き先", "引き取る段"]);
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

const progressRows = () => rowsOf(read(options.progress).split("\n"));
function laterStages() {
  const names = progressRows().map((row) => row["段"]);
  const at = names.indexOf(STAGE);
  if (at < 0) fail(`${STAGE} is not in the stage list of ${fixed.progress}`);
  return new Set(names.slice(at + 1));
}
const startCommit = () => progressRows().find((found) => found["段"] === STAGE)?.["起こしたときのコミット"] ?? "";

const rowText = (row) => Object.values(row).join(" | ");
const w4d1 = sections(read(options["w4d-1"]));
const laterRows = table(w4d1, "後の段")
  .filter((row) => row["段"] === STAGE)
  .map((row) => ({ key: row["鍵"], text: rowText(row) }));

function flowsLeftToThisStage() {
  const lines = read(options["w4d-1"]).split("\n");
  const found = [];
  let section = "";
  lines.forEach((line, index) => {
    const heading = line.match(/^## (.+)$/);
    if (heading) section = heading[1].trim();
    if (section !== "この段の流れ" || !line.startsWith("|") || isSeparator(line)) return;
    const header = headerAbove(lines, index);
    const column = header?.indexOf("残り") ?? -1;
    if (column >= 0 && (cells(line)[column] ?? "").includes(STAGE)) found.push({ key: `docs/test-port/W4d-1.md:${index + 1}`, text: line });
  });
  return found;
}

function upstreamLines(portedDir) {
  const own = new Set([basename(fixed["w4d-1"]), basename(fixed.doc)]);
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

const flowsLeft = flowsLeftToThisStage();
const rowKeys = new Set([...laterRows, ...flowsLeft].map((row) => row.key));
const upstream = upstreamLines(options.ported).filter((hit) => !rowKeys.has(hit.key));
const rows = [...laterRows, ...flowsLeft, ...upstream];
const methods = ASSIGNED_FILES.flatMap((file) => swiftUiMethodsOf(file).map((method) => `${file}.${method}`)).filter((method) => !TAKEN_BY_WC2.includes(method));

const actualCounts = { later: laterRows.length, flowsLeft: flowsLeft.length, upstream: upstream.length, methods: methods.length };
for (const [name, expected] of Object.entries(EXPECTED_COUNTS)) if (actualCounts[name] !== expected) fail(`input ${name} has ${actualCounts[name]} keys, expected ${expected}`);
for (const key of TAKEN_BY_WC2) if (!isSwiftTest(key)) fail(`"${key}" is not a func test of e1a0687`);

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
  ...copied.map((row) => row["鍵"]),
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
const namesTheScopeOf = (stage, text) => !(stage in STAGE_SCOPES) || STAGE_SCOPES[stage].some((word) => text.includes(word));
const leftOver = (text) => {
  const match = (text ?? "").match(/^残り: (.+)は ([^ ]+)$/);
  return match ? { what: match[1], stages: match[2].split("・") } : null;
};
for (const row of [...later, ...unneeded]) if ((row["理由"] ?? "") === "") fail(`"${row["鍵"]}" has no reason`);
for (const row of later) {
  const reason = row["理由"] ?? "";
  if (!stagesAfter.has(row["段"])) fail(`"${row["鍵"]}" goes to "${row["段"]}", which is not a stage after ${STAGE}`);
  if (!namesTheScopeOf(row["段"], reason)) fail(`"${row["鍵"]}" goes to ${row["段"]} without naming its scope (${STAGE_SCOPES[row["段"]].join("・")})`);
}
for (const row of unneeded) if (!UNNEEDED_KINDS.some((kind) => (row["理由"] ?? "").startsWith(kind))) fail(`"${row["鍵"]}" is unneeded for a reason that does not start with ${UNNEEDED_KINDS.join(" / ")}`);
const checkLeftOver = (text, name) => {
  if ((text ?? "") === "") return;
  const left = leftOver(text);
  if (!left || left.stages.some((stage) => !stagesAfter.has(stage))) fail(`${name} leaves "${text}", which does not name a later stage`);
  else for (const stage of left.stages) if (!namesTheScopeOf(stage, left.what)) fail(`${name} leaves part to ${stage} without naming its scope (${STAGE_SCOPES[stage].join("・")})`);
};
for (const row of flows) checkLeftOver(row["残り"], `flow "${row["Playwright のテスト名"]}"`);

const printPaperMethods = methods.filter((method) => method.startsWith(`${PRINT_PAPER}.`));
const laterKeys = new Set(later.map((row) => row["鍵"]));
const unneededKeys = new Set(unneeded.filter((row) => !(row["理由"] ?? "").startsWith(OWNER_PRINT_AREA_DECISION)).map((row) => row["鍵"]));
const goesLater = (method) => {
  const row = inRows.find((found) => found["鍵"] === method);
  return laterKeys.has(method) || unneededKeys.has(method) || (row !== undefined && (laterKeys.has(row["行の鍵"]) || unneededKeys.has(row["行の鍵"])));
};
for (const method of printPaperMethods) if (goesLater(method)) fail(`"${method}" may not leave this stage: only the PDF and .ocd part of ${PRINT_PAPER_PDF_PART} goes to W5a, through the 残り of its flow, and only the owner's print area decision makes one unneeded`);
const pdfFlow = flows.find((row) => splitKeys(row["元の行の鍵"]).includes(PRINT_PAPER_PDF_PART));
if (!pdfFlow) fail(`${PRINT_PAPER_PDF_PART} has no flow for its screen part`);
else if (!(leftOver(pdfFlow["残り"])?.stages ?? []).includes("W5a")) fail(`the flow of ${PRINT_PAPER_PDF_PART} does not leave its PDF and .ocd part to W5a`);

const flowNames = new Set(flows.map((row) => row["Playwright のテスト名"]));
const leftToFlow = (text) => (text ?? "").match(/^残り: (.+)は (\w+) が見る$/);
for (const row of done) {
  const key = row["鍵"];
  if (!MAY_BE_DONE_UPSTREAM.includes(key)) fail(`"${key}" is done upstream, but only the listed keys may be`);
  const upstreamRow = keyLine(row["上流の行"]);
  if (!upstreamRow || upstreamRow.text === "") {
    fail(`"${key}" points to a missing upstream line ${row["上流の行"]}`);
    continue;
  }
  const method = isLineKey(key) ? cells(keyLine(key)?.text ?? "")[1] ?? "" : key.split(".").pop();
  if (method === "" || !mentions(upstreamRow.text, method)) fail(`${row["上流の行"]} does not name ${method || "the method"} of ${key}`);
  if ((row["Rust のテスト名"] ?? "") === "") fail(`"${key}" names no rust test`);
  else if (!upstreamRow.text.includes(row["Rust のテスト名"])) fail(`${row["上流の行"]} does not name the rust test ${row["Rust のテスト名"]}`);
  if (upstreamRow.text.includes("W4d")) {
    const left = leftToFlow(row["残り"]);
    if (!left) fail(`${row["上流の行"]} leaves part of ${key} to W4d, so its 残り must name the flow that sees it`);
    else if (!flowNames.has(left[2])) fail(`"${key}" leaves part to ${left[2]}, which is not a flow of this stage`);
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
  return { from: at + 1, to: end < 0 ? lines.length : end + 1, text: lines.slice(at, end < 0 ? undefined : end + 1).join("\n") };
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
const rustNames = new Set([...copied, ...done].map((row) => row["Rust のテスト名"]).filter((name) => (name ?? "") !== ""));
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

const sentToW5a = (file) => methods.filter((method) => method.startsWith(`${file}.`)).map((method) => {
  const row = inRows.find((found) => found["鍵"] === method);
  const laterRow = later.find((found) => found["鍵"] === method || found["鍵"] === row?.["行の鍵"]);
  const flow = flows.find((found) => splitKeys(found["元の行の鍵"]).some((key) => key === method || key === row?.["行の鍵"]));
  const whole = laterRow?.["段"] === "W5a";
  const part = (leftOver(flow?.["残り"])?.stages ?? []).includes("W5a");
  return whole ? `${method.split(".")[1]} (whole)` : part ? `${method.split(".")[1]} (part)` : null;
}).filter((entry) => entry !== null);
for (const file of [PRINT_PAPER, "PaperViewTests"]) console.log(`${file} sent to W5a: ${sentToW5a(file).length} [${sentToW5a(file).join(", ")}]`);
console.log(`input: W4d-1 later ${laterRows.length}, W4d-1 flows ${flowsLeft.length}, upstream ${upstream.length}, methods ${methods.length} = ${expected.length} keys (${named.size} methods named by a row)`);
console.log(`placed: ${placed.length} (flows ${flows.length} rows, copied ${copied.length}, done upstream ${done.length}, later ${later.length}, unneeded ${unneeded.length}, named by a row ${inRows.length}); other files ${others.length}`);
if (failures.length > 0) {
  for (const message of failures) console.error(message);
  process.exit(1);
}
console.log(`${basename(fileURLToPath(import.meta.url), ".mjs")}: ok`);
