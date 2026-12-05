import type { MapText, UnderlaySourceKind } from "../heavy/protocol";
import { runInWorker } from "../heavy/runInWorker";
import { contentHash, openUnderlay } from "../heavy/underlays";
import { registerServiceWorker } from "../app/serviceWorkerRegistration";
import { controlsOf, courseFor, exportFileName, legCount, type MapPoint } from "./course";
import { MapView } from "./mapView";
import { openPrototypeStore, type PrototypeStore } from "./prototypeStore";

function field<T extends HTMLElement = HTMLElement>(testId: string): T {
  const element = document.querySelector<T>(`[data-testid="${testId}"]`);
  if (!element) throw new Error(`画面に ${testId} がありません`);
  return element;
}

const describe = (error: unknown) => (error instanceof Error ? error.message : String(error));
const mm = (value: number) => value.toFixed(2);

const fileInput = field<HTMLInputElement>("map-file");
const mapStatus = field("map-status");
const mapName = field("map-name");
const objectCount = field("object-count");
const layerCount = field("layer-count");
const textStatus = field("text-status");
const mapCanvas = field<HTMLCanvasElement>("map-canvas");
const controlList = field<HTMLOListElement>("control-list");
const controlCount = field("control-count");
const legCountView = field("leg-count");
const undoButton = field<HTMLButtonElement>("undo-control");
const saveButton = field<HTMLButtonElement>("save-button");
const exportButton = field<HTMLButtonElement>("export-button");
const persistResult = field("persist-result");
const storageStatus = field("storage-status");
const savedList = field<HTMLUListElement>("saved-list");
const underlayInput = field<HTMLInputElement>("underlay-file");
const underlayStatus = field("underlay-status");
const underlayName = field("underlay-name");
const underlayExtent = field("underlay-extent");
const underlayResolution = field("underlay-resolution");
const underlayDim = field<HTMLInputElement>("underlay-dim");
const underlayDimValue = field("underlay-dim-value");
const underlayGrayscale = field<HTMLInputElement>("underlay-grayscale");

type OpenMap = { name: string; bytes: ArrayBuffer };

let current: OpenMap | null = null;
let controls: MapPoint[] = [];
let store: PrototypeStore | null = null;
let mapCentre: MapPoint | null = null;

const view = new MapView(mapCanvas, field<HTMLCanvasElement>("course-canvas"), (point) => {
  controls = [...controls, point];
  showCourse();
});

function showCourse() {
  view.showControls(controls);
  controlList.replaceChildren(
    ...controls.map((point, index) => {
      const item = document.createElement("li");
      item.dataset.x = String(point.x);
      item.dataset.y = String(point.y);
      item.textContent = `${index + 1}: x ${mm(point.x)} mm, y ${mm(point.y)} mm`;
      return item;
    }),
  );
  controlCount.textContent = String(controls.length);
  legCountView.textContent = String(legCount(controls));
  const opened = current !== null;
  undoButton.disabled = controls.length === 0;
  exportButton.disabled = !opened;
  saveButton.disabled = !opened || store === null;
}

function showText(text: MapText, openMs: number) {
  const fonts = text.japaneseFonts;
  const japanese = fonts === null ? "日本語の書体は使っていません" : fonts.loaded ? "日本語の書体を読み込みました" : `日本語の書体を読み込めませんでした（${fonts.error}）`;
  textStatus.textContent = `字 ${text.glyphs}・描けない字 ${text.missing}・${japanese}`;
  textStatus.dataset.glyphs = String(text.glyphs);
  textStatus.dataset.missing = String(text.missing);
  textStatus.dataset.report = JSON.stringify({ ...text, openMs });
}

async function openMap(name: string, bytes: ArrayBuffer, placed: MapPoint[]) {
  mapStatus.textContent = `${name} を開いています…`;
  const started = performance.now();
  const opened = await runInWorker("openMap", { bytes });
  const shown = view.show(opened);
  const { minX, minY, maxX, maxY } = shown.absoluteExtent;
  mapCanvas.dataset.extent = [minX, minY, maxX, maxY].join(",");
  mapCentre = { x: (minX + maxX) / 2, y: (minY + maxY) / 2 };
  mapName.textContent = name;
  objectCount.textContent = String(opened.objectCount);
  layerCount.textContent = String(shown.layerCount);
  mapStatus.textContent = `範囲 x ${mm(minX)}〜${mm(maxX)} mm、y ${mm(minY)}〜${mm(maxY)} mm`;
  current = { name, bytes };
  controls = placed;
  showCourse();
  await new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)));
  showText(opened.text, performance.now() - started);
}

function reportFailure(error: unknown) {
  mapStatus.textContent = `開けませんでした（${describe(error)}）`;
}

fileInput.addEventListener("change", () => {
  const file = fileInput.files?.[0];
  if (!file) return;
  file
    .arrayBuffer()
    .then((bytes) => openMap(file.name, bytes, []))
    .catch(reportFailure);
});

const UNDERLAY_KINDS: Record<string, UnderlaySourceKind> = { pdf: "pdf", png: "image", jpg: "image", jpeg: "image", tif: "image", tiff: "image" };

function underlayKindOf(name: string): UnderlaySourceKind | null {
  return UNDERLAY_KINDS[name.split(".").pop()?.toLowerCase() ?? ""] ?? null;
}

function underlayDisplay() {
  return { dimPercent: Number(underlayDim.value), grayscale: underlayGrayscale.checked };
}

async function openUnderlayFile(file: File) {
  const kind = underlayKindOf(file.name);
  if (!kind) throw new Error("PDF・PNG・JPEG・TIFF のどれでもありません");
  underlayStatus.textContent = `${file.name} を開いています…`;
  const bytes = await file.arrayBuffer();
  const hash = await contentHash(bytes);
  const opened = await openUnderlay({
    bytes,
    kind,
    pdfPage: 0,
    pixelsPerMillimetre: null,
    toReference: [1, 0, 0, 1, 0, 0],
    placing: { near: mapCentre ? [mapCentre.x, mapCentre.y] : null },
    tileLimit: view.tileLimit,
  });
  view.showUnderlay(opened, underlayDisplay());
  const [minX, minY, maxX, maxY] = opened.referenceBounds;
  underlayName.textContent = file.name;
  underlayExtent.textContent = `x ${mm(minX)}〜${mm(maxX)} mm、y ${mm(minY)}〜${mm(maxY)} mm`;
  underlayExtent.dataset.referenceBounds = opened.referenceBounds.join(",");
  underlayResolution.textContent =
    opened.pixelsPerMillimetre === null
      ? `PDF を 1 mm あたり ${(opened.rasterWidth / (opened.nativeBounds[2] - opened.nativeBounds[0])).toFixed(1)} 画素で描きました`
      : `1 mm あたり ${opened.pixelsPerMillimetre.toFixed(3)} 画素（${opened.filePixelsPerMillimetre === null ? "ファイルに解像度が無いので 300 dpi" : "ファイルの解像度"}）`;
  underlayResolution.dataset.pixelsPerMillimetre = String(opened.pixelsPerMillimetre);
  underlayStatus.dataset.hash = hash;
  underlayStatus.textContent = opened.reduced
    ? `画素が多すぎるので、${opened.rasterWidth}×${opened.rasterHeight} 画素に縮めて描きました`
    : `開きました（${opened.rasterWidth}×${opened.rasterHeight} 画素、${Math.round(opened.timings.totalMs)} ms）`;
}

underlayInput.addEventListener("change", () => {
  const file = underlayInput.files?.[0];
  if (!file) return;
  openUnderlayFile(file).catch((error) => {
    underlayStatus.textContent = `下絵を開けませんでした（${describe(error)}）`;
  });
});

for (const control of [underlayDim, underlayGrayscale]) {
  control.addEventListener("input", () => {
    underlayDimValue.textContent = `${underlayDim.value}%`;
    view.setUnderlayDisplay(underlayDisplay());
  });
}

undoButton.addEventListener("click", () => {
  controls = controls.slice(0, -1);
  showCourse();
});

exportButton.addEventListener("click", () => {
  if (!current) return;
  const course = courseFor(current.name, current.bytes.byteLength, controls);
  const url = URL.createObjectURL(new Blob([JSON.stringify(course, null, 2)], { type: "application/json" }));
  const link = document.createElement("a");
  link.href = url;
  link.download = exportFileName(current.name);
  document.body.append(link);
  link.click();
  link.remove();
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
});

async function requestPersistence() {
  if (!navigator.storage?.persist) {
    persistResult.textContent = "persist() がありません";
    return;
  }
  try {
    persistResult.textContent = (await navigator.storage.persist()) ? "許可された（true）" : "許可されなかった（false）";
  } catch (error) {
    persistResult.textContent = `失敗した（${describe(error)}）`;
  }
}

saveButton.addEventListener("click", async () => {
  if (!current || !store) return;
  saveButton.disabled = true;
  try {
    await requestPersistence();
    await store.save(courseFor(current.name, current.bytes.byteLength, controls), current.bytes);
    storageStatus.textContent = `${current.name} を端末に保存しました`;
    await showSaved();
  } catch (error) {
    storageStatus.textContent = `保存できませんでした（${describe(error)}）`;
  } finally {
    showCourse();
  }
});

async function showSaved() {
  if (!store) return;
  const entries = await store.list();
  savedList.replaceChildren(
    ...entries.map(({ key, course }) => {
      const item = document.createElement("li");
      const button = document.createElement("button");
      button.type = "button";
      button.dataset.key = key;
      button.textContent = `${course.mapName}（コントロール ${course.controls.length}）を開く`;
      button.addEventListener("click", () => reopen(key));
      item.append(button);
      return item;
    }),
  );
  if (entries.length === 0) storageStatus.textContent = "保存した物はまだありません";
}

async function reopen(key: string) {
  if (!store) return;
  try {
    const saved = await store.load(key);
    await openMap(saved.course.mapName, saved.mapBytes, controlsOf(saved.course));
    storageStatus.textContent = `${saved.course.mapName} を端末から開きました`;
  } catch (error) {
    reportFailure(error);
  }
}

async function connectStore() {
  const availability = await openPrototypeStore();
  if (!availability.usable) {
    storageStatus.dataset.unavailable = "true";
    storageStatus.textContent = `端末内の保存（OPFS）は使えません（${availability.reason}）。地図を開く・置く・書き出すは使えます`;
    savedList.replaceChildren();
    showCourse();
    return;
  }
  store = availability.store;
  showCourse();
  await showSaved();
}

if (import.meta.env.PROD) {
  registerServiceWorker("/sw.js");
}

showCourse();
connectStore().catch((error) => {
  storageStatus.textContent = `一覧を読めませんでした（${describe(error)}）`;
});
