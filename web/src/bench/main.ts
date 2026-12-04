import { fetchJapaneseFonts } from "../fonts/japaneseFonts";
import init, { MapDocument } from "../pkg/omstr_wasm.js";
import { Camera, type Extent } from "./camera";
import { FrameWindow, round, summarize } from "./frameStats";
import { MapRenderer } from "./renderer";

const BENCHMARK_SECONDS = 20;
const MB = 1024 * 1024;

const canvas = document.querySelector<HTMLCanvasElement>("#map")!;
const statsView = document.querySelector<HTMLDivElement>("#stats")!;
const fileInput = document.querySelector<HTMLInputElement>("#file")!;
const benchButton = document.querySelector<HTMLButtonElement>("#bench")!;
const fitButton = document.querySelector<HTMLButtonElement>("#fit")!;
const copyButton = document.querySelector<HTMLButtonElement>("#copy")!;
const resultView = document.querySelector<HTMLTextAreaElement>("#result")!;
const panel = document.querySelector<HTMLDivElement>("#panel")!;

const wasm = await init();
const renderer = new MapRenderer(canvas);
const camera = new Camera();
const frames = new FrameWindow(120);

type LoadInfo = {
  name: string;
  fileBytes: number;
  objects: number;
  symbols: number;
  colors: number;
  vertices: number;
  layers: number;
  notes: string[];
  text: { glyphs: number; missing: number; japaneseFonts: boolean; fontsMs: number };
  readMs: number;
  parseMs: number;
  tessellateMs: number;
  uploadMs: number;
  firstFrameMs: number;
  totalMs: number;
};

const params = new URLSearchParams(location.search);
const snapshotLabel = params.get("snapshot");

let loaded: LoadInfo | null = null;
let extent: Extent | null = null;
let dirty = true;
let lastDrawnAt: number | null = null;
let benchmark: { startedAt: number; intervals: number[]; work: number[]; memory: number[]; heap: number[]; lastSampleAt: number } | null = null;

const wasmMemoryBytes = () => wasm.memory.buffer.byteLength;
const jsHeapBytes = (): number | null =>
  (performance as Performance & { memory?: { usedJSHeapSize: number } }).memory?.usedJSHeapSize ?? null;
const mb = (bytes: number | null) => (bytes == null ? "取得不可" : `${round(bytes / MB)} MB`);

function resize() {
  const dpr = window.devicePixelRatio || 1;
  const width = Math.round(canvas.clientWidth * dpr);
  const height = Math.round(canvas.clientHeight * dpr);
  if (canvas.width !== width || canvas.height !== height) {
    canvas.width = width;
    canvas.height = height;
    camera.resize(width, height);
    dirty = true;
  }
}

async function load(name: string, readBytes: () => Promise<ArrayBuffer>) {
  statsView.textContent = `${name} を読み込み中…`;
  await new Promise(requestAnimationFrame);
  const t0 = performance.now();
  const bytes = new Uint8Array(await readBytes());
  const t1 = performance.now();
  const doc = new MapDocument(bytes);
  const japaneseFonts = doc.needs_japanese_fonts();
  const fontsStarted = performance.now();
  if (japaneseFonts) {
    const fonts = await fetchJapaneseFonts();
    doc.use_japanese_fonts(fonts.regular.bytes, fonts.bold.bytes);
  }
  const fontsMs = performance.now() - fontsStarted;
  const t2 = performance.now();
  const mesh = doc.tessellate();
  const t3 = performance.now();
  renderer.upload({
    vertices: mesh.vertices_view(),
    floatsPerVertex: mesh.floats_per_vertex(),
    ranges: mesh.layer_ranges(),
    colors: mesh.layer_colors(),
    layerChunks: mesh.layer_chunks(),
    chunkRanges: mesh.chunk_ranges(),
    chunkBounds: mesh.chunk_bounds(),
    chunkOpacities: mesh.chunk_opacities(),
  });
  const t4 = performance.now();
  const [minX, minY, maxX, maxY] = mesh.extent();
  extent = { minX, minY, maxX, maxY };
  resize();
  camera.fit(extent);
  renderer.draw(camera);
  renderer.waitForGpu();
  const t5 = performance.now();
  if (snapshotLabel) sendSnapshot(`${snapshotLabel}-${name}`);
  loaded = {
    name,
    fileBytes: bytes.byteLength,
    objects: doc.object_count(),
    symbols: doc.symbol_count(),
    colors: doc.color_count(),
    vertices: mesh.vertex_count(),
    layers: mesh.layer_ranges().length / 2,
    notes: mesh.notes(),
    text: { glyphs: doc.text_glyph_count(), missing: doc.missing_characters(), japaneseFonts, fontsMs: round(fontsMs) },
    readMs: round(t1 - t0),
    parseMs: round(t2 - t1 - fontsMs),
    tessellateMs: round(t3 - t2),
    uploadMs: round(t4 - t3),
    firstFrameMs: round(t5 - t4),
    totalMs: round(t5 - t0),
  };
  mesh.free();
  doc.free();
  frames.clear();
  lastDrawnAt = null;
  dirty = true;
  benchButton.disabled = false;
  fitButton.disabled = false;
  renderStats();
}

function renderStats() {
  if (!loaded) return;
  const l = loaded;
  statsView.textContent = [
    `${l.name}  ${round(l.fileBytes / MB, 2)} MB`,
    `オブジェクト ${l.objects}  頂点 ${l.vertices.toLocaleString()}  色層 ${l.layers}`,
    `文字 ${l.text.glyphs} 字  描けなかった字 ${l.text.missing}  日本語の書体 ${l.text.japaneseFonts ? `${l.text.fontsMs} ms` : "使わない"}`,
    `読み込み合計 ${l.totalMs} ms`,
    `  ファイル ${l.readMs} / 解析 ${l.parseMs} / 図形化 ${l.tessellateMs}`,
    `  GPU 転送 ${l.uploadMs} / 初回描画 ${l.firstFrameMs}`,
    `フレーム 平均 ${round(frames.average)} ms  最悪 ${round(frames.worst)} ms  (直近 ${frames.count})`,
    `WASM メモリ ${mb(wasmMemoryBytes())}  JS ヒープ ${mb(jsHeapBytes())}`,
    `GPU バッファ ${mb(renderer.gpuBytes)}`,
    `画面 ${camera.widthPx}×${camera.heightPx} px  dpr ${window.devicePixelRatio}  ${round(camera.pxPerMm, 2)} px/mm`,
    benchmark ? `自動計測中… 残り ${Math.ceil(BENCHMARK_SECONDS - (performance.now() - benchmark.startedAt) / 1000)} 秒` : "",
  ].join("\n");
}

function benchmarkCamera(elapsedSeconds: number) {
  if (!extent) return;
  const fit = camera.fitScale(extent);
  const zoom = 2 ** (2.5 - 2.5 * Math.cos((2 * Math.PI * elapsedSeconds) / 6));
  const w = extent.maxX - extent.minX;
  const h = extent.maxY - extent.minY;
  camera.set(
    (extent.minX + extent.maxX) / 2 + w * 0.35 * Math.sin((2 * Math.PI * elapsedSeconds) / 7),
    (extent.minY + extent.maxY) / 2 + h * 0.35 * Math.sin((2 * Math.PI * elapsedSeconds) / 5),
    fit * zoom,
  );
}

function startBenchmark() {
  if (!loaded || !extent) return;
  benchButton.disabled = true;
  resultView.style.display = "none";
  benchmark = { startedAt: performance.now(), intervals: [], work: [], memory: [wasmMemoryBytes()], heap: [], lastSampleAt: performance.now() };
  const heap = jsHeapBytes();
  if (heap != null) benchmark.heap.push(heap);
  lastDrawnAt = null;
}

function finishBenchmark() {
  if (!benchmark || !loaded || !extent) return;
  const b = benchmark;
  benchmark = null;
  const heap = b.heap.length ? b.heap : null;
  const result = {
    map: loaded.name,
    userAgent: navigator.userAgent,
    devicePixelRatio: window.devicePixelRatio,
    canvas: `${camera.widthPx}x${camera.heightPx}`,
    durationSeconds: BENCHMARK_SECONDS,
    load: {
      totalMs: loaded.totalMs,
      readMs: loaded.readMs,
      parseMs: loaded.parseMs,
      tessellateMs: loaded.tessellateMs,
      uploadMs: loaded.uploadMs,
      firstFrameMs: loaded.firstFrameMs,
    },
    mesh: { objects: loaded.objects, vertices: loaded.vertices, layers: loaded.layers, gpuBufferMB: round(renderer.gpuBytes / MB) },
    text: loaded.text,
    frames: summarize(b.intervals),
    drawWork: summarize(b.work),
    wasmMemoryMB: { start: round(b.memory[0] / MB), end: round(b.memory[b.memory.length - 1] / MB), max: round(Math.max(...b.memory) / MB) },
    jsHeapMB: heap ? { start: round(heap[0] / MB), end: round(heap[heap.length - 1] / MB), max: round(Math.max(...heap) / MB) } : null,
    label: params.get("label"),
    notes: loaded.notes,
    at: new Date().toISOString(),
  };
  const text = JSON.stringify(result, null, 2);
  resultView.value = text;
  resultView.style.display = "block";
  copyButton.disabled = false;
  benchButton.disabled = false;
  camera.fit(extent);
  dirty = true;
  fetch("/api/results", { method: "POST", headers: { "Content-Type": "application/json" }, body: text }).catch(() => {});
}

function frame(now: number) {
  resize();
  if (benchmark) {
    const elapsed = (now - benchmark.startedAt) / 1000;
    if (elapsed >= BENCHMARK_SECONDS) {
      finishBenchmark();
    } else {
      benchmarkCamera(elapsed);
      dirty = true;
      if (now - benchmark.lastSampleAt >= 1000) {
        benchmark.memory.push(wasmMemoryBytes());
        const heap = jsHeapBytes();
        if (heap != null) benchmark.heap.push(heap);
        benchmark.lastSampleAt = now;
      }
    }
  }
  if (dirty) {
    const drawStart = performance.now();
    renderer.draw(camera);
    if (benchmark) {
      renderer.waitForGpu();
      benchmark.work.push(performance.now() - drawStart);
    }
    if (lastDrawnAt != null) {
      const interval = now - lastDrawnAt;
      frames.add(interval);
      benchmark?.intervals.push(interval);
    }
    lastDrawnAt = now;
    dirty = false;
  } else {
    lastDrawnAt = null;
  }
  requestAnimationFrame(frame);
}

const pointers = new Map<number, { x: number; y: number }>();

function devicePoint(e: { clientX: number; clientY: number }) {
  const rect = canvas.getBoundingClientRect();
  const dpr = window.devicePixelRatio || 1;
  return { x: (e.clientX - rect.left) * dpr, y: (e.clientY - rect.top) * dpr };
}

function pinchState() {
  const [a, b] = [...pointers.values()];
  return { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2, distance: Math.hypot(a.x - b.x, a.y - b.y) };
}

canvas.addEventListener("pointerdown", (e) => {
  canvas.setPointerCapture(e.pointerId);
  pointers.set(e.pointerId, devicePoint(e));
});

canvas.addEventListener("pointermove", (e) => {
  const previous = pointers.get(e.pointerId);
  if (!previous || benchmark) return;
  if (pointers.size === 1) {
    const p = devicePoint(e);
    camera.panBy(p.x - previous.x, p.y - previous.y);
    pointers.set(e.pointerId, p);
  } else if (pointers.size === 2) {
    const before = pinchState();
    pointers.set(e.pointerId, devicePoint(e));
    const after = pinchState();
    camera.panBy(after.x - before.x, after.y - before.y);
    if (before.distance > 0) camera.zoomAt(after.x, after.y, after.distance / before.distance);
  } else {
    pointers.set(e.pointerId, devicePoint(e));
  }
  dirty = true;
});

for (const type of ["pointerup", "pointercancel"] as const) {
  canvas.addEventListener(type, (e) => pointers.delete(e.pointerId));
}

canvas.addEventListener(
  "wheel",
  (e) => {
    e.preventDefault();
    if (benchmark) return;
    const p = devicePoint(e);
    const unit = e.deltaMode === 1 ? 16 : 1;
    camera.zoomAt(p.x, p.y, Math.exp(-e.deltaY * unit * (e.ctrlKey ? 0.01 : 0.002)));
    dirty = true;
  },
  { passive: false },
);

document.addEventListener("gesturestart", (e) => e.preventDefault());

fileInput.addEventListener("change", () => {
  const file = fileInput.files?.[0];
  if (file) load(file.name, () => file.arrayBuffer()).catch(showError);
});

benchButton.addEventListener("click", startBenchmark);
fitButton.addEventListener("click", () => {
  if (extent) camera.fit(extent);
  dirty = true;
});
document.querySelector("#toggle")!.addEventListener("click", () => panel.classList.toggle("collapsed"));
copyButton.addEventListener("click", async () => {
  try {
    await navigator.clipboard.writeText(resultView.value);
  } catch {
    resultView.select();
    document.execCommand("copy");
  }
  copyButton.textContent = "コピーしました";
  setTimeout(() => (copyButton.textContent = "結果をコピー"), 1500);
});

function sendSnapshot(name: string) {
  const dataUrl = canvas.toDataURL("image/png");
  fetch(`/api/snapshot?name=${encodeURIComponent(name)}`, { method: "POST", body: dataUrl }).catch(() => {});
}

function showError(error: unknown) {
  statsView.textContent = `読み込みに失敗しました: ${error instanceof Error ? error.message : String(error)}`;
}

setInterval(renderStats, 250);
requestAnimationFrame(frame);

const preset = params.get("map");
if (preset) {
  load(preset, () => fetch(`/maps/${encodeURIComponent(preset)}`).then((r) => r.arrayBuffer()))
    .then(() => {
      if (params.has("bench")) startBenchmark();
    })
    .catch(showError);
}

Object.assign(window, { omstrBench: { camera, renderer, frames } });
