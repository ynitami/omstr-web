import { existsSync, readdirSync, readFileSync } from "node:fs";
import { basename, dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");

const defaults = {
  ported: "docs/test-port",
  doc: "docs/test-port/W4b-1.md",
  swift: "tmp/swift/c066669/Tests/OmstrAppTests",
  listed: "",
  ignored: "",
  results: "",
  "webkit-skips": "",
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
const STAGE = "W4b";
const LATER_STAGES = new Set(["W4b-2", "W4c", "W4d", "W5a", "W5b", "WM", "WX", "W6"]);
const DESTINATION_HEADERS = new Set(["扱い", "行き先", "引き取る段"]);
const ASSIGNED_FILES = [
  "EscapeEntryTests",
  "PageFormUITests",
  "MapCardTests",
  "CardCodeEditingTests",
  "ControlListPanelTests",
  "DescriptionFieldTests",
  "DescriptionPickerWindowTests",
  "SelectionGroupUITests",
  "SelfTestPressRulesTests",
];

const cells = (line) => line.trim().replace(/^\|/, "").replace(/\|$/, "").split("|").map((cell) => cell.trim());
const isSeparator = (line) => /^\|\s*:?-{3,}/.test(line ?? "");

function read(path) {
  if (!existsSync(path)) {
    fail(`missing input: ${path}`);
    return "";
  }
  return readFileSync(path, "utf8");
}

function sections(markdown) {
  const found = {};
  let current = null;
  for (const line of markdown.split("\n")) {
    const heading = line.match(/^## (.+)$/);
    if (heading) {
      current = heading[1].trim();
      found[current] = [];
    } else if (current) {
      found[current].push(line);
    }
  }
  return found;
}

function tableOf(lines, name) {
  if (!lines) {
    fail(`missing section "## ${name}"`);
    return [];
  }
  const rows = lines.filter((line) => line.startsWith("|"));
  if (rows.length < 2) return [];
  const header = cells(rows[0]);
  return rows.slice(2).map((line) => Object.fromEntries(cells(line).map((cell, index) => [header[index], cell])));
}

const table = (all, name) => tableOf(all[name], name);

function headerAbove(lines, index) {
  for (let at = index; at > 0; at -= 1) {
    if (isSeparator(lines[at])) return cells(lines[at - 1]);
    if (!lines[at].startsWith("|")) return null;
  }
  return null;
}

export function upstreamW4bLines(portedDir, destinationHeaders = DESTINATION_HEADERS) {
  const own = new Set(["W4a-1.md", "W4a-2.md", "W4b-1.md"]);
  const hits = [];
  for (const file of readdirSync(portedDir).filter((name) => name.endsWith(".md") && !own.has(name)).sort()) {
    const lines = readFileSync(resolve(portedDir, file), "utf8").split("\n");
    lines.forEach((line, index) => {
      if (!line.includes(STAGE)) return;
      const key = `docs/test-port/${file}:${index + 1}`;
      const header = line.startsWith("|") && !isSeparator(line) ? headerAbove(lines, index) : null;
      const column = header?.findIndex((title) => destinationHeaders.has(title)) ?? -1;
      const destination = column >= 0 ? cells(line)[column] ?? "" : null;
      hits.push({ key, text: line, taken: destination !== null && destination.includes(STAGE) });
    });
  }
  return hits;
}

function w4a1Rows(markdown) {
  const all = sections(markdown);
  return [
    ...table(all, "メソッドの振り分け").filter((row) => row["引き取る段"] === STAGE).map((row) => ({ key: `${row["組"]}.${row["メソッド"]}`, text: Object.values(row).join(" | ") })),
    ...table(all, "ほかの段のメソッド").filter((row) => row["引き取る段"] === STAGE).map((row) => ({ key: `${row["組"]}.${row["メソッド"]}`, text: Object.values(row).join(" | ") })),
    ...table(all, "上流の一覧の行").filter((row) => row["行き先"] === STAGE).map((row) => ({ key: row["鍵"], text: Object.values(row).join(" | ") })),
    ...table(all, "ux の行").filter((row) => row["行き先"] === STAGE).map((row) => ({ key: row["鍵"], text: Object.values(row).join(" | ") })),
    ...table(all, "メニューとキーの対応表").filter((row) => row["Web 版の置き場"] === STAGE).map((row) => ({ key: `メニュー:${row["項目"]}`, text: Object.values(row).join(" | ") })),
    ...table(all, "移さなかった関数と行き先").filter((row) => row["行き先"] === STAGE).map((row) => ({ key: `関数:${row["Swift のファイル"]}:${row["関数・型"]}`, text: Object.values(row).join(" | ") })),
  ];
}

function w4a2Rows(markdown) {
  return table(sections(markdown), "後の段")
    .filter((row) => row["段"] === STAGE)
    .map((row) => ({ key: row["鍵"], text: Object.values(row).join(" | ") }));
}

function lineOf(key) {
  const match = key.match(/^(docs\/test-port\/[^:]+):(\d+)$/);
  if (!match) return "";
  const path = resolve(root, match[1]);
  if (!existsSync(path)) return "";
  return readFileSync(path, "utf8").split("\n")[Number(match[2]) - 1] ?? "";
}

const snake = (method) =>
  method
    .replace(/^test/, "")
    .replace(/([a-z0-9])([A-Z])/g, "$1_$2")
    .replace(/([A-Z])([A-Z][a-z])/g, "$1_$2")
    .toLowerCase();
const mentions = (text, method) => text.includes(method) || text.includes(snake(method));

const swiftMethodsOf = (file) => [...read(resolve(options.swift, `${file}.swift`)).matchAll(/func (test\w+)\(/g)].map((match) => match[1]);

const w4a1 = w4a1Rows(read(resolve(options.ported, "W4a-1.md")));
const w4a2 = w4a2Rows(read(resolve(options.ported, "W4a-2.md")));
const upstreamHits = upstreamW4bLines(options.ported);
const upstreamTaken = upstreamHits.filter((hit) => hit.taken).map((hit) => ({ key: hit.key, text: hit.text }));
const inputOne = [...w4a1, ...w4a2, ...upstreamTaken];
const rowText = (row) => `${row.text} ${lineOf(row.key)}`;

const assignedMethods = ASSIGNED_FILES.flatMap((file) => swiftMethodsOf(file).map((method) => `${file}.${method}`));
const omstrAppMethods = swiftMethodsOf("OmstrAppTests");
const inputOneKeys = new Set(inputOne.map((row) => row.key));
const pointedOmstrApp = omstrAppMethods.filter((method) => inputOne.some((row) => mentions(rowText(row), method))).map((method) => `OmstrAppTests.${method}`);
const inputTwo = [...assignedMethods, ...pointedOmstrApp].filter((key) => !inputOneKeys.has(key));
const coveringRow = (key) => {
  const method = key.split(".").pop();
  return inputOne.find((row) => mentions(rowText(row), method));
};

const doc = sections(read(options.doc));
const splitKeys = (text) => (text ?? "").split("、").map((key) => key.trim()).filter((key) => key !== "" && !/^確かめの \d+$/.test(key));
const flows = table(doc, "この段の流れ");
const copied = table(doc, "書き写した");
const done = table(doc, "上流で済み");
const later = table(doc, "後の段");
const unneeded = table(doc, "不要");
const assigned = table(doc, "割り当てたメソッド");
const inRows = table(doc, "1 の行に出るメソッド");
const takenListed = table(doc, "上流の一覧から取り込んだ行");
const excludedListed = table(doc, "上流の一覧から除いた行");

const placed = [
  ...flows.flatMap((row) => splitKeys(row["元の行の鍵"])),
  ...copied.flatMap((row) => splitKeys(row["元の行の鍵"])),
  ...done.map((row) => row["鍵"]),
  ...later.map((row) => row["鍵"]),
  ...unneeded.map((row) => row["鍵"]),
  ...assigned.map((row) => row["鍵"]),
  ...inRows.map((row) => row["鍵"]),
];

const count = (list) => list.reduce((counts, key) => counts.set(key, (counts.get(key) ?? 0) + 1), new Map());
for (const [key, times] of count(placed)) if (times > 1) fail(`"${key}" appears ${times} times`);
const expected = [...inputOne.map((row) => row.key), ...inputTwo];
for (const [key, times] of count(expected)) if (times > 1) fail(`source key "${key}" comes from ${times} sources`);
const placedSet = new Set(placed);
const expectedSet = new Set(expected);
for (const key of expectedSet) if (!placedSet.has(key)) fail(`"${key}" is not placed`);
for (const key of placedSet) if (!expectedSet.has(key)) fail(`"${key}" is not a source row`);

for (const row of later) if (!LATER_STAGES.has(row["段"])) fail(`"${row["鍵"]}" goes to an unknown stage "${row["段"]}"`);
for (const row of [...later, ...unneeded]) if ((row["理由"] ?? "") === "") fail(`"${row["鍵"]}" has no reason`);

for (const row of inRows) {
  const covering = inputOne.find((candidate) => candidate.key === row["行の鍵"]);
  if (!covering) fail(`"${row["鍵"]}" points to "${row["行の鍵"]}", which is not a row of input 1`);
  else if (!mentions(rowText(covering), row["鍵"].split(".").pop())) fail(`"${row["行の鍵"]}" does not name ${row["鍵"]}`);
}
for (const key of inputTwo) {
  const covering = coveringRow(key);
  const listedIn = inRows.some((row) => row["鍵"] === key);
  if (covering && !listedIn && !inputOneKeys.has(key)) fail(`"${key}" is named by "${covering.key}" and belongs in "1 の行に出るメソッド"`);
  if (!covering && listedIn) fail(`"${key}" is not named by any row of input 1`);
}

const ROUTES = new Set(["この段の流れ", "書き写した", "上流で済み", "後の段", "不要"]);
for (const row of assigned) {
  if (!ROUTES.has(row["振り分け"])) fail(`"${row["鍵"]}" has an unknown route "${row["振り分け"]}"`);
}

for (const row of done) {
  const line = lineOf(row["上流の行"]);
  if (line === "") {
    fail(`"${row["鍵"]}" points to a missing upstream line ${row["上流の行"]}`);
    continue;
  }
  const method = row["鍵"].includes(".") ? row["鍵"].split(".").pop() : row["鍵"];
  if (row["鍵"].includes(".") && !mentions(line, method)) fail(`${row["上流の行"]} does not name ${method}`);
  const path = row["上流の行"].replace(/:\d+$/, "");
  const lines = readFileSync(resolve(root, path), "utf8").split("\n");
  const index = Number(row["上流の行"].split(":").pop()) - 1;
  const header = headerAbove(lines, index);
  const column = header?.findIndex((title) => DESTINATION_HEADERS.has(title)) ?? -1;
  const destination = column >= 0 ? cells(line)[column] ?? "" : line;
  if (destination.includes("W4")) fail(`${row["上流の行"]} still sends part of ${row["鍵"]} to W4`);
}

const listedTaken = new Set(takenListed.map((row) => row["鍵"]));
const listedExcluded = new Set(excludedListed.map((row) => row["鍵"]));
for (const row of excludedListed) if ((row["理由"] ?? "") === "") fail(`excluded "${row["鍵"]}" has no reason`);
for (const hit of upstreamHits) {
  const times = Number(listedTaken.has(hit.key)) + Number(listedExcluded.has(hit.key));
  if (times !== 1) fail(`upstream line ${hit.key} is listed ${times} times`);
  if (hit.taken && !listedTaken.has(hit.key)) fail(`upstream line ${hit.key} is taken by the rule but listed as excluded`);
  if (!hit.taken && listedTaken.has(hit.key)) fail(`upstream line ${hit.key} is excluded by the rule but listed as taken`);
}
const hitKeys = new Set(upstreamHits.map((hit) => hit.key));
for (const key of [...listedTaken, ...listedExcluded]) if (!hitKeys.has(key)) fail(`listed upstream line ${key} does not mention ${STAGE}`);

const rustNames = [...copied.map((row) => row["Rust のテスト名"]), ...assigned.filter((row) => row["振り分け"] === "書き写した").map((row) => row["名前"])];
const flowNames = [...flows.map((row) => row["Playwright のテスト名"]), ...assigned.filter((row) => row["振り分け"] === "この段の流れ").map((row) => row["名前"])];
for (const [name, times] of count(flows.map((row) => row["Playwright のテスト名"]))) if (times > 1) fail(`flow "${name}" appears ${times} times`);

const testName = (line) => line.replace(/: test$/, "").split("::").pop();
if (options.listed !== "") {
  const listed = new Set(read(options.listed).split("\n").filter((line) => line.endsWith(": test")).map(testName));
  for (const name of new Set(rustNames)) if (!listed.has(name)) fail(`rust test "${name}" is not listed`);
}
if (options.ignored !== "") {
  const ignored = new Set(read(options.ignored).split("\n").filter((line) => line.endsWith(": test")).map(testName));
  for (const name of new Set(rustNames)) if (ignored.has(name)) fail(`rust test "${name}" is ignored`);
}

function resultsOf(report) {
  const found = [];
  const walk = (suite, titles) => {
    for (const child of suite.suites ?? []) walk(child, [...titles, child.title]);
    for (const spec of suite.specs ?? []) {
      for (const test of spec.tests ?? []) {
        for (const result of test.results ?? []) found.push({ title: spec.title, project: test.projectName, status: result.status });
      }
    }
  };
  for (const suite of report.suites ?? []) walk(suite, [suite.title]);
  return found;
}

if (options.results !== "") {
  const results = resultsOf(JSON.parse(read(options.results) || "{}"));
  for (const name of new Set(flowNames)) {
    for (const browser of ["chromium", "webkit"]) {
      const runs = results.filter((result) => result.project === browser && result.title === name);
      if (runs.length === 0 || runs.some((result) => result.status !== "passed")) fail(`flow "${name}" did not pass on ${browser} (${runs.map((result) => result.status).join(",") || "not run"})`);
    }
  }
  if (options["webkit-skips"] !== "") {
    const skipped = [...new Set(results.filter((result) => result.project === "webkit" && result.status === "skipped").map((result) => result.title))].sort((a, b) => a.localeCompare(b));
    const before = new Set(read(options["webkit-skips-before"]).split("\n").filter((line) => line !== ""));
    for (const title of skipped) if (!before.has(title)) fail(`webkit newly skips "${title}"`);
    console.log(`webkit skipped: ${skipped.length} (before ${before.size})`);
  }
}

console.log(`input 1: W4a-1 ${w4a1.length}, W4a-2 ${w4a2.length}, upstream ${upstreamTaken.length} (of ${upstreamHits.length} lines naming ${STAGE})`);
console.log(`input 2: ${assignedMethods.length} methods of the nine files, ${pointedOmstrApp.length} of OmstrAppTests named by input 1, ${inputTwo.length} outside input 1's keys`);
console.log(
  `placed: ${placed.length} (flows ${flows.length} rows, copied ${copied.length}, done upstream ${done.length}, later ${later.length}, unneeded ${unneeded.length}, assigned ${assigned.length}, named by a row ${inRows.length})`,
);
if (failures.length > 0) {
  for (const message of failures) console.error(message);
  process.exit(1);
}
console.log(`${basename(fileURLToPath(import.meta.url), ".mjs")}: ok`);
