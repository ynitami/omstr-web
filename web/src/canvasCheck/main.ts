import init, { CanvasSession } from "../pkg/omstr_wasm.js";
import { textureTileLimit, UnderlayRenderer } from "../bench/underlayRenderer";
import { openUnderlay } from "../heavy/underlays";
import type { AffineFields } from "../heavy/protocol";
import { liveWorkerCount } from "../heavy/runInWorker";
import { fetchJapaneseFonts } from "../fonts/japaneseFonts";
import { CanvasCompositor, OffscreenTarget, readTopDown, type CompositeLayer, type FrameView, type LayerBlend, type LayerWhitening } from "../canvas/compositor";
import { backingSize, mapPoint, pickTolerance, screenPoint, type CanvasView, type MapPoint, type ScreenPoint } from "../canvas/coordinates";
import { LayerScene, sampleBaseLevel, type LayerJson } from "../canvas/layerScene";

type UnderlayInfo = { id: string; kind: "ocad" | "pdf" | "image"; relativePath: string; pixelsPerMillimetre: number | null; toReference: AffineFields; dimPercent: number; grayscale: boolean };
type OpenRequest = { project: string; files: Record<string, string>; course: string | null; overview: boolean; stage: number | null };
type RenderRequest = { centre: MapPoint; pixelsPerMm: number; width: number; height: number };
type PressKind = "click" | "hover" | "hits";
type HandMadeShape = { rect: [number, number, number, number]; color: [number, number, number, number]; multiply?: boolean };
type HandMadeLayer = { opacity: number; blend: LayerBlend; whitening: LayerWhitening; shapes: HandMadeShape[] };

const status = document.querySelector<HTMLParagraphElement>("[data-testid=canvas-check-status]")!;
const visible = document.querySelector<HTMLCanvasElement>("[data-testid=canvas-check-canvas]")!;
const WEBGL_START_ATTEMPTS = 10;

async function startWebgl() {
  for (let attempt = 1; ; attempt++) {
    const gl = document.createElement("canvas").getContext("webgl2", { antialias: false, alpha: false, premultipliedAlpha: true })!;
    try {
      return { gl, compositor: new CanvasCompositor(gl), underlayRenderer: new UnderlayRenderer(gl), attempts: attempt };
    } catch (error) {
      gl.getExtension("WEBGL_lose_context")?.loseContext();
      if (attempt >= WEBGL_START_ATTEMPTS) throw error;
      await new Promise((resolve) => setTimeout(resolve, 200 * attempt));
    }
  }
}

const { gl, compositor, underlayRenderer, attempts: webglStartAttempts } = await startWebgl();
let session: CanvasSession | null = null;
let scene: LayerScene | null = null;
let layers: LayerJson[] = [];
let japaneseFontLoads = 0;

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

function current() {
  if (!session || !scene) throw new Error("文書を開いていません");
  return { session, scene };
}

async function open(request: OpenRequest) {
  session?.free();
  session = new CanvasSession(fromBase64(request.project));
  scene = new LayerScene(compositor, underlayRenderer);
  const underlays = JSON.parse(session.underlays()) as UnderlayInfo[];
  for (const underlay of underlays) {
    const name = underlay.relativePath.split("/").pop()!;
    const base64 = request.files[name];
    if (!base64) throw new Error(`下絵のファイル ${name} がありません`);
    if (underlay.kind === "ocad") {
      const mesh = session.load_ocad_underlay(underlay.id, fromBase64(base64));
      scene.addMesh(underlay.id, mesh);
      mesh.free();
      continue;
    }
    const opened = await openUnderlay({
      bytes: fromBase64(base64).buffer,
      fileName: name,
      pdfPage: 0,
      pixelsPerMillimetre: underlay.pixelsPerMillimetre,
      toReference: underlay.toReference,
      tileLimit: textureTileLimit(gl),
    });
    const [width, height] = opened.imageSize ?? [opened.rasterWidth, opened.rasterHeight];
    session.load_raster_underlay(underlay.id, width, height);
    const uploaded = underlayRenderer.upload(opened);
    sampleBaseLevel(gl, uploaded);
    scene.rasters.set(underlay.id, { uploaded, toReference: underlay.toReference, display: { dimPercent: underlay.dimPercent, grayscale: underlay.grayscale } });
  }
  session.show(request.course ?? undefined, request.overview);
  if (request.stage !== null) session.set_stage(request.stage);
  if (lacksGlyphs(session)) {
    const fonts = await fetchJapaneseFonts();
    session.use_japanese_fonts(fonts.regular.bytes, fonts.bold.bytes);
    japaneseFontLoads++;
  }
  return relayer();
}

function lacksGlyphs(session: CanvasSession) {
  try {
    session.window_tags(1);
    session.split_tags(1);
    session.hits(0, 0, 1);
    for (const layer of JSON.parse(session.layers()) as LayerJson[]) if (layer.content.kind === "marks") session.layer_marks(layer.id).free();
    return false;
  } catch (error) {
    if (String(error).includes("Missing") || String(error).includes("字形の無い字")) return true;
    throw error;
  }
}

function relayer() {
  const { session } = current();
  layers = JSON.parse(session.layers()) as LayerJson[];
  status.textContent = `層 ${layers.length}`;
  return { layers, requests: session.hidden_scene_requests(), liveWorkers: liveWorkerCount() };
}

function draw(view: FrameView, destination: WebGLFramebuffer | null) {
  const { session, scene } = current();
  compositor.render(view, scene.layers(session, layers), destination);
}

function render(request: RenderRequest) {
  const target = new OffscreenTarget(gl, request.width, request.height);
  try {
    draw({ centre: request.centre, pixelsPerMm: request.pixelsPerMm, width: request.width, height: request.height }, target.framebuffer);
    return { pixels: toBase64(target.readTopDown()), frame: compositor.lastFrame, counters: { ...current().scene.counters } };
  } finally {
    target.dispose();
  }
}

function renderHandMade(request: { width: number; height: number; layers: HandMadeLayer[] }) {
  const buffers: WebGLBuffer[] = [];
  const layers: CompositeLayer[] = request.layers.map((layer, index) => {
    const vertices: number[] = [];
    const ranges: number[] = [];
    const colors: number[] = [];
    const multiplies: number[] = [];
    for (const shape of layer.shapes) {
      const [x0, y0, x1, y1] = shape.rect;
      ranges.push(vertices.length / 2, 6);
      vertices.push(x0, y0, x1, y0, x1, y1, x0, y0, x1, y1, x0, y1);
      colors.push(...shape.color);
      multiplies.push(shape.multiply ? 1 : 0);
    }
    const buffer = compositor.uploadVertices(new Float32Array(vertices));
    buffers.push(buffer);
    const batch = { buffer, ranges: new Uint32Array(ranges), colors: new Float32Array(colors), multiplies: new Uint8Array(multiplies) };
    return { id: `hand-${index}`, opacity: layer.opacity, blend: layer.blend, whitening: layer.whitening, paint: (painter) => painter.marks(batch) };
  });
  const target = new OffscreenTarget(gl, request.width, request.height);
  try {
    compositor.render({ centre: { x: request.width / 2, y: request.height / 2 }, pixelsPerMm: 1, width: request.width, height: request.height }, layers, target.framebuffer);
    return { pixels: toBase64(target.readTopDown()), frame: compositor.lastFrame };
  } finally {
    target.dispose();
    for (const buffer of buffers) gl.deleteBuffer(buffer);
  }
}

function renderVisible(view: CanvasView) {
  const ratio = window.devicePixelRatio;
  const backing = backingSize(view, ratio);
  visible.style.width = `${view.cssWidth}px`;
  visible.style.height = `${view.cssHeight}px`;
  visible.width = backing.width;
  visible.height = backing.height;
  const context = visible.getContext("2d")!;
  const target = new OffscreenTarget(gl, backing.width, backing.height);
  try {
    draw({ centre: view.centre, pixelsPerMm: backing.pixelsPerMm, width: backing.width, height: backing.height }, target.framebuffer);
    const pixels = readTopDown(gl, target.framebuffer, backing.width, backing.height);
    context.putImageData(new ImageData(new Uint8ClampedArray(pixels), backing.width, backing.height), 0, 0);
  } finally {
    target.dispose();
  }
  const read = context.getImageData(0, 0, backing.width, backing.height).data;
  return { ratio, width: backing.width, height: backing.height, pixels: toBase64(new Uint8Array(read.buffer)) };
}

function pressAtMap(point: MapPoint, tolerance: number, kind: PressKind) {
  const { session } = current();
  const report = kind === "click" ? session.click(point.x, point.y, tolerance) : kind === "hover" ? session.hover(point.x, point.y, tolerance) : session.hits(point.x, point.y, tolerance);
  if (kind === "click") relayer();
  return report;
}

function pressAtScreen(view: CanvasView, screen: ScreenPoint, kind: PressKind) {
  const point = mapPoint(view, screen);
  return { point, report: pressAtMap(point, pickTolerance(view), kind) };
}

window.omstrCanvasCheck = {
  open,
  relayer,
  render,
  renderHandMade,
  renderVisible,
  pressAtMap,
  pressAtScreen,
  mapPoint,
  screenPoint,
  numberBoxes: () => [...current().session.number_boxes()],
  windowTags: (pointsPerMm: number) => JSON.parse(current().session.window_tags(pointsPerMm)),
  splitTags: (pointsPerMm: number) => JSON.parse(current().session.split_tags(pointsPerMm)),
  hoverWithoutHits: (point: MapPoint, tolerance: number) => current().session.hover_without_hits(point.x, point.y, tolerance),
  usePrintAreaTool: (on: boolean) => current().session.use_print_area_tool(on),
  snapshot: () => current().session.snapshot(),
  liveWorkers: () => liveWorkerCount(),
  japaneseFontLoads: () => japaneseFontLoads,
  webglStartAttempts: () => webglStartAttempts,
};

declare global {
  interface Window {
    omstrCanvasCheck: Record<string, unknown>;
  }
}

status.dataset.ready = "true";
status.textContent = "文書を待っています";
