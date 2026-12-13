import { existsSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");

const defaults = {
  source: "docs/test-port/W4a-1.md",
  doc: "docs/test-port/W4a-2.md",
  swift: "tmp/swift/c066669/Tests/OmstrAppTests/SidebarPageTests.swift",
  listed: "",
  "listed-playwright": "",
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
const STAGE = "W4a-2";
const LATER_STAGES = new Set(["W4b", "W4c", "W4d", "W5a", "W5b", "WM", "WX", "W6"]);

const cells = (line) => line.trim().replace(/^\|/, "").replace(/\|$/, "").split("|").map((cell) => cell.trim());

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

function table(all, name) {
  const lines = all[name];
  if (!lines) {
    fail(`missing section "## ${name}"`);
    return [];
  }
  const rows = lines.filter((line) => line.startsWith("|"));
  if (rows.length < 2) {
    fail(`section "${name}" has no table`);
    return [];
  }
  const header = cells(rows[0]);
  return rows.slice(2).map((line) => Object.fromEntries(cells(line).map((cell, index) => [header[index], cell])));
}

function read(path) {
  if (!existsSync(path)) {
    fail(`missing input: ${path}`);
    return "";
  }
  return readFileSync(path, "utf8");
}

const source = sections(read(options.source));
const expected = [
  ...table(source, "メソッドの振り分け").filter((row) => row["引き取る段"] === STAGE).map((row) => `${row["組"]}.${row["メソッド"]}`),
  ...table(source, "ほかの段のメソッド").filter((row) => row["引き取る段"] === STAGE).map((row) => `${row["組"]}.${row["メソッド"]}`),
  ...table(source, "上流の一覧の行").filter((row) => row["行き先"] === STAGE).map((row) => row["鍵"]),
  ...table(source, "ux の行").filter((row) => row["行き先"] === STAGE).map((row) => row["鍵"]),
  ...table(source, "メニューとキーの対応表").filter((row) => row["Web 版の置き場"] === STAGE).map((row) => `メニュー:${row["項目"]}`),
  ...table(source, "移さなかった関数と行き先").filter((row) => row["行き先"] === STAGE).map((row) => `関数:${row["Swift のファイル"]}:${row["関数・型"]}`),
];

const doc = sections(read(options.doc));
const splitKeys = (text) => text.split("、").map((key) => key.trim()).filter((key) => key !== "" && !/^確かめの \d+$/.test(key));
const flows = table(doc, "この段の流れ");
const copied = table(doc, "書き写した");
const later = table(doc, "後の段");
const unneeded = table(doc, "不要");
const assigned = table(doc, "割り当てたメソッド");

const placed = [
  ...flows.flatMap((row) => splitKeys(row["元の行の鍵"])),
  ...copied.flatMap((row) => splitKeys(row["元の行の鍵"])),
  ...later.map((row) => row["鍵"]),
  ...unneeded.map((row) => row["鍵"]),
];

for (const row of later) if (!LATER_STAGES.has(row["段"])) fail(`"${row["鍵"]}" goes to an unknown stage "${row["段"]}"`);

const count = (list) => list.reduce((counts, key) => counts.set(key, (counts.get(key) ?? 0) + 1), new Map());
for (const [key, times] of count(placed)) if (times > 1) fail(`"${key}" appears ${times} times`);
const placedSet = new Set(placed);
const expectedSet = new Set(expected);
for (const key of expectedSet) if (!placedSet.has(key)) fail(`"${key}" is not placed`);
for (const key of placedSet) if (!expectedSet.has(key)) fail(`"${key}" is not a W4a-2 row of the source`);

const swiftMethods = [...read(options.swift).matchAll(/func (test\w+)\(/g)].map((match) => match[1]);
const assignedMethods = assigned.map((row) => row["メソッド"]);
for (const [method, times] of count(assignedMethods)) if (times > 1) fail(`SidebarPageTests.${method} appears ${times} times`);
for (const method of swiftMethods) if (!assignedMethods.includes(method)) fail(`SidebarPageTests.${method} is not assigned`);
for (const method of assignedMethods) if (!swiftMethods.includes(method)) fail(`SidebarPageTests.${method} is not in the Swift file`);
for (const row of assigned) {
  if (row["振り分け"] === "書き写した" && row["Rust のテスト名"] === "") fail(`SidebarPageTests.${row["メソッド"]} has no Rust test`);
  if (row["振り分け"] === "不要" && row["理由"] === "") fail(`SidebarPageTests.${row["メソッド"]} has no reason`);
}

const rustNames = [...copied.map((row) => row["Rust のテスト名"]), ...assigned.filter((row) => row["振り分け"] === "書き写した").map((row) => row["Rust のテスト名"])];
const flowNames = flows.map((row) => row["Playwright のテスト名"]);
for (const [name, times] of count(flowNames)) if (times > 1) fail(`flow "${name}" appears ${times} times`);

if (options.listed !== "") {
  const listed = new Set(read(options.listed).split("\n").map((line) => line.replace(/: test$/, "").split("::").pop()));
  for (const name of new Set(rustNames)) if (!listed.has(name)) fail(`rust test "${name}" is not listed`);
}
if (options["listed-playwright"] !== "") {
  const listed = read(options["listed-playwright"]).split("\n");
  for (const name of flowNames) {
    for (const browser of ["chromium", "webkit"]) {
      if (!listed.some((line) => line.includes(`[${browser}]`) && line.trimEnd().endsWith(`› ${name}`))) fail(`flow "${name}" is not listed for ${browser}`);
    }
  }
}

console.log(`expected rows: ${expected.length}`);
console.log(`placed rows: ${placed.length} (flows ${flows.length}, copied ${copied.length}, later ${later.length}, unneeded ${unneeded.length})`);
console.log(`SidebarPageTests: ${swiftMethods.length} in Swift, ${assignedMethods.length} assigned`);
if (failures.length > 0) {
  for (const message of failures) console.error(message);
  process.exit(1);
}
console.log("testPortCheckW4a2: ok");
