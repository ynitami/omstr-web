import { existsSync, readFileSync, readdirSync } from "node:fs";
import { resolve } from "node:path";
import { expect, type Page } from "@playwright/test";
import { repositoryRoot, urls } from "./environment.ts";
import type { RgbaImage } from "./png.ts";

export const TAG_WIDTH_SHARE_LIMIT = 0.15;
export const CUSTOM_TEXT_GROW_PIXELS = 3;

export type MapPoint = { x: number; y: number };
export type CanvasView = { centre: MapPoint; pointsPerMm: number; cssWidth: number; cssHeight: number };
export type LayerJson = { id: string; generation: number; opacity: number; blend: string; whitening: string; content: { kind: string; positions?: [number, number] | null } };
export type Opened = { layers: LayerJson[]; requests: number; liveWorkers: number };
export type Rendered = { pixels: string; frame: { layersDrawn: number; layersSkipped: number }; counters: { markLayersMade: number; meshesMade: number } };
export type SceneRecord = { name: string; centre: [number, number]; pixelsPerMm: number; size: [number, number]; projectSHA256: string };

type CanvasCheckApi = {
  open(request: { project: string; files: Record<string, string>; course: string | null; overview: boolean; stage: number | null }): Promise<Opened>;
  render(request: { centre: MapPoint; pixelsPerMm: number; width: number; height: number }): Rendered;
  renderHandMade(request: { width: number; height: number; layers: unknown[] }): { pixels: string; frame: { layersDrawn: number; layersSkipped: number } };
  renderVisible(view: CanvasView): { ratio: number; width: number; height: number; pixels: string };
  pressAtMap(point: MapPoint, tolerance: number, kind: "click" | "hover" | "hits"): string;
  pressAtScreen(view: CanvasView, screen: MapPoint, kind: "click" | "hover" | "hits"): { point: MapPoint; report: string };
  numberBoxes(): number[];
  mapPoint(view: CanvasView, screen: MapPoint): MapPoint;
  usePrintAreaTool(on: boolean): void;
  hoverWithoutHits(point: MapPoint, tolerance: number): string;
  snapshot(): string;
  japaneseFontLoads(): number;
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
  await expect(page.getByTestId("canvas-check-status")).toHaveAttribute("data-ready", "true");
}

export async function openScene(page: Page, folder: string, show: { course: string | null; overview: boolean; stage: number | null }) {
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

export function showOf(name: string, swift: SwiftScene | null): { course: string | null; overview: boolean; stage: number | null } {
  if (swift) return { course: name === "no-course" ? "A" : swift.course, overview: swift.courseDisplay === "overview", stage: swift.stage };
  const view = name.endsWith("overview-RA") ? { course: "RA", overview: true } : name.endsWith("variation-RA") ? { course: "RA", overview: false } : { course: "A", overview: false };
  return { ...view, stage: null };
}
