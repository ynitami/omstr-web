import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { inflateSync } from "node:zlib";
import { resolve } from "node:path";
import { expect, test } from "@playwright/test";
import { repositoryRoot, testOutDir } from "./support/environment.ts";
import {
  drawingOf,
  frameOnPaper,
  framePixels,
  isA5,
  judgeAgainstSwift,
  judgeWithin,
  openPdfCheck,
  paperRectToPixels,
  pdfFails,
  PIXELS_PER_MM,
  POINTS_PER_MM,
  rasterize,
  sceneList,
  sceneRecord,
  swiftPdf,
  swiftPng,
  cropped,
  TEXT_SHARE_LIMIT,
  webPdf,
  type TextItem,
} from "./support/coursePdf.ts";
import { summary } from "./support/pixelJudge.ts";

const outDir = resolve(testOutDir, "course-pdf");
const tracingWouldKeepEveryRasterOnDisk = "off";
test.use({ trace: tracingWouldKeepEveryRasterOnDisk });

test.describe("コース地図の PDF", () => {
  test.describe.configure({ timeout: 600_000 });

  test("SwiftPdfRasterizedByPdfJsIsMeasuredAgainstCoreGraphics", async ({ page }) => {
    await openPdfCheck(page);
    const rows: unknown[] = [];
    for (const name of sceneList.scenes) {
      const record = sceneRecord(name);
      const pdf = swiftPdf(name);
      for (const [index, pageRecord] of record.pages.entries()) {
        const core = swiftPng(name, pageRecord);
        const pdfjs = await rasterize(page, pdf, index + 1);
        expect([pdfjs.width, pdfjs.height], `${name} ${index + 1}`).toEqual([core.width, core.height]);
        const area = paperRectToPixels(pageRecord.printAreaOnPaper, pageRecord.paperSize[1]);
        const judgement = judgeWithin(core, pdfjs, area, []);
        const a5 = isA5(record) ? frameOnPaper(record, pageRecord) : null;
        rows.push({ scene: name, page: index + 1, ...summary(judgement), counted: judgement.counted, a5: a5 !== null });
        if (a5) {
          const shifted = await rasterize(page, pdf, index + 1, a5);
          const inFrame = cropped(pdfjs, framePixels(a5, pageRecord.paperSize[1]));
          expect([shifted.width, shifted.height]).toEqual([inFrame.width, inFrame.height]);
        }
      }
    }
    mkdirSync(outDir, { recursive: true });
    writeFileSync(resolve(outDir, "core-graphics-against-pdfjs.json"), `${JSON.stringify(rows, null, 2)}\n`);
  });

  test("CoursePdfPagesMatchSwiftAt200Dpi", async ({ page }) => {
    await openPdfCheck(page);
    const rows: Record<string, unknown>[] = [];
    const failing: string[] = [];
    const crowded: string[] = [];
    const compared = new Set<string>();
    for (const name of sceneList.scenes) {
      for (const judged of await judgeAgainstSwift(page, name, webPdf(name))) {
        judged.mediaBox.forEach((value, index) => expect(Math.abs(value - judged.expectedMediaBox[index]), `${name} ${judged.page} MediaBox`).toBeLessThanOrEqual(0.01));
        const { judgement } = judged;
        rows.push({ scene: name, page: judged.page, rate: judgement.rate, edgeFreeRate: judgement.edgeFreeRate, blockRate: judgement.blockRate, counted: judgement.counted, excludedShare: judgement.excluded / Math.max(1, judgement.counted), excludedShareOfPrintArea: judgement.excludedShareOfPrintArea });
        if (pdfFails(judgement)) failing.push(`${name} ${judged.page}`);
        if (!(judgement.excludedShareOfPrintArea <= TEXT_SHARE_LIMIT)) crowded.push(`${name} ${judged.page} ${judgement.excludedShareOfPrintArea.toFixed(3)}`);
        compared.add(name);
      }
    }
    mkdirSync(outDir, { recursive: true });
    writeFileSync(resolve(outDir, "web-against-swift.json"), `${JSON.stringify(rows, null, 2)}\n`);
    for (const [group, scenes] of Object.entries(sceneList.groups)) expect(scenes.some((scene) => compared.has(scene)), group).toBe(true);
    expect(failing).toEqual([]);
    expect(crowded).toEqual([]);
  });

  test("CoursePdfTextMatchesSwift", async ({ page }) => {
    await openPdfCheck(page);
    const arimo = ascentOf(resolve(repositoryRoot, "fonts/Arimo-Bold.ttf"));
    const gothic = ascentOf(resolve(repositoryRoot, "fonts/BIZUDGothic-Bold.ttf"));
    for (const name of sceneList.scenes) {
      const record = sceneRecord(name);
      for (const judged of await judgeAgainstSwift(page, name, webPdf(name))) {
        const pageRecord = record.pages[judged.page - 1];
        expect(judged.swiftTexts.length, name).toBeGreaterThan(0);
        expect(judged.webTexts.map((item) => item.text), name).toEqual(judged.swiftTexts.map((item) => item.text));
        const label = pageRecord.label!;
        expect(withoutSpaces(judged.webTexts.filter(isLabel).map((item) => item.text).join("")), name).toBe(withoutSpaces(label.text));
        const japanese = !isAscii(label.text);
        const expectedShift = labelBaselineShift(label.text, japanese ? Math.max(arimo, gothic) : arimo);
        judged.webTexts.forEach((web, index) => {
          const swift = judged.swiftTexts[index];
          const where = `${name} ${judged.page} ${web.text}`;
          const shift = isLabel(web) ? expectedShift : 0;
          if (index === 0 || !isLabel(web)) expect(Math.abs((web.transform[4] - swift.transform[4]) / POINTS_PER_MM), where).toBeLessThanOrEqual(0.05);
          expect(Math.abs((web.transform[5] - swift.transform[5]) / POINTS_PER_MM - shift), where).toBeLessThanOrEqual(0.05);
          const widthDifference = Math.abs(web.width - swift.width) / POINTS_PER_MM;
          if (isAscii(web.text)) expect(widthDifference, where).toBeLessThanOrEqual(0.05);
          else expect(Math.abs(web.width - swift.width) / swift.width, where).toBeLessThanOrEqual(0.15);
        });
      }
    }
  });

  test("CoursePdfColoursAndBlendsMatchSwift", async ({ page }) => {
    await openPdfCheck(page);
    const seenStates = new Set<string>();
    for (const name of sceneList.scenes) {
      const swift = await drawingOf(page, swiftPdf(name));
      const web = await drawingOf(page, webPdf(name));
      swift.forEach((drawn, index) => {
        const where = `${name} ${index + 1}`;
        expect(drawn.fills, where).toContain(WHITE);
        expect(drawn.textFills.length, where).toBeGreaterThan(0);
        expect(nearSet(web[index].textFills, drawn.textFills), `${where} text ${web[index].textFills} ${drawn.textFills}`).toBe(true);
        expect(nearSet(web[index].fills, drawn.fills), `${where} fills ${web[index].fills} ${drawn.fills}`).toBe(true);
        expect(nearSet(web[index].strokes, drawn.strokes), `${where} strokes ${web[index].strokes} ${drawn.strokes}`).toBe(true);
        expect(web[index].states.filter(isNotPlain), `${where} states`).toEqual(drawn.states.filter(isNotPlain));
        for (const state of drawn.states) seenStates.add(state);
      });
    }
    expect(seenStates.has("BM=multiply") && [...seenStates].some((state) => state.startsWith("ca="))).toBe(true);
  });

  test("CoursePdfIsDrawnInVectorsLikeSwift", async ({ page }) => {
    await openPdfCheck(page);
    for (const name of sceneList.scenes) {
      const record = sceneRecord(name);
      const swift = await drawingOf(page, swiftPdf(name));
      const web = await drawingOf(page, webPdf(name));
      expect(web.length, name).toBe(swift.length);
      web.forEach((drawn, index) => {
        const where = `${name} ${index + 1}`;
        if (record.underlay.kind !== "image") expect(drawn.images, where).toBe(0);
        expect({ images: drawn.images, forms: drawn.forms, filledPaths: drawn.filledPaths, strokedPaths: drawn.strokedPaths }, where).toEqual({ images: swift[index].images, forms: swift[index].forms, filledPaths: swift[index].filledPaths, strokedPaths: swift[index].strokedPaths });
      });
    }
  });

  test("CoursePdfPaperAndCirclesSitLikeSwift", async ({ page }) => {
    await openPdfCheck(page);
    for (const name of sceneList.scenes) {
      const record = sceneRecord(name);
      const swiftPages = await page.evaluate((data) => window.omstrPdfCheck.pages(data), Buffer.from(swiftPdf(name)).toString("base64"));
      const webPages = await page.evaluate((data) => window.omstrPdfCheck.pages(data), Buffer.from(webPdf(name)).toString("base64"));
      expect(webPages.length, name).toBe(swiftPages.length);
      webPages.forEach((webPage, index) => {
        const where = `${name} ${index + 1}`;
        const pageRecord = record.pages[index];
        const [width, height] = isA5(record) ? [record.frame.width, record.frame.height] : pageRecord.paperSize;
        expect(webPage.view.map((value) => value / POINTS_PER_MM), where).toEqual([0, 0, width, height].map((value) => expect.closeTo(value, 2)));
        expect(swiftPages[index].view.map((value) => value / POINTS_PER_MM), where).toEqual([0, 0, ...pageRecord.paperSize].map((value) => expect.closeTo(value, 2)));
      });
    }
  });

  test("CoursePdfEmbedsOnlyTheGlyphsItUses", async () => {
    const bundled = { "Arimo-Bold": glyphCount(readFileSync(resolve(repositoryRoot, "fonts/Arimo-Bold.ttf"))), "Arimo-Regular": glyphCount(readFileSync(resolve(repositoryRoot, "fonts/Arimo-Regular.ttf"))), "BIZUDGothic-Bold": glyphCount(readFileSync(resolve(repositoryRoot, "fonts/BIZUDGothic-Bold.ttf"))), "BIZUDGothic-Regular": glyphCount(readFileSync(resolve(repositoryRoot, "fonts/BIZUDGothic-Regular.ttf"))) } as Record<string, number>;
    for (const name of sceneList.scenes) {
      const pdf = Buffer.from(webPdf(name));
      const fonts = embeddedFonts(pdf);
      expect(fonts.length, name).toBeGreaterThan(0);
      const names = fonts.map((font) => font.baseFont);
      expect(new Set(names.map((font) => font.split("+")[1])).size, name).toBe(names.length);
      for (const font of fonts) {
        expect(font.baseFont, name).toMatch(/^[A-Z]{6}\+/u);
        const face = font.baseFont.split("+")[1];
        expect(font.glyphs, `${name} ${face}`).toBeLessThan(bundled[face] / 4);
        expect(font.hasToUnicode, `${name} ${face}`).toBe(true);
      }
      if (name === "label-japanese") expect(names.some((font) => font.endsWith("+BIZUDGothic-Bold")), name).toBe(true);
    }
  });

  test("MultipliedPurpleVanishesOnBlackAndShowsOnWhite", async ({ page }) => {
    await openPdfCheck(page);
    const probe = readProbe<{ paper: [number, number]; onWhite: [number, number]; onBlack: [number, number] }>("purple-over-half-black.json");
    const image = await rasterize(page, probeBytes("purple-over-half-black.pdf"), 1);
    const onWhite = paperPixel(image, probe.paper[1], probe.onWhite);
    const onBlack = paperPixel(image, probe.paper[1], probe.onBlack);
    expect(onWhite[0]).toBeGreaterThan(100);
    expect(onWhite[1]).toBeLessThan(120);
    expect(onBlack[0] + onBlack[1] + onBlack[2]).toBeLessThan(30);
  });

  test("ThePartlyWhitenedEdgeIsNeverLighterThanBothOfItsSides", async ({ page }) => {
    await openPdfCheck(page);
    const edges = readProbe<Record<string, [number, number][][]>>("edges.json");
    for (const name of ["image", "ocad-insert"]) {
      const plain = await rasterize(page, probeBytes(`edge-${name}-plain.pdf`), 1);
      const whitened = await rasterize(page, probeBytes(`edge-${name}-50.pdf`), 1);
      let checked = 0;
      for (const [left, at, right] of edges[name]) {
        const around = [left, at, right].map((point) => paperPixel(plain, A4_HEIGHT_MM, point));
        if (!around.every((pixel) => pixel.every((value, channel) => Math.abs(value - around[1][channel]) <= 2))) continue;
        if (around[1].every((value) => value >= 240)) continue;
        const sides = [paperPixel(whitened, A4_HEIGHT_MM, left), paperPixel(whitened, A4_HEIGHT_MM, right)];
        const edge = paperPixel(whitened, A4_HEIGHT_MM, at);
        edge.forEach((value, channel) => expect(value, `${name} ${at} ${edge} ${sides}`).toBeLessThanOrEqual(Math.max(sides[0][channel], sides[1][channel]) + 3));
        checked += 1;
      }
      expect(checked, name).toBeGreaterThan(20);
    }
  });
});

const A4_HEIGHT_MM = 297;

function probeBytes(file: string) {
  return new Uint8Array(readFileSync(probePath(file)));
}

function readProbe<T>(file: string): T {
  return JSON.parse(readFileSync(probePath(file), "utf8")) as T;
}

function probePath(file: string) {
  return resolve(testOutDir, "course-pdf/probes", file);
}

function paperPixel(image: { width: number; data: Uint8Array }, pageHeightMm: number, [x, y]: [number, number]) {
  const column = Math.floor(x * PIXELS_PER_MM);
  const row = Math.floor((pageHeightMm - y) * PIXELS_PER_MM);
  const at = (row * image.width + column) * 4;
  return [image.data[at], image.data[at + 1], image.data[at + 2]];
}

const WHITE = "#ffffff";

function isNotPlain(state: string) {
  return state !== "BM=source-over";
}

function isLabel(item: TextItem) {
  return item.transform[0] > 13;
}

function isAscii(text: string) {
  return Array.from(text, (character) => character.codePointAt(0)!).every((code) => code < 0x80);
}

function withoutSpaces(text: string) {
  return text.replace(/\s/gu, "");
}

const LABEL_FONT_SIZE_MM = 5;
const SWIFT_HELVETICA_BOLD_ASCENT = 0.77;
const SWIFT_HIRAGINO_SANS_W6_ASCENT = 0.88;

function labelBaselineShift(text: string, webAscent: number) {
  const swiftAscent = !isAscii(text) ? Math.max(SWIFT_HELVETICA_BOLD_ASCENT, SWIFT_HIRAGINO_SANS_W6_ASCENT) : SWIFT_HELVETICA_BOLD_ASCENT;
  return -(webAscent - swiftAscent) * LABEL_FONT_SIZE_MM;
}

function table(font: Buffer, tag: string): Buffer {
  const count = font.readUInt16BE(4);
  for (let index = 0; index < count; index += 1) {
    const at = 12 + index * 16;
    if (font.toString("latin1", at, at + 4) === tag) return font.subarray(font.readUInt32BE(at + 8), font.readUInt32BE(at + 8) + font.readUInt32BE(at + 12));
  }
  throw new Error(`${tag} がありません`);
}

function ascentOf(path: string) {
  const font = readFileSync(path);
  return table(font, "hhea").readInt16BE(4) / table(font, "head").readUInt16BE(18);
}

function glyphCount(font: Buffer) {
  return table(font, "maxp").readUInt16BE(4);
}

function nearSet(web: string[], swift: string[]) {
  const channels = (hex: string) => [1, 3, 5].map((at) => Number.parseInt(hex.slice(at, at + 2), 16));
  const near = (a: string, b: string) => channels(a).every((value, index) => Math.abs(value - channels(b)[index]) <= 1);
  return web.every((colour) => swift.some((other) => near(colour, other))) && swift.every((colour) => web.some((other) => near(colour, other)));
}

function objectAt(pdf: Buffer, number: number) {
  const start = pdf.indexOf(`\n${number} 0 obj`);
  return pdf.subarray(start, pdf.indexOf("endobj", start));
}

function streamOf(object: Buffer) {
  const length = Number(/\/Length (\d+)/u.exec(object.toString("latin1"))![1]);
  const start = object.indexOf("stream") + "stream".length + 1;
  const raw = object.subarray(start, start + length);
  return object.toString("latin1").includes("/FlateDecode") ? inflateSync(raw) : raw;
}

function embeddedFonts(pdf: Buffer) {
  const text = pdf.toString("latin1");
  const fonts: { baseFont: string; glyphs: number; hasToUnicode: boolean }[] = [];
  for (const match of text.matchAll(/\/FontFile2 (\d+) 0 R/gu)) {
    const descriptorStart = text.lastIndexOf(" obj", match.index);
    const descriptor = text.slice(descriptorStart, text.indexOf("endobj", match.index));
    const fontName = /\/FontName \/([A-Za-z0-9+-]+)/u.exec(descriptor)![1];
    const type0 = [...text.matchAll(new RegExp(`/BaseFont /${fontName.replace("+", "\\+")}[\\s\\S]*?endobj`, "gu"))].map((found) => found[0]);
    fonts.push({ baseFont: fontName, glyphs: glyphCount(streamOf(objectAt(pdf, Number(match[1])))), hasToUnicode: type0.some((object) => object.includes("/ToUnicode")) });
  }
  return fonts;
}
