import { readFileSync } from "node:fs";

const file = process.argv[2] ?? new URL("../web/results/results.jsonl", import.meta.url);
const rows = readFileSync(file, "utf8").trim().split("\n").map((line) => JSON.parse(line));
const latest = new Map();
for (const r of rows) latest.set(`${r.label ?? r.userAgent}|${r.map}`, r);

const heap = (h) => (h ? `${h.start}→${h.end}` : "—");
console.log("| 環境 | 地図 | 読み込み合計 ms | 解析 / 図形化 / GPU 転送 / 初回描画 ms | 頂点数 | GPU バッファ MB | フレーム間隔 中央値 / p95 / 最悪 ms | 描画処理 平均 / p95 / 最悪 ms | WASM メモリ MB 開始→終了 | JS ヒープ MB 開始→終了 |");
console.log("|---|---|---:|---|---:|---:|---|---|---|---|");
for (const r of latest.values()) {
  const l = r.load;
  console.log(
    `| ${r.label ?? "?"} | ${r.map} | ${l.totalMs} | ${l.parseMs} / ${l.tessellateMs} / ${l.uploadMs} / ${l.firstFrameMs} | ${r.mesh.vertices.toLocaleString("en")} | ${r.mesh.gpuBufferMB} | ${r.frames.medianMs} / ${r.frames.p95Ms} / ${r.frames.worstMs} | ${r.drawWork.averageMs} / ${r.drawWork.p95Ms} / ${r.drawWork.worstMs} | ${r.wasmMemoryMB.start}→${r.wasmMemoryMB.end} | ${heap(r.jsHeapMB)} |`,
  );
}
