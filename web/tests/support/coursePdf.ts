import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, type Page } from "@playwright/test";
import { testOutDir, urls } from "./environment.ts";
import { BLOCK, blockDiffers, EDGE_FREE_THRESHOLD, BLOCK_THRESHOLD, isFlatAround, pixelDiffers, type Judgement } from "./pixelJudge.ts";
import { decodePng, type RgbaImage } from "./png.ts";

export const coursePdf = resolve(import.meta.dirname, "../../../fixtures/course-pdf");
export const PIXELS_PER_MM = 200 / 25.4;
export const POINTS_PER_MM = 72 / 25.4;
export const PDF_PIXEL_THRESHOLD = 0.015;
export const TEXT_GROW_PIXELS = 3;
export const TEXT_SHARE_LIMIT = 0.03;
export const NON_WHITE_BELOW = 250;

export type PaperRect = [number, number, number, number];
export type PageRecord = {
  title: string;
  mediaBox: [number, number, number, number];
  paperSize: [number, number];
  printArea: PaperRect;
  printAreaOnPaper: PaperRect;
  canonicalToPaper: [number, number, number, number, number, number];
  paperPerCanonical: number;
  discs: { owner: string; centre: [number, number]; radius: number }[];
  numbers: { owner: string; box: PaperRect }[];
  fonts: string[];
  png: string;
  label?: { text: string; origin: [number, number]; size: [number, number] };
};
export type Pages = { kind: "course"; course: string } | { kind: "variations"; course: string; limit: number } | { kind: "team"; class: string; team: number };
export type SceneRecord = {
  scene: string;
  underlay: { kind: "image" | "ocad-insert" | "ocad-multiply"; file: string; sha256: string };
  bundle: Pages;
  frame: { name: string; width: number; height: number };
  groups: string[];
  pages: PageRecord[];
};
export type TextItem = { page: number; text: string; transform: number[]; width: number; height: number; font: string };
export type PixelRect = { minX: number; minY: number; maxX: number; maxY: number };

export type Drawing = { page: number; textFills: string[]; fills: string[]; strokes: string[]; states: string[]; images: number; filledPaths: number; strokedPaths: number; forms: number };

type PdfCheckApi = {
  drawing(pdf: string): Promise<Drawing[]>;
  raster(request: { pdf: string; page: number; pixelsPerMm: number; paper?: PaperRect }): Promise<{ width: number; height: number; pixels: string }>;
  text(pdf: string): Promise<TextItem[]>;
  pages(pdf: string): Promise<{ page: number; view: number[] }[]>;
};

declare global {
  interface Window {
    omstrPdfCheck: PdfCheckApi;
  }
}

export const sceneList = JSON.parse(readFileSync(resolve(coursePdf, "scenes.json"), "utf8")) as { scenes: string[]; groups: Record<string, string[]> };

export function sceneRecord(name: string): SceneRecord {
  return JSON.parse(readFileSync(resolve(coursePdf, `${name}.json`), "utf8")) as SceneRecord;
}

export function swiftPdf(name: string) {
  return readFileSync(resolve(coursePdf, name, "swift.pdf"));
}

export function swiftPng(name: string, page: PageRecord): RgbaImage {
  return decodePng(readFileSync(resolve(coursePdf, name, page.png)));
}

export function frameOnPaper(record: SceneRecord, page: PageRecord): PaperRect {
  const [paperWidth, paperHeight] = page.paperSize;
  return [(paperWidth - record.frame.width) / 2, (paperHeight - record.frame.height) / 2, record.frame.width, record.frame.height];
}

export function isA5(record: SceneRecord) {
  return record.frame.name.startsWith("a5");
}

export async function openPdfCheck(page: Page) {
  await page.goto(`${urls.devWithoutMaps}/pdf-check.html`);
  await expect(page.getByTestId("pdf-check-status")).toHaveAttribute("data-ready", "true", { timeout: 120_000 });
}

export async function rasterize(page: Page, pdf: Uint8Array, pageNumber: number, paper?: PaperRect): Promise<RgbaImage> {
  const result = await page.evaluate((request) => window.omstrPdfCheck.raster(request), {
    pdf: Buffer.from(pdf).toString("base64"),
    page: pageNumber,
    pixelsPerMm: PIXELS_PER_MM,
    paper,
  });
  return { width: result.width, height: result.height, data: new Uint8Array(Buffer.from(result.pixels, "base64")) };
}

export async function textOf(page: Page, pdf: Uint8Array): Promise<TextItem[]> {
  return page.evaluate((data) => window.omstrPdfCheck.text(data), Buffer.from(pdf).toString("base64"));
}

export function cropped(image: RgbaImage, rect: PixelRect): RgbaImage {
  const width = rect.maxX - rect.minX;
  const height = rect.maxY - rect.minY;
  const data = new Uint8Array(width * height * 4);
  for (let y = 0; y < height; y++) data.set(image.data.subarray(((rect.minY + y) * image.width + rect.minX) * 4, ((rect.minY + y) * image.width + rect.maxX) * 4), y * width * 4);
  return { width, height, data };
}

export function paperRectToPixels(rect: PaperRect, pageHeightMm: number, origin: [number, number] = [0, 0], grow = 0): PixelRect {
  const [x, y, width, height] = rect;
  const left = (x - origin[0]) * PIXELS_PER_MM;
  const top = (pageHeightMm - (y - origin[1]) - height) * PIXELS_PER_MM;
  return { minX: Math.floor(left) - grow, minY: Math.floor(top) - grow, maxX: Math.ceil(left + width * PIXELS_PER_MM) + grow, maxY: Math.ceil(top + height * PIXELS_PER_MM) + grow };
}

export function textRectOnPage(item: TextItem, pageHeightPoints: number, grow: number): PixelRect {
  const [a, b, c, d, e, f] = item.transform;
  const height = Math.hypot(c, d) || item.height;
  const ascent = height;
  const corners = [
    [e, f - height * 0.25],
    [e + item.width * (a / (Math.hypot(a, b) || 1)), f - height * 0.25 + item.width * (b / (Math.hypot(a, b) || 1))],
    [e, f + ascent],
    [e + item.width * (a / (Math.hypot(a, b) || 1)), f + ascent + item.width * (b / (Math.hypot(a, b) || 1))],
  ];
  const xs = corners.map(([x]) => (x / POINTS_PER_MM) * PIXELS_PER_MM);
  const ys = corners.map(([, y]) => ((pageHeightPoints - y) / POINTS_PER_MM) * PIXELS_PER_MM);
  return { minX: Math.floor(Math.min(...xs)) - grow, minY: Math.floor(Math.min(...ys)) - grow, maxX: Math.ceil(Math.max(...xs)) + grow, maxY: Math.ceil(Math.max(...ys)) + grow };
}

export type PdfJudgement = Judgement & { counted: number; excluded: number; excludedShare: number; excludedShareOfPrintArea: number };

function nonWhite(image: RgbaImage, index: number) {
  const offset = index * 4;
  return image.data[offset] < NON_WHITE_BELOW || image.data[offset + 1] < NON_WHITE_BELOW || image.data[offset + 2] < NON_WHITE_BELOW;
}

function inside(rect: PixelRect, x: number, y: number) {
  return x >= rect.minX && x < rect.maxX && y >= rect.minY && y < rect.maxY;
}

export function judgeWithin(reference: RgbaImage, picture: RgbaImage, area: PixelRect, excluded: PixelRect[]): PdfJudgement {
  expect([picture.width, picture.height]).toEqual([reference.width, reference.height]);
  let counted = 0;
  let excludedCount = 0;
  let printAreaPixels = 0;
  let excludedOfPrintArea = 0;
  let differing = 0;
  let edgeFree = 0;
  for (let y = Math.max(0, area.minY); y < Math.min(reference.height, area.maxY); y++) {
    for (let x = Math.max(0, area.minX); x < Math.min(reference.width, area.maxX); x++) {
      const index = y * reference.width + x;
      const isExcluded = excluded.some((rect) => inside(rect, x, y));
      printAreaPixels++;
      if (isExcluded) excludedOfPrintArea++;
      if (!nonWhite(reference, index) && !nonWhite(picture, index)) continue;
      if (isExcluded) {
        excludedCount++;
        continue;
      }
      counted++;
      if (!pixelDiffers(reference.data, picture.data, index * 4)) continue;
      differing++;
      if (isFlatAround(reference, x, y)) edgeFree++;
    }
  }
  let blocks = 0;
  let blocksCounted = 0;
  for (let by = Math.floor(Math.max(0, area.minY) / BLOCK); by < Math.floor(Math.min(reference.height, area.maxY) / BLOCK); by++) {
    for (let bx = Math.floor(Math.max(0, area.minX) / BLOCK); bx < Math.floor(Math.min(reference.width, area.maxX) / BLOCK); bx++) {
      const corner = { minX: bx * BLOCK, minY: by * BLOCK, maxX: (bx + 1) * BLOCK, maxY: (by + 1) * BLOCK };
      if (excluded.some((rect) => rect.minX < corner.maxX && corner.minX < rect.maxX && rect.minY < corner.maxY && corner.minY < rect.maxY)) continue;
      let inked = false;
      for (let y = corner.minY; y < corner.maxY && !inked; y++) for (let x = corner.minX; x < corner.maxX && !inked; x++) inked = nonWhite(reference, y * reference.width + x) || nonWhite(picture, y * reference.width + x);
      if (!inked) continue;
      blocksCounted++;
      if (blockDiffers(reference, picture, bx, by)) blocks++;
    }
  }
  const denominator = Math.max(1, counted);
  return {
    rate: differing / denominator,
    edgeFreeRate: edgeFree / denominator,
    blockRate: blocks / Math.max(1, blocksCounted),
    counted,
    excluded: excludedCount,
    excludedShare: excludedCount / Math.max(1, counted + excludedCount),
    excludedShareOfPrintArea: excludedOfPrintArea / Math.max(1, printAreaPixels),
  };
}

export function pdfFails(judgement: Judgement) {
  return judgement.rate > PDF_PIXEL_THRESHOLD || judgement.edgeFreeRate > EDGE_FREE_THRESHOLD || judgement.blockRate > BLOCK_THRESHOLD;
}

export function framePixels(rect: PaperRect, pageHeightMm: number): PixelRect {
  const [x, y, width, height] = rect;
  const minX = Math.round(x * PIXELS_PER_MM);
  const minY = Math.round((pageHeightMm - y - height) * PIXELS_PER_MM);
  return { minX, minY, maxX: minX + Math.round(width * PIXELS_PER_MM), maxY: minY + Math.round(height * PIXELS_PER_MM) };
}

export type SwiftPageJudgement = { scene: string; page: number; judgement: PdfJudgement; mediaBox: number[]; expectedMediaBox: number[]; webTexts: TextItem[]; swiftTexts: TextItem[] };

export function expectedMediaBoxPoints(record: SceneRecord, pageRecord: PageRecord): number[] {
  const [width, height] = isA5(record) ? [record.frame.width, record.frame.height] : pageRecord.paperSize;
  return [0, 0, width * POINTS_PER_MM, height * POINTS_PER_MM];
}

export function shiftedTexts(items: TextItem[], origin: [number, number]): TextItem[] {
  return items.map((item) => {
    const [a, b, c, d, e, f] = item.transform;
    return { ...item, transform: [a, b, c, d, e - origin[0] * POINTS_PER_MM, f - origin[1] * POINTS_PER_MM] };
  });
}

export async function judgeAgainstSwift(page: Page, name: string, web: Uint8Array): Promise<SwiftPageJudgement[]> {
  const record = sceneRecord(name);
  const swift = swiftPdf(name);
  const webPages = await page.evaluate((data) => window.omstrPdfCheck.pages(data), Buffer.from(web).toString("base64"));
  const webText = await textOf(page, web);
  const swiftText = await textOf(page, swift);
  const judged: SwiftPageJudgement[] = [];
  expect(webPages.length, name).toBe(record.pages.length);
  for (const [index, pageRecord] of record.pages.entries()) {
    const a5 = isA5(record) ? frameOnPaper(record, pageRecord) : undefined;
    const origin: [number, number] = a5 ? [a5[0], a5[1]] : [0, 0];
    const heightMm = a5 ? record.frame.height : pageRecord.paperSize[1];
    const reference = await rasterize(page, swift, index + 1, a5);
    const picture = await rasterize(page, web, index + 1);
    const area = paperRectToPixels(a5 ? [0, 0, record.frame.width, record.frame.height] : pageRecord.printAreaOnPaper, heightMm);
    const webTexts = webText.filter((item) => item.page === index + 1);
    const swiftTexts = shiftedTexts(
      swiftText.filter((item) => item.page === index + 1),
      origin,
    );
    const pageHeightPoints = heightMm * POINTS_PER_MM;
    const excluded = [...webTexts, ...swiftTexts].map((item) => textRectOnPage(item, pageHeightPoints, TEXT_GROW_PIXELS));
    for (const number of pageRecord.numbers) excluded.push(paperRectToPixels([number.box[0] - origin[0], number.box[1] - origin[1], number.box[2], number.box[3]], heightMm, [0, 0], TEXT_GROW_PIXELS));
    expect([picture.width, picture.height], `${name} ${index + 1}`).toEqual([reference.width, reference.height]);
    judged.push({ scene: name, page: index + 1, judgement: judgeWithin(reference, picture, area, excluded), mediaBox: webPages[index].view, expectedMediaBox: expectedMediaBoxPoints(record, pageRecord), webTexts, swiftTexts });
  }
  return judged;
}

export async function drawingOf(page: Page, pdf: Uint8Array): Promise<Drawing[]> {
  return page.evaluate((data) => window.omstrPdfCheck.drawing(data), Buffer.from(pdf).toString("base64"));
}

export function webPdf(name: string): Uint8Array {
  const path = resolve(testOutDir, "course-pdf/web", `${name}.pdf`);
  if (!existsSync(path)) throw new Error(`${path} がありません。先に OMSTR_TEST_OUT を同じにして cargo test -p omstr-pdf --test golden_pdfs を流してください`);
  return new Uint8Array(readFileSync(path));
}

