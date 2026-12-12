import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const diagramPath = join(root, "docs/architecture.md");
const webRoot = join(root, "web");
const webSource = join(webRoot, "src");
const generatedBoundary = "pkg";

const crateLayers = [
  ["omstr-path", "omstr-ocad"],
  ["omstr-text"],
  ["omstr-model"],
  ["omstr-rules", "omstr-symbolize", "omstr-underlay"],
  ["omstr-edit", "omstr-track"],
  ["omstr-export"],
  ["omstr-wasm"],
];

const webParts = {
  app: "入口の画面と、Service Worker の登録",
  bench: "描画の速さを測る画面。地図を描く部品の一部もまだここにある",
  canvas: "地図をキャンバスに描く部品",
  canvasCheck: "地図の窓を Swift 版と照らし合わせる画面",
  editor: "コースを編集する画面",
  fonts: "日本語フォントの読み込み",
  heavy: "重い計算を Worker に頼む口",
  pkg: "omstr-wasm から作られる、Rust を呼ぶ境目",
  projects: "プロジェクトの一覧の画面",
  renderCheck: "描画を Swift 版と照らし合わせる画面",
  routes: "画面のアドレス",
  storage: "端末への保存",
  sw: "オフラインで使うための Service Worker",
  vertical: "縦通しの試作の画面",
  workers: "Worker の中で動く重い計算",
};

const knownPageImports = {
  "canvas -> bench": "bench の Camera と描画の部品を canvas へ移すまでの間",
  "editor -> app": "Service Worker の登録を共有の部品へ移すまでの間",
  "projects -> app": "Service Worker の登録を共有の部品へ移すまでの間",
  "renderCheck -> bench": "bench の Camera と描画の部品を canvas へ移すまでの間",
  "vertical -> app": "Service Worker の登録を共有の部品へ移すまでの間",
  "vertical -> bench": "bench の Camera と描画の部品を canvas へ移すまでの間",
};

function crateGraph() {
  const metadata = JSON.parse(
    execFileSync("cargo", ["metadata", "--no-deps", "--format-version", "1", "--locked", "--manifest-path", join(root, "core/Cargo.toml")], {
      encoding: "utf8",
    }),
  );
  const names = new Set(metadata.packages.map((p) => p.name));
  return metadata.packages
    .map((p) => ({
      name: p.name,
      description: p.description ?? "",
      dependencies: [...new Set(p.dependencies.filter((d) => d.kind === null && names.has(d.name)).map((d) => d.name))].sort(),
    }))
    .sort((a, b) => a.name.localeCompare(b.name));
}

function crateProblems(crates) {
  const layerOf = new Map(crateLayers.flatMap((layer, index) => layer.map((name) => [name, index])));
  const problems = [];
  for (const crate of crates) {
    if (crate.description === "") problems.push(`${crate.name} の Cargo.toml に description が無い`);
    if (!layerOf.has(crate.name)) {
      problems.push(`${crate.name} が scripts/architecture.mjs の crateLayers のどの段にも無い`);
      continue;
    }
    for (const dependency of crate.dependencies) {
      if (layerOf.get(dependency) >= layerOf.get(crate.name)) {
        problems.push(`${crate.name} が同じ段か上の段の ${dependency} に頼っている`);
      }
    }
  }
  for (const name of layerOf.keys()) {
    if (!crates.some((crate) => crate.name === name)) problems.push(`crateLayers の ${name} が core/crates に無い`);
  }
  return problems;
}

function sourceFiles(directory) {
  return readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) return entry.name === generatedBoundary ? [] : sourceFiles(path);
    return entry.name.endsWith(".ts") && !entry.name.endsWith(".d.ts") ? [path] : [];
  });
}

function partOf(path) {
  const [first] = relative(webSource, path).split(sep);
  return first.replace(/\.(ts|js)$/, "");
}

const importPatterns = [
  { kind: "import", pattern: /^\s*(?:import|export)\b[^;]*?\bfrom\s*["']([^"']+)["']/gm },
  { kind: "import", pattern: /import\(\s*["']([^"']+)["']\s*\)/g },
  { kind: "worker", pattern: /new\s+(?:Shared)?Worker\(\s*new\s+URL\(\s*["']([^"']+)["']/g },
];

function webGraph() {
  const pages = new Set(
    readdirSync(webRoot)
      .filter((name) => name.endsWith(".html"))
      .flatMap((name) => [...readFileSync(join(webRoot, name), "utf8").matchAll(/src="\/src\/([^/"]+)\//g)].map((match) => match[1])),
  );
  const edges = new Map();
  const parts = new Set();
  for (const file of sourceFiles(webSource)) {
    const from = partOf(file);
    parts.add(from);
    const text = readFileSync(file, "utf8");
    for (const { kind, pattern } of importPatterns) {
      for (const [, specifier] of text.matchAll(pattern)) {
        if (!specifier.startsWith(".")) continue;
        const target = resolve(dirname(file), specifier);
        if (!target.startsWith(webSource + sep)) continue;
        const to = partOf(target);
        if (to === from) continue;
        const key = `${from} -> ${to}`;
        if (kind === "worker" || !edges.has(key)) edges.set(key, { from, to, kind });
      }
    }
  }
  parts.add(generatedBoundary);
  return {
    pages,
    parts: [...parts].sort(),
    edges: [...edges.values()].sort((a, b) => `${a.from} ${a.to}`.localeCompare(`${b.from} ${b.to}`)),
  };
}

function webProblems(web) {
  const problems = [];
  for (const part of web.parts) {
    if (!(part in webParts)) problems.push(`web/src/${part} の役目が scripts/architecture.mjs の webParts に無い`);
  }
  for (const part of Object.keys(webParts)) {
    if (!web.parts.includes(part)) problems.push(`webParts の ${part} が web/src に無い`);
  }
  const pageImports = new Set(web.edges.filter((edge) => web.pages.has(edge.to)).map((edge) => `${edge.from} -> ${edge.to}`));
  for (const edge of pageImports) {
    if (!(edge in knownPageImports)) problems.push(`${edge}: 画面の部品をほかから読み込んでいる`);
  }
  for (const edge of Object.keys(knownPageImports)) {
    if (!pageImports.has(edge)) problems.push(`${edge} はもう無いので、knownPageImports から消す`);
  }
  return problems;
}

const nodeId = (name) => name.replace(/[^A-Za-z0-9]/g, "_");

function reachable(name, crates, seen = new Set()) {
  for (const dependency of crates.find((crate) => crate.name === name)?.dependencies ?? []) {
    if (!seen.has(dependency)) {
      seen.add(dependency);
      reachable(dependency, crates, seen);
    }
  }
  return seen;
}

function directOnly(crate, crates) {
  return crate.dependencies.filter(
    (dependency) => !crate.dependencies.some((other) => other !== dependency && reachable(other, crates).has(dependency)),
  );
}

function crateSection(crates) {
  const lines = ["```mermaid", "flowchart TD"];
  crateLayers.forEach((layer, index) => {
    lines.push(`  subgraph layer${index}[" "]`, "    direction LR");
    for (const name of layer) lines.push(`    ${nodeId(name)}["${name}"]`);
    lines.push("  end");
  });
  for (const crate of crates) {
    for (const dependency of directOnly(crate, crates)) lines.push(`  ${nodeId(crate.name)} --> ${nodeId(dependency)}`);
  }
  lines.push("```", "", "| 部品 | 役目 |", "| --- | --- |");
  for (const layer of [...crateLayers].reverse()) {
    for (const name of layer) lines.push(`| ${name} | ${crates.find((crate) => crate.name === name)?.description ?? ""} |`);
  }
  return lines;
}

function webSection(web) {
  const lines = ["```mermaid", "flowchart TD", '  subgraph pages["画面"]'];
  for (const part of web.parts.filter((part) => web.pages.has(part))) lines.push(`    ${nodeId(part)}["${part}"]`);
  lines.push("  end", '  subgraph shared["共有の部品"]');
  for (const part of web.parts.filter((part) => !web.pages.has(part) && part !== generatedBoundary)) lines.push(`    ${nodeId(part)}["${part}"]`);
  lines.push("  end", `  ${nodeId(generatedBoundary)}[["${generatedBoundary}（omstr-wasm）"]]`);
  for (const edge of web.edges) {
    const arrow = edge.kind === "worker" ? "-. Worker を起こす .->" : "-->";
    lines.push(`  ${nodeId(edge.from)} ${arrow} ${nodeId(edge.to)}`);
  }
  lines.push("```", "", "| 部品 | 役目 |", "| --- | --- |");
  for (const part of web.parts) lines.push(`| ${part} | ${webParts[part] ?? ""} |`);
  return lines;
}

function document(crates, web) {
  return [
    "# 構成図",
    "",
    "`node scripts/architecture.mjs` がコードから作る。手で直さない。`scripts/test.sh` が、コードと食い違っていないかと、下の決まりを守っているかを確かめる。",
    "",
    "## Rust の部品（core/crates）",
    "",
    "矢印は「頼っている」向き。上の段の部品は下の段の部品にだけ頼れる。ほかの部品を通して届く矢印は省いている。",
    "",
    ...crateSection(crates),
    "",
    "## Web の部品（web/src）",
    "",
    "画面は HTML から読み込まれる部品。画面の部品をほかから読み込まない。",
    "",
    ...webSection(web),
    "",
    "### 決まりの例外（直す予定）",
    "",
    "| 読み込み | いつまで |",
    "| --- | --- |",
    ...Object.entries(knownPageImports).map(([edge, until]) => `| ${edge.replace(" -> ", " → ")} | ${until} |`),
    "",
  ].join("\n");
}

const crates = crateGraph();
const web = webGraph();
const problems = [...crateProblems(crates), ...webProblems(web)];
const expected = document(crates, web);

if (process.argv.includes("--check")) {
  let current = "";
  try {
    current = readFileSync(diagramPath, "utf8");
  } catch {}
  if (current !== expected) problems.push("docs/architecture.md がコードと食い違っている。node scripts/architecture.mjs で作り直す");
} else {
  writeFileSync(diagramPath, expected);
}

if (problems.length > 0) {
  for (const problem of problems) console.error(`構成図: ${problem}`);
  process.exit(1);
}
