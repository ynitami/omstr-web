import init, { area_triangles_of_rings, CanvasProbe, CanvasSession } from "../pkg/omstr_wasm.js";
import { liveWorkerCount } from "../heavy/runInWorker";
import { fetchJapaneseFonts } from "../fonts/japaneseFonts";
import { OffscreenTarget, readTopDown, type CompositeLayer, type FrameView, type LayerBlend, type LayerWhitening, type WhiteSource } from "../canvas/compositor";
import { backingSize, mapPoint, pickTolerance, screenPoint, type CanvasView, type MapPoint, type ScreenPoint } from "../canvas/coordinates";
import { MapRenderer, underlaysOf, type WhiteJson } from "../canvas/mapRenderer";
import { paintOverlay } from "../canvas/overlayPainter";

type OpenRequest = { project: string; files: Record<string, string>; course: string | null; overview: boolean; leavesCourse?: boolean; stage: number | null; randomIds?: boolean };
type RenderRequest = { centre: MapPoint; pixelsPerMm: number; width: number; height: number; withoutText?: boolean; digest?: boolean };
type HandMadeWhite = { rings: number[][]; opacity: number; generation: number; change: WhiteSource["change"] };
type PressKind = "click" | "hover" | "hits";
type HandMadeShape = { rect: [number, number, number, number]; color: [number, number, number, number]; multiply?: boolean };
type HandMadeLayer = { opacity: number; blend: LayerBlend; whitening: LayerWhitening; shapes: HandMadeShape[] };
type HandMadeRequest = { width: number; height: number; centre?: MapPoint; pixelsPerMm?: number; layers: HandMadeLayer[]; white?: HandMadeWhite | null; digest?: boolean };

const status = document.querySelector<HTMLParagraphElement>("[data-testid=canvas-check-status]")!;
const visible = document.querySelector<HTMLCanvasElement>("[data-testid=canvas-check-canvas]")!;
const overlayCanvas = document.querySelector<HTMLCanvasElement>("[data-testid=canvas-check-overlay]")!;

const renderer = await MapRenderer.start(() => document.createElement("canvas"), fetchJapaneseFonts);
const { gl, compositor } = renderer;
let session: CanvasSession | null = null;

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
  if (!session) throw new Error("文書を開いていません");
  return { session, scene: renderer.scene };
}

async function open(request: OpenRequest) {
  session?.free();
  session = request.randomIds ? new CanvasSession(fromBase64(request.project)) : CanvasProbe.session_with_counting_ids(fromBase64(request.project));
  renderer.begin();
  for (const underlay of underlaysOf(session)) {
    const name = underlay.relativePath.split("/").pop()!;
    const base64 = request.files[name];
    if (!base64) throw new Error(`下絵のファイル ${name} がありません`);
    if (underlay.kind === "ocad") await renderer.addOcadUnderlay(session, underlay.id, fromBase64(base64));
    else await renderer.addRasterUnderlay(session, underlay, fromBase64(base64).buffer);
  }
  session.show(request.course ?? undefined, request.overview);
  if (request.leavesCourse) session.show(undefined, request.overview);
  if (request.stage !== null) session.set_stage(request.stage);
  await renderer.useJapaneseFontsIfMissing(session);
  return relayer();
}

async function relayer() {
  const { session } = current();
  await renderer.relayer(session);
  const layers = renderer.layers;
  status.textContent = `層 ${layers.length}`;
  return { layers, requests: session.hidden_scene_requests(), building: session.is_building_hidden_symbols(), scenesBuilt: renderer.scenesBuilt, liveWorkers: liveWorkerCount() };
}

function draw(view: FrameView, destination: WebGLFramebuffer | null) {
  renderer.draw(current().session, view, destination);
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

function overlayItems(view: CanvasView, options: OverlayOptions = {}) {
  return renderer.overlayItems(current().session, view, options.hover ?? null, options.findings ?? []);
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
    renderer.refreshWhite(session);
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

async function moveUnderlay(underlay: string, dx: number, dy: number, read: RenderRequest) {
  CanvasProbe.move_underlay(current().session, underlay, dx, dy);
  let relayered = false;
  const relayering = relayer().then((opened) => {
    relayered = true;
    return opened;
  });
  await new Promise((resolve) => setTimeout(resolve, 0));
  const drewWhileBuilding = !relayered;
  const during = await render(read);
  const opened = await relayering;
  return { during, drewWhileBuilding, opened, meshes: [...current().scene.meshes.keys()] };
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
  moveUnderlay,
  liveMeshes: () => [...current().scene.meshes.keys()],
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
  japaneseFontLoads: () => renderer.japaneseFontLoads,
  webglStartAttempts: () => renderer.webglStartAttempts,
};

declare global {
  interface Window {
    omstrCanvasCheck: Record<string, unknown>;
  }
}

status.dataset.ready = "true";
status.textContent = "文書を待っています";
