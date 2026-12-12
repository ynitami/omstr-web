import { execSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
const fromRoot = (path) => resolve(root, path);

const defaults = {
  doc: "docs/test-port/W4a-1.md",
  "ux-rows": "tmp/W4a-1/ux-rows.tsv",
  "ux-tables": "tmp/W4a-1/ux-tables.tsv",
  upstream: "tmp/W4a-1/upstream-w4.txt",
  "methods-target": "tmp/W4a-1/methods-target.tsv",
  "methods-other": "tmp/W4a-1/methods-other.tsv",
  listed: "tmp/W4a-1/listed.txt",
  "listed-playwright": "tmp/W4a-1/listed-playwright.txt",
  swift: "tmp/swift/ddcd252",
};

function readOptions(argv) {
  const options = Object.fromEntries(Object.entries(defaults).map(([name, path]) => [name, fromRoot(path)]));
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

const STAGES = ["W4a-2", "W4b", "W4c", "W4d", "W5a", "W5b", "WM"];
const CLUE_TABLES = {
  ux1: [94, 104, 171, 189, 202, 223, 270, 279, 309, 337, 359, 370, 455, 511, 532, 585, 632, 657, 721, 783, 839, 880, 1079],
  ux2: [16, 72, 86, 114],
  ux3: [22, 40, 67, 90, 103, 121, 137, 182, 213, 225, 235, 248, 274, 374, 488],
};
const clueTableKeys = Object.entries(CLUE_TABLES).flatMap(([report, starts]) => starts.map((start) => `${report}:表${start}`));
const NOTHING_LEFT = /^(なし|無し|—|-)?$/;

function lines(path) {
  if (!existsSync(path)) {
    fail(`missing input: ${path}`);
    return [];
  }
  const all = readFileSync(path, "utf8").split("\n").filter((line) => line.trim() !== "");
  if (all.length === 0) fail(`empty input: ${path}`);
  return all;
}

const cells = (line) => line.trim().replace(/^\|/, "").replace(/\|$/, "").split("|").map((cell) => cell.trim());
const isSeparator = (line) => /^\|\s*:?-/.test(line ?? "");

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

function table(sectionLines, name) {
  if (!sectionLines) {
    fail(`the doc has no section "## ${name}"`);
    return [];
  }
  const tableLines = sectionLines.filter((line) => line.startsWith("|"));
  if (tableLines.length < 2 || !isSeparator(tableLines[1])) {
    fail(`the section "${name}" has no table`);
    return [];
  }
  const header = cells(tableLines[0]);
  const rows = tableLines.slice(2).map((line) => Object.fromEntries(cells(line).map((cell, i) => [header[i], cell])));
  if (rows.length === 0) fail(`the table "${name}" is empty`);
  return rows;
}

function counts(values) {
  const tally = new Map();
  for (const value of values) tally.set(value, (tally.get(value) ?? 0) + 1);
  return tally;
}

function exactlyOnce(expected, actual, what) {
  const tally = counts(actual);
  for (const key of expected) {
    const n = tally.get(key) ?? 0;
    if (n !== 1) fail(`${what}: "${key}" appears ${n} times`);
  }
  const wanted = new Set(expected);
  for (const [key, n] of tally) {
    if (!wanted.has(key)) fail(`${what}: "${key}" is not in the input (${n} times)`);
  }
}

const doc = sections(existsSync(options.doc) ? readFileSync(options.doc, "utf8") : (fail(`missing doc: ${options.doc}`), ""));
const flowRows = table(doc["流れ"], "流れ");
const methodRows = table(doc["メソッドの振り分け"], "メソッドの振り分け");
const otherRows = table(doc["ほかの段のメソッド"], "ほかの段のメソッド");
const upstreamRows = table(doc["上流の一覧の行"], "上流の一覧の行");
const uxRows = table(doc["ux の行"], "ux の行");
const uxExcluded = table(doc["ux の表ごとの除外"], "ux の表ごとの除外");
const menuRows = table(doc["メニューとキーの対応表"], "メニューとキーの対応表");

const methodsTarget = lines(options["methods-target"]);
const methodsOther = lines(options["methods-other"]);
const upstreamLines = lines(options.upstream);
const uxRowLines = lines(options["ux-rows"]);
const uxTableLines = lines(options["ux-tables"]);
const listed = new Set(lines(options.listed).map((line) => line.trim()));
const listedPlaywright = lines(options["listed-playwright"]).map((line) => line.trim());
const flowNames = new Set(flowRows.map((row) => row["流れの名前"]));
if (flowNames.size === 0) fail("the flow table names no flow");

const methodKey = (row) => `${row["組"]}\t${row["メソッド"]}`;
exactlyOnce(methodsTarget, methodRows.map(methodKey), "メソッドの振り分け");
exactlyOnce(methodsOther, otherRows.map(methodKey), "ほかの段のメソッド");
const otherKeys = new Set(otherRows.map(methodKey));
for (const row of methodRows) {
  if (otherKeys.has(methodKey(row))) fail(`${row["メソッド"]} is in both method tables`);
  const kind = row["振り分け"];
  if (!["上流で書き写し済み", "W4a-1 の流れ", "W4a-1 で書き写した", "保留", "不要"].includes(kind)) fail(`${row["メソッド"]}: unknown 振り分け "${kind}"`);
  if (kind === "保留" && !STAGES.includes(row["引き取る段"])) fail(`${row["メソッド"]}: 保留 needs 引き取る段 in ${STAGES.join(" ")}, got "${row["引き取る段"]}"`);
  if (kind === "上流で書き写し済み" && !listed.has(row["テスト名"])) fail(`${row["メソッド"]}: upstream test "${row["テスト名"]}" is not in ${options.listed}`);
  if (kind === "W4a-1 の流れ" && !flowRows.some((flow) => flow["Playwright のテスト名"] === row["テスト名"] && flow["spec のファイル"] === row["ファイル"])) {
    fail(`${row["メソッド"]}: "${row["テスト名"]}" in ${row["ファイル"]} is not a test of the flow table`);
  }
}
for (const row of otherRows) {
  if (!STAGES.includes(row["引き取る段"])) fail(`${row["メソッド"]}: 引き取る段 "${row["引き取る段"]}" is not a later stage`);
}

const upstreamKeys = upstreamLines.map((line) => {
  const match = line.match(/^([^:]+):(\d+):/);
  return match ? `${match[1]}:${match[2]}` : (fail(`upstream line without file:line: ${line}`), line);
});
exactlyOnce(upstreamKeys, upstreamRows.map((row) => row["鍵"]), "上流の一覧の行");

const sourceCache = new Map();
function sourceLines(file) {
  if (!sourceCache.has(file)) sourceCache.set(file, existsSync(fromRoot(file)) ? readFileSync(fromRoot(file), "utf8").split("\n") : null);
  return sourceCache.get(file);
}
function isPlaywrightTest(name) {
  return listedPlaywright.some((line) => line.endsWith(`› ${name}`) || line.includes(`› ${name} `));
}
const upstreamDestinations = new Set([...flowNames, ...STAGES, "上流で済み", "見出し", "不要"]);
for (const row of upstreamRows) {
  const key = row["鍵"];
  const destination = row["行き先"];
  if (!upstreamDestinations.has(destination)) fail(`${key}: unknown 行き先 "${destination}"`);
  const [file, number] = key.split(/:(?=\d+$)/);
  const source = sourceLines(file);
  if (!source) {
    fail(`${key}: cannot read ${file}`);
    continue;
  }
  const line = source[Number(number) - 1] ?? "";
  if (destination === "見出し" && !line.startsWith("#") && !(line.startsWith("|") && isSeparator(source[Number(number)]))) {
    fail(`${key}: 見出し, but the line is neither a # heading nor a table header`);
  }
  if (destination === "上流で済み") {
    const name = row["上流のテスト名"];
    if (!name) fail(`${key}: 上流で済み without an upstream test name`);
    else if (!listed.has(name) && !isPlaywrightTest(name)) fail(`${key}: upstream test "${name}" is in neither listed.txt nor listed-playwright.txt`);
    if (!line.startsWith("|") || isSeparator(source[Number(number)])) {
      fail(`${key}: 上流で済み, but the line is not a table row`);
      continue;
    }
    let start = Number(number) - 1;
    while (start > 0 && source[start - 1].startsWith("|")) start -= 1;
    const header = cells(source[start]);
    const column = header.findIndex((name) => /外した|引き取る|残した/.test(name));
    const left = column >= 0 ? (cells(line)[column] ?? "") : "";
    if (!NOTHING_LEFT.test(left)) fail(`${key}: 上流で済み, but its "${header[column]}" column leaves "${left}"`);
  }
}

const uxTables = uxTableLines.map((line) => line.split("\t")).map(([report, start]) => `${report}:表${start}`);
const rowsByTable = new Map(uxTables.map((key) => [key, []]));
for (const line of uxRowLines) {
  const [report, start, row] = line.split("\t");
  const tableKey = `${report}:表${start}`;
  if (!rowsByTable.has(tableKey)) rowsByTable.set(tableKey, []);
  rowsByTable.get(tableKey).push(`${report}:${row}`);
}
const rowKeys = uxRows.map((row) => row["鍵"]);
const excludedKeys = uxExcluded.map((row) => row["鍵"]);
for (const [key, n] of counts(rowKeys)) if (n > 1) fail(`ux の行: "${key}" appears ${n} times`);
for (const [key, n] of counts(excludedKeys)) if (n > 1) fail(`ux の表ごとの除外: "${key}" appears ${n} times`);
const listedRows = new Set(rowKeys);
const excludedTables = new Set(excludedKeys);
const allRows = new Set();
for (const [tableKey, keys] of rowsByTable) {
  const listedHere = keys.filter((key) => listedRows.has(key));
  if (excludedTables.has(tableKey)) {
    for (const key of listedHere) fail(`${key} is listed although its table ${tableKey} is excluded`);
    const written = uxExcluded.find((row) => row["鍵"] === tableKey)["行の数"];
    if (Number(written) !== keys.length) fail(`${tableKey}: the exclusion says ${written} rows, the input has ${keys.length}`);
  } else if (listedHere.length !== keys.length) {
    fail(`${tableKey}: ${keys.length - listedHere.length} of ${keys.length} rows are neither listed nor excluded with the table (${keys.filter((key) => !listedRows.has(key)).join(" ")})`);
  }
  for (const key of keys) allRows.add(key);
}
for (const key of rowKeys) if (!allRows.has(key)) fail(`ux の行: "${key}" is not a row of ${options["ux-rows"]}`);
for (const key of excludedKeys) if (!rowsByTable.has(key)) fail(`ux の表ごとの除外: "${key}" is not a table of the input`);
for (const key of clueTableKeys) if (excludedTables.has(key)) fail(`${key} is one of the 42 operation and rule tables and must be classified row by row`);
for (const row of uxRows) {
  const destination = row["行き先"];
  if (![...STAGES, "除外"].includes(destination) && !flowNames.has(destination)) fail(`${row["鍵"]}: 行き先 "${destination}" is neither a stage, 除外, nor a flow name`);
  const expectedTable = [...rowsByTable].find(([, keys]) => keys.includes(row["鍵"]))?.[0];
  if (expectedTable && row["表"] !== expectedTable) fail(`${row["鍵"]}: 表 says "${row["表"]}", the input says "${expectedTable}"`);
}

let menuItems = [];
try {
  menuItems = execSync(
    `git -C "$SWIFT_COPY" show ddcd252:Sources/OmstrApp/App/AppDelegate.swift | sed -n '/^enum MainMenu/,$p' | grep -oE 'item\\("[^"]+"' | sed 's/item("//; s/"$//'`,
    { encoding: "utf8", shell: "/bin/bash", env: { ...process.env, SWIFT_COPY: options.swift } },
  ).split("\n").filter(Boolean);
} catch (error) {
  fail(`cannot read the Swift menu: ${error.message.split("\n")[0]}`);
}
if (menuItems.length === 0) fail("the Swift menu yields no items");
exactlyOnce([...menuItems, "段階のメニュー（生成）", "ツールのメニュー（生成）", "ページのメニュー（生成）"], menuRows.map((row) => row["項目"]), "メニューとキーの対応表");

if (failures.length > 0) {
  console.error(`testPortCheck: ${failures.length} failures`);
  for (const message of failures) console.error(`  ${message}`);
  process.exit(1);
}

const report = [
  ["input methods-target", methodsTarget.length],
  ["input methods-other", methodsOther.length],
  ["input upstream", upstreamLines.length],
  ["input ux-rows", uxRowLines.length],
  ["input ux-tables", uxTableLines.length],
  ["input menu items", menuItems.length],
  ["table 流れ", flowRows.length],
  ["table メソッドの振り分け", methodRows.length],
  ["table ほかの段のメソッド", otherRows.length],
  ["table 上流の一覧の行", upstreamRows.length],
  ["table ux の行", uxRows.length],
  ["table ux の表ごとの除外", uxExcluded.length],
  ["ux rows covered by excluded tables", [...rowsByTable].filter(([key]) => excludedTables.has(key)).reduce((sum, [, keys]) => sum + keys.length, 0)],
  ["table メニューとキーの対応表", menuRows.length],
];
for (const [name, n] of report) console.log(`${name}: ${n}`);
console.log("testPortCheck: ok");
