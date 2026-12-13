import { existsSync, readFileSync, readdirSync } from "node:fs";
import { resolve } from "node:path";
import { expect, type Page } from "@playwright/test";
import { repositoryRoot, urls } from "./environment.ts";
import type { RgbaImage } from "./png.ts";


export type MapPoint = { x: number; y: number };
export type CanvasView = { centre: MapPoint; pointsPerMm: number; cssWidth: number; cssHeight: number };
export type LayerJson = {
  id: string;
  generation: number;
  opacity: number;
  blend: string;
  whitening: string;
  content: { kind: string; underlay?: string; positions?: [number, number] | null; scene?: { name: string; request: { kind: string } } };
};
export type Opened = { layers: LayerJson[]; requests: number; building: boolean; scenesBuilt: number; liveWorkers: number };
export type FrameStats = { layersDrawn: number; layersSkipped: number; drawn: string[]; whiteRedraw: "none" | "full" | "partial"; whitePixels: number };
export type Counters = { markLayersMade: number; meshesMade: number; meshesMadeByUnderlay: Record<string, number>; meshNames: string[] };
export type Rendered = { pixels: string; digest: string; frame: FrameStats; counters: Counters };
export type WhiteJson = { opacity: number; generation: number; change: { since: number; bounds: [number, number, number, number] | null } | null; bounds: [number, number, number, number] | null } | null;
export type RenderRequest = { centre: MapPoint; pixelsPerMm: number; width: number; height: number; withoutText?: boolean; digest?: boolean };
export type HandMadeWhite = { rings: number[][]; opacity: number; generation: number; change: { since: number; bounds: [number, number, number, number] | null } | null };
export type HandMadeLayer = { opacity: number; blend: "normal" | "multiply"; whitening: "none" | "dimmedInWhite" | "onlyInWhite"; shapes: { rect: [number, number, number, number]; color: [number, number, number, number]; multiply?: boolean }[] };
export type HandMadeRequest = { width: number; height: number; centre?: MapPoint; pixelsPerMm?: number; layers: HandMadeLayer[]; white?: HandMadeWhite | null; digest?: boolean };
export type SceneRecord = { name: string; centre: [number, number]; pixelsPerMm: number; size: [number, number]; projectSHA256: string };

type CanvasCheckApi = {
  open(request: { project: string; files: Record<string, string>; course: string | null; overview: boolean; leavesCourse?: boolean; stage: number | null; randomIds?: boolean }): Promise<Opened>;
  project(): string;
  relayer(): Promise<Opened>;
  render(request: RenderRequest): Promise<Rendered>;
  renderHandMade(request: HandMadeRequest): Promise<{ pixels: string; digest: string; frame: FrameStats }>;
  renderVisible(view: CanvasView): { ratio: number; width: number; height: number; pixels: string };
  pressAtMap(point: MapPoint, tolerance: number, kind: "click" | "hover" | "hits"): Promise<string>;
  pressAtScreen(view: CanvasView, screen: MapPoint, kind: "click" | "hover" | "hits"): Promise<{ point: MapPoint; report: string }>;
  white(): WhiteJson;
  lightensWhite(): boolean;
  customTexts(): CustomText[];
  underlayGeneration(id: string): number;
  dragAtScreen(view: CanvasView, from: MapPoint, to: MapPoint, steps: number, read: RenderRequest): Promise<{ outcome: string; seen: { white: WhiteJson; lightens: boolean; rendered: Rendered }[] }>;
  setWhiteOpacity(course: string, percent: number): Promise<Opened>;
  addWhiteRectangle(course: string, rect: [number, number, number, number]): Promise<Opened>;
  moveCourseControl(course: string, index: number, dx: number, dy: number): Promise<Opened>;
  dropNorthLineSymbols(underlay: string): Promise<Opened>;
  moveUnderlay(underlay: string, dx: number, dy: number, read: RenderRequest): Promise<{ during: Rendered; drewWhileBuilding: boolean; opened: Opened; meshes: string[] }>;
  liveMeshes(): string[];
  setDisplay(underlay: string, dimPercent: number, grayscale: boolean): Promise<Opened>;
  setPurpleBlend(underlay: string, multiply: boolean, reload: boolean): Promise<Opened>;
  setLowerPurplePosition(underlay: string, position: number | null, reload: boolean): Promise<Opened>;
  liveWorkers(): number;
  numberBoxes(): number[];
  mapPoint(view: CanvasView, screen: MapPoint): MapPoint;
  usePrintAreaTool(on: boolean): void;
  useAddTool(kind: "start" | "control" | "finish"): void;
  hoverWithoutHits(point: MapPoint, tolerance: number): string;
  snapshot(): string;
  japaneseFontLoads(): number;
  overlayItems(view: CanvasView, options?: OverlayOptions): Promise<OverlayItemJson[]>;
  renderOverlay(view: CanvasView, options?: OverlayOptions): Promise<{ ratio: number; width: number; height: number; kinds: string[]; pixels: string }>;
  sheets(): { id: string; windows: string[] }[];
  showPaper(sheet: string, window: string | null): Promise<Opened>;
  showMapView(): Promise<Opened>;
  selectWindow(sheet: string, window: string | null): Promise<Opened>;
  paperNoticeTags(pointsPerMm: number): { text: string; placement: string; rect: [number, number, number, number]; windowRect: [number, number, number, number] }[];
  setStage(stage: number): Promise<Opened>;
  windowTags(pointsPerMm: number): { text: string; rect: [number, number, number, number]; selected: boolean }[];
};

export type OverlayOptions = { hover?: MapPoint; findings?: MapPoint[] };
export type OverlayCommandJson = [string, ...number[]];
export type OverlayPartJson = { anchor: [number, number] | null; d: OverlayCommandJson[] };
export type OverlayItemJson = {
  kind: string;
  parts: OverlayPartJson[];
  fill: { color: [number, number, number, number]; rule: string } | null;
  stroke: { color: [number, number, number, number]; width: number; dash: number[]; round: boolean } | null;
  clipOut: OverlayPartJson[];
};

export type CustomText = {
  object: string;
  anchor: [number, number];
  alignmentFactor: number;
  lineSpacing: number;
  rotationDegrees: number;
  color: [number, number, number, number];
  lines: { width: number; size: number; glyphs: number }[];
};

declare global {
  interface Window {
    omstrCanvasCheck: CanvasCheckApi;
  }
}

export const coursePaint = resolve(repositoryRoot, "fixtures/course-paint");
export const canvasUnmasked = resolve(repositoryRoot, "fixtures/canvas-unmasked");
export const canvasScenes = resolve(repositoryRoot, "fixtures/canvas-scenes");

export function halveTheWindowSizesDdcd252Saves(project: Buffer): Buffer {
  const event = JSON.parse(project.toString("utf8"));
  const visit = (value: unknown): void => {
    if (Array.isArray(value)) {
      value.forEach(visit);
      return;
    }
    if (!value || typeof value !== "object") return;
    const record = value as Record<string, unknown>;
    if (Array.isArray(record.sections)) {
      for (const section of record.sections as Record<string, unknown>[]) {
        const radius = section.radius as { value: number } | undefined;
        if (section.style === "window" && radius && typeof radius.value === "number") radius.value /= 2;
      }
    }
    Object.values(record).forEach(visit);
  };
  visit(event);
  return Buffer.from(JSON.stringify(event));
}

export function sceneInput(folder: string) {
  const files: Record<string, string> = {};
  for (const name of readdirSync(folder)) if (name.startsWith("synthetic.")) files[name] = readFileSync(resolve(folder, name)).toString("base64");
  return { project: halveTheWindowSizesDdcd252Saves(readFileSync(resolve(folder, "project.json"))).toString("base64"), files };
}

export type SwiftScene = { course: string | null; courseDisplay: "variation" | "overview"; stage: number; courseItems?: { boundingBox: [number, number, number, number] | null; owner?: { kind: string } }[] };

export function swiftScene(name: string): SwiftScene | null {
  const path = resolve(coursePaint, `${name}.json`);
  return existsSync(path) ? (JSON.parse(readFileSync(path, "utf8")) as SwiftScene) : null;
}

export async function openCanvasCheck(page: Page) {
  await page.goto(`${urls.devWithoutMaps}/canvas-check.html`);
  await expect(page.getByTestId("canvas-check-status")).toHaveAttribute("data-ready", "true", { timeout: 120_000 });
}

export async function openScene(page: Page, folder: string, show: { course: string | null; overview: boolean; leavesCourse?: boolean; stage: number | null }) {
  const input = sceneInput(folder);
  return page.evaluate((request) => window.omstrCanvasCheck.open(request), { ...input, ...show });
}

export function decodeRendered(pixels: string, width: number, height: number): RgbaImage {
  return { width, height, data: new Uint8Array(Buffer.from(pixels, "base64")) };
}

export type PixelRect = { minX: number; minY: number; maxX: number; maxY: number };

export function pixelRect(box: [number, number, number, number], record: SceneRecord, grow = 0): PixelRect {
  const [minX, minY, maxX, maxY] = box;
  const [cx, cy] = record.centre;
  const [width, height] = record.size;
  const s = record.pixelsPerMm;
  return {
    minX: Math.floor(width / 2 + (minX - cx) * s) - grow,
    maxX: Math.ceil(width / 2 + (maxX - cx) * s) + grow,
    minY: Math.floor(height / 2 - (maxY - cy) * s) - grow,
    maxY: Math.ceil(height / 2 - (minY - cy) * s) + grow,
  };
}

export function numberRects(rustBoxes: number[], swift: SwiftScene | null, record: SceneRecord): PixelRect[] {
  const rects: PixelRect[] = [];
  for (let at = 0; at < rustBoxes.length; at += 5) {
    const [index, minX, minY, maxX, maxY] = rustBoxes.slice(at, at + 5);
    let box: [number, number, number, number] = [minX, minY, maxX, maxY];
    const other = swift?.courseItems?.[index]?.boundingBox;
    if (other) box = [Math.min(minX, other[0]), Math.min(minY, other[1]), Math.max(maxX, other[0] + other[2]), Math.max(maxY, other[1] + other[3])];
    rects.push(pixelRect(box, record));
  }
  return rects;
}

export function blankOut(image: RgbaImage, rects: readonly PixelRect[]): RgbaImage {
  const data = new Uint8Array(image.data);
  for (const rect of rects) {
    for (let y = Math.max(0, rect.minY); y < Math.min(image.height, rect.maxY); y++) {
      for (let x = Math.max(0, rect.minX); x < Math.min(image.width, rect.maxX); x++) data.set([255, 255, 255, 255], (y * image.width + x) * 4);
    }
  }
  return { width: image.width, height: image.height, data };
}

export function showOf(name: string, swift: SwiftScene | null): { course: string | null; overview: boolean; leavesCourse?: boolean; stage: number | null } {
  if (swift) return { course: name === "no-course" ? "A" : swift.course, overview: swift.courseDisplay === "overview", leavesCourse: name === "no-course", stage: swift.stage };
  const view = name.endsWith("overview-RA") ? { course: "RA", overview: true } : name.endsWith("variation-RA") ? { course: "RA", overview: false } : { course: "A", overview: false };
  return { ...view, stage: null };
}
