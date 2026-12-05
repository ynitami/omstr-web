import init, { MapDocument, underlay_order, type MapMesh } from "../pkg/omstr_wasm.js";
import { Camera, type Extent } from "../bench/camera";
import { MapRenderer, type LayerRange } from "../bench/renderer";
import { fetchJapaneseFonts } from "../fonts/japaneseFonts";
import { textureTileLimit, UnderlayRenderer, type UnderlayDisplayFields, type UploadedUnderlay } from "../bench/underlayRenderer";
import { openUnderlay, type UnderlayOpenRequest } from "../heavy/underlays";
import type { AffineFields, OpenedUnderlay } from "../heavy/protocol";
import { liveWorkerCount } from "../heavy/runInWorker";

type Region = Extent;
type Opened = { document: MapDocument; mesh: MapMesh; origin: [number, number]; layerCount: number; purpleSplit: number };
type Rendered = { pixels: string; skippedChunks: number };
type UnderlayOpenInput = Omit<UnderlayOpenRequest, "bytes" | "tileLimit"> & { id: string; base64: string; tileLimit?: number };
type CompositionLayer = { map: true } | { underlay: string; toReference: AffineFields; display: UnderlayDisplayFields };
type CompositionRequest = { region: Region; width: number; height: number; layers: CompositionLayer[] };
type WebglRequest = { region: Region; width: number; height: number; layers?: LayerRange[]; clear?: boolean };

const status = document.querySelector<HTMLParagraphElement>("[data-testid=render-check-status]")!;
const preview = document.querySelector<HTMLCanvasElement>("[data-testid=render-check-canvas]")!;
const renderer = new MapRenderer(document.createElement("canvas"));
const underlayRenderer = new UnderlayRenderer(renderer.gl);
const underlays = new Map<string, UploadedUnderlay>();
let opened: Opened | null = null;

await init();

function toBase64(bytes: Uint8Array) {
  let binary = "";
  for (let i = 0; i < bytes.length; i += 0x8000) binary += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(binary);
}

function fromBase64(text: string) {
  const binary = atob(text);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i);
  return bytes;
}

function upload(mesh: MapMesh) {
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
}

function open(bytes: Uint8Array, prepare: (document: MapDocument) => void = () => {}) {
  opened?.mesh.free();
  opened?.document.free();
  const document = new MapDocument(bytes);
  prepare(document);
  const mesh = document.tessellate();
  upload(mesh);
  const [originX, originY] = mesh.origin();
  opened = {
    document,
    mesh,
    origin: [originX, originY],
    layerCount: mesh.layer_ranges().length / 2,
    purpleSplit: document.purple_split(),
  };
  status.textContent = `層 ${opened.layerCount}・紫の差し込みの位置 ${opened.purpleSplit}`;
  return { layerCount: opened.layerCount, purpleSplit: opened.purpleSplit };
}

function current() {
  if (!opened) throw new Error("地図を開いていません");
  return opened;
}

function showPreview(pixels: Uint8Array, width: number, height: number) {
  preview.width = width;
  preview.height = height;
  preview.getContext("2d")!.putImageData(new ImageData(new Uint8ClampedArray(pixels), width, height), 0, 0);
}

function cameraFor(region: Region, width: number, height: number) {
  const origin = opened?.origin ?? [0, 0];
  const camera = new Camera();
  camera.resize(width, height);
  camera.set((region.minX + region.maxX) / 2 - origin[0], (region.minY + region.maxY) / 2 - origin[1], width / (region.maxX - region.minX));
  return camera;
}

function renderWebgl(request: WebglRequest): Rendered {
  const { region, width, height } = request;
  const camera = cameraFor(region, width, height);
  const target = renderer.createTarget(width, height);
  try {
    const { skippedChunks } = renderer.draw(camera, { target, layers: request.layers, clear: request.clear ?? true });
    const pixels = target.readTopDown();
    showPreview(pixels, width, height);
    return { pixels: toBase64(pixels), skippedChunks };
  } finally {
    target.dispose();
  }
}

function renderWebglBands(request: { region: Region; width: number; height: number; bands: LayerRange[][] }): Rendered {
  const { region, width, height } = request;
  const camera = cameraFor(region, width, height);
  const target = renderer.createTarget(width, height);
  try {
    let skippedChunks = 0;
    request.bands.forEach((layers, index) => {
      skippedChunks += renderer.draw(camera, { target, layers, clear: index === 0 }).skippedChunks;
    });
    return { pixels: toBase64(target.readTopDown()), skippedChunks };
  } finally {
    target.dispose();
  }
}

async function renderSvg(request: { region: Region; width: number; layers: number[] }): Promise<Rendered> {
  const { document } = current();
  const { region, width } = request;
  const svg = document.svg(region.minX, region.minY, region.maxX, region.maxY, width, new Uint32Array(request.layers));
  const url = URL.createObjectURL(new Blob([svg], { type: "image/svg+xml" }));
  try {
    const image = new Image();
    image.src = url;
    await image.decode();
    const height = image.naturalHeight;
    const canvas = window.document.createElement("canvas");
    canvas.width = width;
    canvas.height = height;
    const context = canvas.getContext("2d", { willReadFrequently: true })!;
    context.drawImage(image, 0, 0, width, height);
    const pixels = new Uint8Array(context.getImageData(0, 0, width, height).data.buffer);
    showPreview(pixels, width, height);
    return { pixels: toBase64(pixels), skippedChunks: 0 };
  } finally {
    URL.revokeObjectURL(url);
  }
}

function drawInserting(split: number): LayerRange[] {
  const [belowStart, belowEnd, aboveStart, aboveEnd] = current().mesh.draw_inserting(split);
  return [
    [belowStart, belowEnd],
    [aboveStart, aboveEnd],
  ];
}

async function openWithJapaneseFonts(base64: string) {
  const fonts = await fetchJapaneseFonts();
  const result = open(fromBase64(base64), (document) => document.use_japanese_fonts(fonts.regular.bytes, fonts.bold.bytes));
  const { document } = current();
  return { ...result, missing: document.missing_characters(), glyphs: document.text_glyph_count() };
}

function textGlyphs() {
  const { document } = current();
  return { stride: document.text_glyph_fields(), fields: [...document.text_glyphs()] };
}

async function openUnderlayFromBytes(input: UnderlayOpenInput) {
  const { id, base64, ...request } = input;
  const result: OpenedUnderlay = await openUnderlay({ ...request, bytes: fromBase64(base64).buffer, tileLimit: input.tileLimit ?? textureTileLimit(renderer.gl) });
  const previous = underlays.get(id);
  if (previous) underlayRenderer.release(previous);
  const tileCount = result.tiles.length;
  underlays.set(id, underlayRenderer.upload(result));
  const { tiles: _tiles, ...summary } = result;
  return { ...summary, tileCount, liveWorkers: liveWorkerCount() };
}

function renderComposition(request: CompositionRequest): Rendered {
  const { region, width, height } = request;
  const camera = cameraFor(region, width, height);
  const origin = opened?.origin ?? ([0, 0] as const);
  const target = renderer.createTarget(width, height);
  try {
    const gl = renderer.gl;
    gl.bindFramebuffer(gl.FRAMEBUFFER, target.samples.framebuffer);
    gl.viewport(0, 0, width, height);
    gl.clearColor(1, 1, 1, 1);
    gl.clear(gl.COLOR_BUFFER_BIT);
    let skippedChunks = 0;
    for (const layer of request.layers) {
      if ("map" in layer) {
        skippedChunks += renderer.draw(camera, { target, clear: false }).skippedChunks;
        continue;
      }
      const uploaded = underlays.get(layer.underlay);
      if (!uploaded) throw new Error(`下絵 ${layer.underlay} を開いていません`);
      gl.bindFramebuffer(gl.FRAMEBUFFER, target.samples.framebuffer);
      gl.viewport(0, 0, width, height);
      underlayRenderer.draw(camera, origin, { width, height }, uploaded, layer);
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    const pixels = target.readTopDown();
    showPreview(pixels, width, height);
    return { pixels: toBase64(pixels), skippedChunks };
  } finally {
    target.dispose();
  }
}

function underlayOrder(ids: string[], kinds: string[], insertsPurple: boolean[]) {
  const order = underlay_order(ids, kinds, new Uint8Array(insertsPurple.map(Number)));
  const result = { insertsPurple: order.inserts_purple(), ids: order.ids() };
  order.free();
  return result;
}

Object.assign(window, {
  omstrRenderCheck: {
    open: (base64: string) => open(fromBase64(base64)),
    openWithJapaneseFonts,
    textGlyphs,
    renderWebgl,
    renderWebglBands,
    renderSvg,
    drawInserting,
    openUnderlay: openUnderlayFromBytes,
    renderComposition,
    underlayOrder,
    liveWorkerCount,
  },
});
status.textContent = "地図を待っています";
status.dataset.ready = "true";
