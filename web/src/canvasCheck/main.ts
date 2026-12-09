import init, { area_triangles_of_rings, CanvasProbe, CanvasSession } from "../pkg/omstr_wasm.js";
import { textureTileLimit, UnderlayRenderer } from "../bench/underlayRenderer";
import { openUnderlay } from "../heavy/underlays";
import type { AffineFields } from "../heavy/protocol";
import { liveWorkerCount } from "../heavy/runInWorker";
import { fetchJapaneseFonts } from "../fonts/japaneseFonts";
import { CanvasCompositor, OffscreenTarget, readTopDown, type CompositeLayer, type FrameView, type LayerBlend, type LayerWhitening, type WhiteSource } from "../canvas/compositor";
import { backingSize, mapPoint, pickTolerance, screenPoint, type CanvasView, type MapPoint, type ScreenPoint } from "../canvas/coordinates";
import { LayerScene, sampleBaseLevel, type LayerJson } from "../canvas/layerScene";
import { buildMissingScenes, loadOcadUnderlay } from "../canvas/underlayScenes";
import { paintOverlay, type OverlayItem } from "../canvas/overlayPainter";

type UnderlayInfo = { id: string; kind: "ocad" | "pdf" | "image"; relativePath: string; pixelsPerMillimetre: number | null; toReference: AffineFields; dimPercent: number; grayscale: boolean };
type OpenRequest = { project: string; files: Record<string, string>; course: string | null; overview: boolean; leavesCourse?: boolean; stage: number | null; randomIds?: boolean };
type RenderRequest = { centre: MapPoint; pixelsPerMm: number; width: number; height: number; withoutText?: boolean; digest?: boolean };
type WhiteJson = { opacity: number; generation: number; change: WhiteSource["change"]; bounds: [number, number, number, number] | null } | null;
type HandMadeWhite = { rings: number[][]; opacity: number; generation: number; change: WhiteSource["change"] };
type PressKind = "click" | "hover" | "hits";
type HandMadeShape = { rect: [number, number, number, number]; color: [number, number, number, number]; multiply?: boolean };
type HandMadeLayer = { opacity: number; blend: LayerBlend; whitening: LayerWhitening; shapes: HandMadeShape[] };
type HandMadeRequest = { width: number; height: number; centre?: MapPoint; pixelsPerMm?: number; layers: HandMadeLayer[]; white?: HandMadeWhite | null; digest?: boolean };

const status = document.querySelector<HTMLParagraphElement>("[data-testid=canvas-check-status]")!;
const visible = document.querySelector<HTMLCanvasElement>("[data-testid=canvas-check-canvas]")!;
const overlayCanvas = document.querySelector<HTMLCanvasElement>("[data-testid=canvas-check-overlay]")!;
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
let ocadBytes = new Map<string, Uint8Array>();
let scenesBuilt = 0;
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

async function digestOf(bytes: Uint8Array) {
  const hash = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes as Uint8Array<ArrayBuffer>));
  return [...hash].map((byte) => byte.toString(16).padStart(2, "0")).join("");
}

function current() {
  if (!session || !scene) throw new Error("文書を開いていません");
  return { session, scene };
}

async function open(request: OpenRequest) {
  session?.free();
  session = request.randomIds ? new CanvasSession(fromBase64(request.project)) : CanvasProbe.session_with_counting_ids(fromBase64(request.project));
  scene = new LayerScene(compositor, underlayRenderer);
  ocadBytes = new Map();
  scenesBuilt = 0;
  compositor.setWhite(null);
  const underlays = JSON.parse(session.underlays()) as UnderlayInfo[];
  for (const underlay of underlays) {
    const name = underlay.relativePath.split("/").pop()!;
    const base64 = request.files[name];
    if (!base64) throw new Error(`下絵のファイル ${name} がありません`);
    if (underlay.kind === "ocad") {
      const bytes = fromBase64(base64);
      await loadOcadUnderlay(session, scene, underlay.id, bytes);
      ocadBytes.set(underlay.id, bytes);
      scenesBuilt++;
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
  if (request.leavesCourse) session.show(undefined, request.overview);
  if (request.stage !== null) session.set_stage(request.stage);
  if (lacksGlyphs(session)) await useJapaneseFonts(session);
  return relayer();
}

let japaneseFontsInUse: CanvasSession | null = null;

async function useJapaneseFonts(session: CanvasSession) {
  if (japaneseFontsInUse === session) return;
  const fonts = await fetchJapaneseFonts();
  session.use_japanese_fonts(fonts.regular.bytes, fonts.bold.bytes);
  japaneseFontsInUse = session;
  japaneseFontLoads++;
}

function lacksGlyphs(session: CanvasSession) {
  try {
    session.window_tags(1);
    session.split_tags(1);
    CanvasProbe.hits(session, 0, 0, 1);
    for (const layer of JSON.parse(session.layers()) as LayerJson[]) if (layer.content.kind === "marks") session.layer_marks(layer.id, false).free();
    return session.custom_missing_glyphs() > 0;
  } catch (error) {
    if (String(error).includes("Missing") || String(error).includes("字形の無い字")) return true;
    throw error;
  }
}

function whiteOf(session: CanvasSession): WhiteSource | null {
  const white = JSON.parse(session.white()) as WhiteJson;
  return white ? { opacity: white.opacity, generation: white.generation, change: white.change, triangles: session.white_triangles() } : null;
}

async function relayer() {
  const { session, scene } = current();
  const building = await buildMissingScenes(session, scene, ocadBytes);
  layers = building.layers;
  scenesBuilt += building.scenesBuilt;
  compositor.setWhite(whiteOf(session));
  status.textContent = `層 ${layers.length}`;
  return { layers, requests: session.hidden_scene_requests(), building: session.is_building_hidden_symbols(), scenesBuilt, liveWorkers: liveWorkerCount() };
}

function draw(view: FrameView, destination: WebGLFramebuffer | null) {
  const { session, scene } = current();
  compositor.render(view, scene.layers(session, layers), destination);
}

async function render(request: RenderRequest) {
  const target = new OffscreenTarget(gl, request.width, request.height);
  const { scene } = current();
  try {
    scene.withoutText = request.withoutText ?? false;
    draw({ centre: request.centre, pixelsPerMm: request.pixelsPerMm, width: request.width, height: request.height }, target.framebuffer);
    const pixels = target.readTopDown();
    const counters = { ...scene.counters, meshesMadeByUnderlay: { ...scene.counters.meshesMadeByUnderlay }, meshNames: [...scene.counters.meshNames] };
    return { pixels: request.digest ? "" : toBase64(pixels), digest: await digestOf(pixels), frame: compositor.lastFrame, counters };
  } finally {
    scene.withoutText = false;
    target.dispose();
  }
}

function handMadeWhite(white: HandMadeWhite): WhiteSource {
  const points = white.rings.flat();
  const lengths = white.rings.map((ring) => ring.length / 2);
  return { opacity: white.opacity, generation: white.generation, change: white.change, triangles: area_triangles_of_rings(Float64Array.from(points), Uint32Array.from(lengths)) };
}

async function renderHandMade(request: HandMadeRequest) {
  if (request.white !== undefined) compositor.setWhite(request.white ? handMadeWhite(request.white) : null);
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
    const pixelsPerMm = request.pixelsPerMm ?? 1;
    const centre = request.centre ?? { x: request.width / 2, y: request.height / 2 };
    compositor.render({ centre, pixelsPerMm, width: request.width, height: request.height }, layers, target.framebuffer);
    const pixels = target.readTopDown();
    return { pixels: request.digest ? "" : toBase64(pixels), digest: await digestOf(pixels), frame: compositor.lastFrame };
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

type OverlayOptions = { hover?: MapPoint; findings?: MapPoint[] };

function viewport(view: CanvasView): [number, number, number, number] {
  const halfWidth = view.cssWidth / 2 / view.pointsPerMm;
  const halfHeight = view.cssHeight / 2 / view.pointsPerMm;
  return [view.centre.x - halfWidth, view.centre.y - halfHeight, view.centre.x + halfWidth, view.centre.y + halfHeight];
}

async function overlayItems(view: CanvasView, options: OverlayOptions = {}) {
  const { session } = current();
  const hover = options.hover ? [options.hover.x, options.hover.y] : [];
  const findings = (options.findings ?? []).flatMap((point) => [point.x, point.y]);
  const read = () => JSON.parse(session.overlay(view.pointsPerMm, viewport(view), new Float64Array(hover), new Float64Array(findings))) as OverlayItem[];
  try {
    return read();
  } catch (error) {
    if (!String(error).includes("字形の無い字")) throw error;
    await useJapaneseFonts(session);
    return read();
  }
}

async function renderOverlay(view: CanvasView, options: OverlayOptions = {}) {
  const ratio = window.devicePixelRatio;
  const backing = backingSize(view, ratio);
  overlayCanvas.style.width = `${view.cssWidth}px`;
  overlayCanvas.style.height = `${view.cssHeight}px`;
  overlayCanvas.width = backing.width;
  overlayCanvas.height = backing.height;
  const items = await overlayItems(view, options);
  const context = overlayCanvas.getContext("2d")!;
  paintOverlay(context, view, ratio, items);
  const read = context.getImageData(0, 0, backing.width, backing.height).data;
  return { ratio, width: backing.width, height: backing.height, kinds: items.map((item) => item.kind), pixels: toBase64(new Uint8Array(read.buffer)) };
}

async function pressAtMap(point: MapPoint, tolerance: number, kind: PressKind) {
  const { session } = current();
  const report = kind === "click" ? CanvasProbe.click(session, point.x, point.y, tolerance) : kind === "hover" ? CanvasProbe.hover(session, point.x, point.y, tolerance) : CanvasProbe.hits(session, point.x, point.y, tolerance);
  if (kind === "click") await relayer();
  return report;
}

async function pressAtScreen(view: CanvasView, screen: ScreenPoint, kind: PressKind) {
  const point = mapPoint(view, screen);
  return { point, report: await pressAtMap(point, pickTolerance(view), kind) };
}

async function dragAtScreen(view: CanvasView, from: ScreenPoint, to: ScreenPoint, steps: number, during: (step: number) => Promise<unknown>) {
  const { session } = current();
  const start = mapPoint(view, from);
  session.press_down(start.x, start.y, pickTolerance(view));
  const seen: unknown[] = [];
  for (let step = 1; step <= steps; step++) {
    const point = mapPoint(view, { x: from.x + ((to.x - from.x) * step) / steps, y: from.y + ((to.y - from.y) * step) / steps });
    session.press_moved(point.x, point.y);
    compositor.setWhite(whiteOf(session));
    seen.push(await during(step));
  }
  const outcome = CanvasProbe.press_up(session);
  await relayer();
  return { outcome, seen };
}

async function changeUnderlay(change: (session: CanvasSession) => void, options: { reload: boolean; underlay: string; forgetScenes: boolean }) {
  const { session, scene } = current();
  change(session);
  if (options.reload) session.reload_underlay(options.underlay);
  if (options.forgetScenes) scene.forgetUnderlay(options.underlay);
  return relayer();
}

function edited(edit: (session: CanvasSession) => void) {
  edit(current().session);
  return relayer();
}

window.omstrCanvasCheck = {
  open,
  white: () => JSON.parse(current().session.white()) as WhiteJson,
  lightensWhite: () => current().session.lightens_white(),
  customTexts: () => JSON.parse(current().session.custom_texts()),
  underlayGeneration: (id: string) => Number(current().session.underlay_generation(id)),
  dragAtScreen: (view: CanvasView, from: ScreenPoint, to: ScreenPoint, steps: number, read: RenderRequest) =>
    dragAtScreen(view, from, to, steps, async () => ({ white: JSON.parse(current().session.white()) as WhiteJson, lightens: current().session.lightens_white(), rendered: await render(read) })),
  setDisplay: (underlay: string, dimPercent: number, grayscale: boolean) =>
    changeUnderlay((session) => session.set_display(underlay, dimPercent, grayscale), { reload: false, underlay, forgetScenes: true }),
  setPurpleBlend: (underlay: string, multiply: boolean, reload: boolean) =>
    changeUnderlay((session) => session.set_purple_blend(underlay, multiply), { reload, underlay, forgetScenes: false }),
  setLowerPurplePosition: (underlay: string, position: number | null, reload: boolean) =>
    changeUnderlay((session) => session.set_lower_purple_position(underlay, position ?? undefined), { reload, underlay, forgetScenes: false }),
  setWhiteOpacity: (course: string, percent: number) => edited((session) => session.set_white_opacity(course, percent)),
  addWhiteRectangle: (course: string, [minX, minY, maxX, maxY]: [number, number, number, number]) => edited((session) => CanvasProbe.add_white_rectangle(session, course, minX, minY, maxX, maxY)),
  moveCourseControl: (course: string, index: number, dx: number, dy: number) => edited((session) => CanvasProbe.move_course_control(session, course, index, dx, dy)),
  dropNorthLineSymbols: (underlay: string) => edited((session) => CanvasProbe.drop_north_line_symbols(session, underlay)),
  relayer,
  render,
  renderHandMade,
  renderVisible,
  overlayItems,
  renderOverlay,
  sheets: () => JSON.parse(current().session.sheets()) as { id: string; windows: string[] }[],
  showPaper: (sheet: string, window: string | null) => edited((session) => session.show_paper(sheet, window ?? undefined)),
  showMapView: () => edited((session) => session.show_map_view()),
  selectWindow: (sheet: string, window: string | null) => edited((session) => session.select_window(sheet, window ?? undefined)),
  paperNoticeTags: (pointsPerMm: number) => JSON.parse(current().session.paper_notice_tags(pointsPerMm)),
  setStage: (stage: number) => edited((session) => session.set_stage(stage)),
  pressAtMap,
  pressAtScreen,
  mapPoint,
  screenPoint,
  numberBoxes: () => [...current().session.number_boxes()],
  windowTags: (pointsPerMm: number) => JSON.parse(current().session.window_tags(pointsPerMm)),
  splitTags: (pointsPerMm: number) => JSON.parse(current().session.split_tags(pointsPerMm)),
  hoverWithoutHits: (point: MapPoint, tolerance: number) => CanvasProbe.hover_without_hits(current().session, point.x, point.y, tolerance),
  usePrintAreaTool: (on: boolean) => current().session.use_print_area_tool(on),
  useAddTool: (kind: "start" | "control" | "finish") => current().session.use_add_tool(kind),
  snapshot: () => CanvasProbe.snapshot(current().session),
  project: () => toBase64(current().session.project()),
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
