import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { basename, dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { cells, count, headerAbove, mentions, resultsOf, rowsOf, sections } from "./testPortTables.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");

const defaults = {
  previous: "docs/test-port/W4b-1.md",
  doc: "docs/test-port/W4b-2.md",
  swift: "tmp/swift/c066669/Tests/OmstrAppTests",
  ux4: "tmp/swift/ddcd252/Tests/OmstrAppTests",
  listed: "",
  ignored: "",
  results: "",
  "webkit-skips-before": "",
};

function readOptions(argv) {
  const options = Object.fromEntries(Object.entries(defaults).map(([name, path]) => [name, path === "" ? "" : resolve(root, path)]));
  for (let i = 0; i < argv.length; i += 2) {
    const name = argv[i].replace(/^--/, "");
    if (!(name in defaults) || argv[i + 1] === undefined) throw new Error(`unknown or incomplete flag: ${argv[i]}`);
    options[name] = resolve(process.cwd(), argv[i + 1]);
  }
  return options;
}

const options = readOptions(process.argv.slice(2));
const failures = [];
const fail = (message) => failures.push(message);

const STAGE = "W4b-2";
const LATER_STAGES = new Set(["W4c", "W4d"]);
const ASSIGNED_FILES = ["LegHandleUITests", "LegTraceUITests", "StageThreeBendUITests", "CustomObjectUITests"];
const EXPECTED_COUNTS = { previous: 83, assigned: 41, ux4: 9 };
const UX4_METHODS = [
  "LegHandleUITests.testTheCurveToolDoesNotReshapeThroughHandles",
  "LegTraceUITests.testACurveDragFromTheLineReleasedAwayFromItNeitherBendsNorRetracesAndKeepsTheTrace",
  "LegTraceUITests.testATinySectionChangesNothingAndSaysSo",
  "LegTraceUITests.testATraceFromACircleReleasedOnTheLineSaysWhereToStartAndKeepsTheTrace",
  "LegTraceUITests.testDraggingAPlusAddsABendWithTheSelectTool",
  "LegTraceUITests.testRetracingASectionFromTheLineChangesOnlyThatPartAndUndoesInOneStep",
  "LegTraceUITests.testTheBandSaysWhenOtherCoursesUseTheTracedPairAndTheCardDoesNot",
  "LegTraceUITests.testTheCurveToolShowsNoGripsOnTheLegItRetraces",
  "LegTraceUITests.testTheTraceCardRebuildsOnlyTheRetracedSection",
];
const WHOLE_W4D_STAGE_THREE = ["StageThreeBendUITests.testOutsideACorridorTheCardSaysTheLegChangesShape"];
const STAGE_THREE = "StageThreeBendUITests.";
const LEFT_FOR_W4D = /^残り: .+は W4d$/;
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

function lineOf(key) {
  const match = key.match(/^(docs\/test-port\/[^:]+):(\d+)$/);
  if (!match) return "";
  const path = resolve(root, match[1]);
  if (!existsSync(path)) return "";
  return readFileSync(path, "utf8").split("\n")[Number(match[2]) - 1] ?? "";
}

const methodsIn = (text) => [...text.matchAll(/func (test\w+)\(/g)].map((match) => match[1]);
const swiftMethodsOf = (dir, file) => methodsIn(read(resolve(dir, `${file}.swift`)));

const previousRows = table(sections(read(options.previous)), "後の段")
  .filter((row) => row["段"] === STAGE)
  .map((row) => ({ key: row["鍵"], text: Object.values(row).join(" | ") }));
const assignedMethods = ASSIGNED_FILES.flatMap((file) => swiftMethodsOf(options.swift, file).map((method) => `${file}.${method}`));
const previousKeys = new Set(previousRows.map((row) => row.key));
const inputTwo = assignedMethods.filter((key) => !previousKeys.has(key));

for (const key of UX4_METHODS) {
  const [file, method] = key.split(".");
  if (!swiftMethodsOf(options.ux4, file).includes(method)) fail(`ux4 method ${key} is not in ddcd252`);
  if (swiftMethodsOf(options.swift, file).includes(method)) fail(`ux4 method ${key} is already in c066669`);
}

const actualCounts = { previous: previousRows.length, assigned: inputTwo.length, ux4: UX4_METHODS.length };
for (const [name, expected] of Object.entries(EXPECTED_COUNTS)) if (actualCounts[name] !== expected) fail(`input ${name} has ${actualCounts[name]} keys, expected ${expected}`);

const doc = sections(read(options.doc));
const splitKeys = (text) => (text ?? "").split("、").map((key) => key.trim()).filter((key) => key !== "");
const flows = table(doc, "この段の流れ");
const copied = table(doc, "書き写した");
const done = table(doc, "上流で済み");
const later = table(doc, "後の段");
const unneeded = table(doc, "不要");
const others = table(doc, "ほかのファイルから足したメソッド");

const placed = [
  ...flows.flatMap((row) => splitKeys(row["元の行の鍵"])),
  ...copied.flatMap((row) => splitKeys(row["元の行の鍵"])),
  ...done.map((row) => row["鍵"]),
  ...later.map((row) => row["鍵"]),
  ...unneeded.map((row) => row["鍵"]),
];
const expected = [...previousRows.map((row) => row.key), ...inputTwo, ...UX4_METHODS];
for (const [key, times] of count(placed)) if (times > 1) fail(`"${key}" appears ${times} times`);
for (const [key, times] of count(expected)) if (times > 1) fail(`source key "${key}" comes from ${times} sources`);
const placedSorted = [...new Set(placed)].sort((a, b) => a.localeCompare(b));
const expectedSorted = [...new Set(expected)].sort((a, b) => a.localeCompare(b));
for (const key of expectedSorted) if (!placedSorted.includes(key)) fail(`"${key}" is not placed`);
for (const key of placedSorted) if (!expectedSorted.includes(key)) fail(`"${key}" is not a source key`);

const unneededKeys = new Set(unneeded.map((row) => row["鍵"]));
for (const key of unneededKeys) if (!UX4_METHODS.includes(key)) fail(`"${key}" is unneeded but not one of the ux4 methods`);
for (const row of [...later, ...unneeded]) if ((row["理由"] ?? "") === "") fail(`"${row["鍵"]}" has no reason`);
for (const row of later) {
  if (!LATER_STAGES.has(row["段"])) fail(`"${row["鍵"]}" goes to "${row["段"]}", but only W4c and W4d come after this stage`);
  if (row["鍵"].startsWith(STAGE_THREE) && !WHOLE_W4D_STAGE_THREE.includes(row["鍵"])) fail(`"${row["鍵"]}" sends a stage three method to a later stage without being allowed whole`);
}
for (const key of WHOLE_W4D_STAGE_THREE) if (!later.some((row) => row["鍵"] === key && row["段"] === "W4d")) fail(`"${key}" is allowed whole to W4d but is not there`);
for (const row of flows) {
  const left = row["残り"] ?? "";
  if (left !== "" && !LEFT_FOR_W4D.test(left)) fail(`flow "${row["Playwright のテスト名"]}" leaves "${left}", which does not say what W4d takes`);
}

for (const row of done) {
  const line = lineOf(row["上流の行"]);
  if (line === "") {
    fail(`"${row["鍵"]}" points to a missing upstream line ${row["上流の行"]}`);
    continue;
  }
  const method = row["鍵"].split(".").pop();
  if (row["鍵"].includes(".") && !mentions(line, method)) fail(`${row["上流の行"]} does not name ${method}`);
  const path = row["上流の行"].replace(/:\d+$/, "");
  const lines = readFileSync(resolve(root, path), "utf8").split("\n");
  const header = headerAbove(lines, Number(row["上流の行"].split(":").pop()) - 1);
  const column = header?.findIndex((title) => ["扱い", "行き先", "引き取る段"].includes(title)) ?? -1;
  const destination = column >= 0 ? cells(line)[column] ?? "" : line;
  if (destination.includes("W4")) fail(`${row["上流の行"]} still sends part of ${row["鍵"]} to W4`);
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

const otherMethods = new Map();
for (const row of others) {
  const [file, method] = row["鍵"].split(".");
  if (!otherMethods.has(file)) otherMethods.set(file, swiftMethodsOf(options.swift, file));
  if (!otherMethods.get(file).includes(method)) fail(`other method "${row["鍵"]}" is not a func test of c066669`);
  if (ASSIGNED_FILES.includes(file)) fail(`other method "${row["鍵"]}" belongs to an assigned file`);
  if ((row["理由"] ?? "") === "") fail(`other method "${row["鍵"]}" has no reason`);
}

const git = (...args) => execFileSync("git", args, { cwd: root, encoding: "utf8" });
const start = git("log", "--grep", "^Start W4b-2", "-1", "--format=%H").trim();
if (start === "") fail("no commit starts W4b-2");
const changedSpecs = new Set(start === "" ? [] : git("diff", "--name-only", `${start}..HEAD`, "--", "web/tests").split("\n").filter((line) => line !== ""));
const addedRustLines = start === "" ? [] : git("diff", `${start}..HEAD`, "--", "core").split("\n").filter((line) => line.startsWith("+"));

for (const [name, times] of count(flows.map((row) => row["Playwright のテスト名"]))) if (times > 1) fail(`flow "${name}" appears ${times} times`);
for (const row of flows) {
  const file = row["spec のファイル"];
  const title = row["Playwright のテスト名"];
  if (!changedSpecs.has(file)) fail(`flow "${title}" lives in ${file}, which this stage did not add or change`);
  else if (!read(resolve(root, file)).includes(`"${title}"`)) fail(`flow "${title}" is not in ${file}`);
}
for (const row of copied) {
  const name = row["Rust のテスト名"];
  if (!addedRustLines.some((line) => new RegExp(`\\bfn ${name}\\(`).test(line))) fail(`rust test "${name}" was not added by this stage`);
}

const testName = (line) => line.replace(/: test$/, "").split("::").pop();
const rustNames = new Set(copied.map((row) => row["Rust のテスト名"]));
if (options.listed !== "") {
  const listed = new Set(read(options.listed).split("\n").filter((line) => line.endsWith(": test")).map(testName));
  for (const name of rustNames) if (!listed.has(name)) fail(`rust test "${name}" is not listed`);
}
if (options.ignored !== "") {
  const ignored = new Set(read(options.ignored).split("\n").filter((line) => line.endsWith(": test")).map(testName));
  for (const name of rustNames) if (ignored.has(name)) fail(`rust test "${name}" is ignored`);
}

if (options.results !== "") {
  const results = resultsOf(JSON.parse(read(options.results) || "{}"));
  for (const row of flows) {
    const file = row["spec のファイル"];
    const title = row["Playwright のテスト名"];
    for (const browser of ["chromium", "webkit"]) {
      const runs = results.filter((result) => result.project === browser && result.title === title && `web/tests/${result.file}` === file);
      if (runs.length === 0 || runs.some((result) => result.status !== "passed")) fail(`flow "${title}" did not pass on ${browser} (${runs.map((result) => result.status).join(",") || "not run"})`);
    }
  }
  if (options["webkit-skips-before"] !== "") {
    const skipped = new Set(results.filter((result) => result.project === "webkit" && result.status === "skipped").map((result) => result.title));
    const before = new Set(read(options["webkit-skips-before"]).split("\n").filter((line) => line !== ""));
    for (const title of skipped) if (!before.has(title)) fail(`webkit newly skips "${title}"`);
    for (const title of before) if (!skipped.has(title)) fail(`webkit no longer skips "${title}"`);
    console.log(`webkit skipped: ${skipped.size} (before ${before.size})`);
  }
}

console.log(`input: ${previousRows.length} rows of W4b-1, ${inputTwo.length} methods of the four files, ${UX4_METHODS.length} ux4 methods = ${expected.length} keys`);
console.log(`placed: ${placed.length} (flows ${flows.length} rows, copied ${copied.length}, done upstream ${done.length}, later ${later.length}, unneeded ${unneeded.length}); other files ${others.length}`);
if (failures.length > 0) {
  for (const message of failures) console.error(message);
  process.exit(1);
}
console.log(`${basename(fileURLToPath(import.meta.url), ".mjs")}: ok`);
