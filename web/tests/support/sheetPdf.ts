import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, type Page } from "@playwright/test";
import { judgeWithin, paperRectToPixels, PIXELS_PER_MM, POINTS_PER_MM, rasterize, TEXT_GROW_PIXELS, TEXT_SHARE_LIMIT, textRectOnPage, type PaperRect, type PdfJudgement, type PixelRect, type TextItem } from "./coursePdf.ts";
import { testOutDir } from "./environment.ts";
import { decodePng, type RgbaImage } from "./png.ts";

export const sheetPdf = resolve(import.meta.dirname, "../../../fixtures/sheet-pdf");

export type NumberBox = { owner: string; box: PaperRect };
export type Disc = { owner: string; centre: [number, number]; radius: number };
export type WindowRecord = {
  number: number;
  course: string;
  range: number | null;
  outline: { kind: "circle"; centre: [number, number]; radius: number } | { kind: "rectangle"; rect: PaperRect };
  sizing: "fitted" | "manual";
  symbolsFit: boolean;
  paperFromMap: [number, number, number, number, number, number];
  paperFromRotatedMap: [number, number, number, number, number, number];
  badge: [number, number];
  discs: Disc[];
  numbers: NumberBox[];
};
export type SheetPageRecord = {
  mediaBox: PaperRect;
  fonts: string[];
  png: string;
  title?: string;
  paperSize?: [number, number];
  printAreaOnPaper?: PaperRect;
  canonicalToPaper?: [number, number, number, number, number, number];
  discs?: Disc[];
  numbers?: NumberBox[];
  label?: { text: string; origin: [number, number]; size: [number, number] };
  descriptions?: { cell: number; topLeft: [number, number]; frame: PaperRect; rows: string[]; pieces: { rows: [number, number]; topLeft: [number, number] }[] };
};
export type SheetOutput =
  | { kind: "descriptions"; cell: number }
  | { kind: "symbols"; cell: number }
  | { kind: "sheet"; sheet: string }
  | { kind: "course"; course: string }
  | { kind: "team"; class: string; team: number }
  | { kind: "assignment"; class: string; title: string };
export type SheetSceneRecord = {
  scene: string;
  groups: string[];
  underlays: { kind: string; file: string; sha256: string }[];
  output: SheetOutput;
  pages: SheetPageRecord[];
  windows?: WindowRecord[];
  notices?: string[];
  symbols?: { id: string; page: number; box: PaperRect; centre: [number, number] }[];
};

export const sheetSceneList = JSON.parse(readFileSync(resolve(sheetPdf, "scenes.json"), "utf8")) as { scenes: string[]; groups: Record<string, string[]>; pixelsPerMillimetre: number };

export function sheetSceneRecord(name: string): SheetSceneRecord {
  return JSON.parse(readFileSync(resolve(sheetPdf, `${name}.json`), "utf8")) as SheetSceneRecord;
}

export function swiftSheetPdf(name: string) {
  return new Uint8Array(readFileSync(resolve(sheetPdf, name, "swift.pdf")));
}

export function swiftSheetPng(name: string, page: SheetPageRecord): RgbaImage {
  return decodePng(readFileSync(resolve(sheetPdf, name, page.png)));
}

export function webSheetPdf(name: string): Uint8Array {
  const path = resolve(testOutDir, "sheet-pdf/web", `${name}.pdf`);
  if (!existsSync(path)) throw new Error(`${path} がありません。先に OMSTR_TEST_OUT を同じにして cargo test -p omstr-pdf --test golden_sheet_pdfs を流してください`);
  return new Uint8Array(readFileSync(path));
}

export function outlinedTextBoxes(name: string): PaperRect[] {
  const path = resolve(testOutDir, "sheet-pdf/web", `${name}.outlined-text.json`);
  if (!existsSync(path)) throw new Error(`${path} がありません。先に OMSTR_TEST_OUT を同じにして cargo test -p omstr-pdf --test golden_sheet_pdfs を流してください`);
  return JSON.parse(readFileSync(path, "utf8")) as PaperRect[];
}

type TextWithFontsApi = { omstrPdfCheck: { textWithFonts(pdf: string): Promise<TextItem[]> } };

export async function textWithFontsOf(page: Page, pdf: Uint8Array): Promise<TextItem[]> {
  return page.evaluate((data) => (window as unknown as TextWithFontsApi).omstrPdfCheck.textWithFonts(data), Buffer.from(pdf).toString("base64"));
}

export function paperOf(record: SheetPageRecord): [number, number] {
  return [record.mediaBox[2] / POINTS_PER_MM, record.mediaBox[3] / POINTS_PER_MM];
}

export function numberBoxes(record: SheetSceneRecord, page: SheetPageRecord): PaperRect[] {
  const fromWindows = (record.windows ?? []).flatMap((window) => window.numbers.map((number) => number.box));
  return [...fromWindows, ...(page.numbers ?? []).map((number) => number.box)];
}

export type SheetJudgementMethod = "text-boxes-excluded" | "glyphs-not-drawn";
export type SheetPageJudgement = {
  scene: string;
  page: number;
  method: SheetJudgementMethod;
  judgement: PdfJudgement;
  boxExclusion: PdfJudgement;
  mediaBox: number[];
  expectedMediaBox: number[];
  webTexts: TextItem[];
  swiftTexts: TextItem[];
};

type RasterWithoutTextApi = { omstrPdfCheck: { rasterWithoutText(request: { pdf: string; page: number; pixelsPerMm: number; paper?: PaperRect }): Promise<{ width: number; height: number; pixels: string }> } };

export async function rasterizeWithoutText(page: Page, pdf: Uint8Array, pageNumber: number, paper?: PaperRect): Promise<RgbaImage> {
  const result = await page.evaluate((request) => (window as unknown as RasterWithoutTextApi).omstrPdfCheck.rasterWithoutText(request), { pdf: Buffer.from(pdf).toString("base64"), page: pageNumber, pixelsPerMm: PIXELS_PER_MM, paper });
  return { width: result.width, height: result.height, data: new Uint8Array(Buffer.from(result.pixels, "base64")) };
}

export function a5FrameOf(record: SheetSceneRecord, pageRecord: SheetPageRecord): PaperRect | undefined {
  return record.groups.some((group) => group.startsWith("frame-a5")) ? pageRecord.printAreaOnPaper : undefined;
}

export function isMapPage(record: SheetSceneRecord) {
  return record.output.kind === "course" || record.output.kind === "team" || record.output.kind === "assignment";
}

export function shifted(items: TextItem[], origin: [number, number]): TextItem[] {
  return items.map((item) => {
    const [a, b, c, d, e, f] = item.transform;
    return { ...item, transform: [a, b, c, d, e - origin[0] * POINTS_PER_MM, f - origin[1] * POINTS_PER_MM] };
  });
}

export async function judgeSheetAgainstSwift(page: Page, name: string, web: Uint8Array): Promise<SheetPageJudgement[]> {
  const record = sheetSceneRecord(name);
  const swift = swiftSheetPdf(name);
  const webPages = await page.evaluate((data) => window.omstrPdfCheck.pages(data), Buffer.from(web).toString("base64"));
  const webText = await textWithFontsOf(page, web);
  const swiftText = await textWithFontsOf(page, swift);
  expect(webPages.length, name).toBe(record.pages.length);
  const judged: SheetPageJudgement[] = [];
  for (const [index, pageRecord] of record.pages.entries()) {
    const a5 = a5FrameOf(record, pageRecord);
    const origin: [number, number] = a5 ? [a5[0], a5[1]] : [0, 0];
    const [width, height] = a5 ? [a5[2], a5[3]] : paperOf(pageRecord);
    const reference = await rasterize(page, swift, index + 1, a5);
    const picture = await rasterize(page, web, index + 1);
    expect([picture.width, picture.height], `${name} ${index + 1}`).toEqual([reference.width, reference.height]);
    const printed: PaperRect = a5 || !isMapPage(record) || !pageRecord.printAreaOnPaper ? [0, 0, width, height] : pageRecord.printAreaOnPaper;
    const area: PixelRect = paperRectToPixels(printed, height);
    const webTexts = webText.filter((item) => item.page === index + 1);
    const swiftTexts = shifted(
      swiftText.filter((item) => item.page === index + 1),
      origin,
    );
    const pageHeightPoints = height * POINTS_PER_MM;
    const excluded = [...webTexts, ...swiftTexts].map((item) => textRectOnPage(item, pageHeightPoints, TEXT_GROW_PIXELS));
    for (const box of numberBoxes(record, pageRecord)) excluded.push(paperRectToPixels([box[0] - origin[0], box[1] - origin[1], box[2], box[3]], height, [0, 0], TEXT_GROW_PIXELS));
    const boxExclusion = judgeWithin(reference, picture, area, excluded);
    const glyphless = boxExclusion.excludedShareOfPrintArea > TEXT_SHARE_LIMIT;
    const outlined = (glyphless && record.output.kind === "sheet" ? outlinedTextBoxes(name) : []).map((box) => paperRectToPixels([box[0] - origin[0], box[1] - origin[1], box[2], box[3]], height, [0, 0], TEXT_GROW_PIXELS));
    const judgement = glyphless ? judgeWithin(await rasterizeWithoutText(page, swift, index + 1, a5), await rasterizeWithoutText(page, web, index + 1), area, outlined) : boxExclusion;
    judged.push({
      scene: name,
      page: index + 1,
      method: glyphless ? "glyphs-not-drawn" : "text-boxes-excluded",
      judgement,
      boxExclusion,
      mediaBox: webPages[index].view,
      expectedMediaBox: [0, 0, width * POINTS_PER_MM, height * POINTS_PER_MM],
      webTexts,
      swiftTexts,
    });
  }
  return judged;
}
