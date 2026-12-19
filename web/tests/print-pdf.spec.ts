import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { drawingOf, openPdfCheck, pdfFails, POINTS_PER_MM, rasterize, TEXT_SHARE_LIMIT, textRectOnPage, type TextItem } from "./support/coursePdf.ts";
import { embeddedFonts, glyphCount, isNotPlain, nearSet, table } from "./support/pdfFacts.ts";
import type { RgbaImage } from "./support/png.ts";
import { repositoryRoot, testOutDir } from "./support/environment.ts";
import { centredTextMismatches, isAscii, isBoldFont, JAPANESE_WIDTH_SHARE, leftTextMismatches, TEXT_POSITION_TOLERANCE_MM, type TextMismatch } from "./support/pdfTextExpectations.ts";
import { a5FrameOf, judgeSheetAgainstSwift, rasterizeWithoutText, shifted, sheetPdf, sheetSceneList, sheetSceneRecord, swiftSheetPdf, textWithFontsOf, webSheetPdf, type SheetSceneRecord } from "./support/sheetPdf.ts";

const outDir = resolve(testOutDir, "sheet-pdf");
const tracingWouldKeepEveryRasterOnDisk = "off";
test.use({ trace: tracingWouldKeepEveryRasterOnDisk });

type DrawnPath = { paint: "fill" | "stroke" | "fillStroke"; points: number; bbox: [number, number, number, number]; lineWidth: number };
type PathsApi = { omstrPdfCheck: { paths(pdf: string): Promise<DrawnPath[][]> } };

async function pathsOf(page: Page, pdf: Uint8Array): Promise<DrawnPath[][]> {
  return page.evaluate((data) => (window as unknown as PathsApi).omstrPdfCheck.paths(data), Buffer.from(pdf).toString("base64"));
}

const PATH_TOLERANCE_MM = TEXT_POSITION_TOLERANCE_MM;

function pathMismatches(swift: DrawnPath, web: DrawnPath): string[] {
  const found: string[] = [];
  if (web.paint !== swift.paint) found.push(`paint ${web.paint} ${swift.paint}`);
  if (web.points !== swift.points) found.push(`points ${web.points} ${swift.points}`);
  const corner = Math.max(...web.bbox.map((value, index) => Math.abs(value - swift.bbox[index])));
  if (!(corner <= PATH_TOLERANCE_MM)) found.push(`bbox ${corner}`);
  if (web.paint !== "fill" && !(Math.abs(web.lineWidth - swift.lineWidth) <= PATH_TOLERANCE_MM)) found.push(`width ${web.lineWidth} ${swift.lineWidth}`);
  return found;
}

function scenesOf(kind: SheetSceneRecord["output"]["kind"]) {
  return sheetSceneList.scenes.map(sheetSceneRecord).filter((record) => record.output.kind === kind);
}

function catalogIds() {
  const resources = resolve(repositoryRoot, "core/crates/omstr-model/resources");
  const converted = JSON.parse(readFileSync(resolve(resources, "control-description-symbols.json"), "utf8")) as { symbols: { id: string }[] };
  const amended = JSON.parse(readFileSync(resolve(resources, "control-description-symbols-omstr.json"), "utf8")) as { symbols: { id: string }[] };
  return new Set([...converted.symbols, ...amended.symbols].map((symbol) => symbol.id));
}

function inside(box: [number, number, number, number], [x, y, width, height]: [number, number, number, number]) {
  return box[0] >= x - PATH_TOLERANCE_MM && box[2] <= x + width + PATH_TOLERANCE_MM && box[1] >= y - PATH_TOLERANCE_MM && box[3] <= y + height + PATH_TOLERANCE_MM;
}

function startsALine(items: TextItem[], index: number) {
  const previous = items[index - 1];
  return !previous || previous.page !== items[index].page || previous.transform[5] !== items[index].transform[5];
}

test.describe("定義表の PDF", () => {
  test.describe.configure({ timeout: 600_000 });

  test("DescriptionPdfCellsLinesAndSymbolsMatchSwift", async ({ page }) => {
    await openPdfCheck(page);
    const scenes = [...scenesOf("descriptions"), ...scenesOf("symbols")];
    expect(scenes.length).toBeGreaterThanOrEqual(3);
    for (const record of scenes) {
      const swift = await pathsOf(page, swiftSheetPdf(record.scene));
      const web = await pathsOf(page, webSheetPdf(record.scene));
      expect(web.length, record.scene).toBe(swift.length);
      for (const [index, swiftPage] of swift.entries()) {
        expect(web[index].length, `${record.scene} ${index + 1}`).toBe(swiftPage.length);
        const mismatches = swiftPage.flatMap((path, at) => pathMismatches(path, web[index][at]).map((what) => `${at}: ${what}`));
        expect(mismatches, `${record.scene} ${index + 1}`).toEqual([]);
      }
    }
  });

  test("DescriptionPdfDrawsTheDefaultCellEvenWhenTheMapCellDiffers", async ({ page }) => {
    await openPdfCheck(page);
    const record = sheetSceneRecord("descriptions");
    expect(record.groups).toContain("cell-not-default");
    expect(record.output).toEqual({ kind: "descriptions", cell: 6 });
    const [frame] = (await pathsOf(page, webSheetPdf(record.scene)))[0];
    expect(frame.paint).toBe("fill");
    expect(Math.abs(frame.bbox[2] - frame.bbox[0] - 8 * 6)).toBeLessThanOrEqual(PATH_TOLERANCE_MM);
  });

  test("EverySymbolOfTheCatalogIsComparedOnTheSymbolSheet", async ({ page }) => {
    await openPdfCheck(page);
    const record = sheetSceneRecord("description-symbols");
    const slots = record.symbols ?? [];
    expect(new Set(slots.map((slot) => slot.id))).toEqual(catalogIds());
    const web = await pathsOf(page, webSheetPdf(record.scene));
    const swift = await pathsOf(page, swiftSheetPdf(record.scene));
    const empty = slots.filter((slot) => {
      const drawn = (paths: DrawnPath[][]) => paths[slot.page].filter((path) => inside(path.bbox, slot.box));
      return drawn(web).length === 0 || drawn(swift).length === 0 || drawn(web).length !== drawn(swift).length;
    });
    expect(empty.map((slot) => slot.id)).toEqual([]);
  });

  test("DescriptionPdfTextMatchesSwift", async ({ page }) => {
    await openPdfCheck(page);
    for (const record of [...scenesOf("descriptions"), ...scenesOf("symbols")]) {
      const swift = await textWithFontsOf(page, swiftSheetPdf(record.scene));
      const web = await textWithFontsOf(page, webSheetPdf(record.scene));
      expect(web.length, record.scene).toBeGreaterThan(0);
      expect(web.map((item) => [item.page, item.text.normalize("NFC")]), record.scene).toEqual(swift.map((item) => [item.page, item.text.normalize("NFC")]));
      const mismatches: TextMismatch[] = web.flatMap((item, index) => {
        if (record.output.kind === "descriptions") return centredTextMismatches(swift[index], item, isBoldFont(item));
        return leftTextMismatches(swift[index], item).filter((mismatch) => mismatch.what !== "x" || startsALine(swift, index));
      });
      expect(mismatches, record.scene).toEqual([]);
    }
  });

  test("TheGlyphlessRasterLeavesOutTheTextAndKeepsTheLines", async ({ page }) => {
    await openPdfCheck(page);
    const pdf = webSheetPdf("descriptions");
    const drawn = await rasterize(page, pdf, 1);
    const glyphless = await rasterizeWithoutText(page, pdf, 1);
    const darkPixels = (image: RgbaImage) => {
      let count = 0;
      for (let at = 0; at < image.data.length; at += 4) if (image.data[at] < 128) count += 1;
      return count;
    };
    expect(darkPixels(glyphless)).toBeGreaterThan(0);
    expect(darkPixels(glyphless)).toBeLessThan(darkPixels(drawn));
    const items = await textWithFontsOf(page, pdf);
    const pageHeightPoints = sheetSceneRecord("descriptions").pages[0].mediaBox[3];
    const textBoxes = items.filter((item) => item.page === 1).map((item) => textRectOnPage(item, pageHeightPoints, 0));
    const inkInTextBoxes = textBoxes.filter((box) => {
      for (let y = box.minY + 2; y < box.maxY - 2; y += 1) for (let x = box.minX + 2; x < box.maxX - 2; x += 1) if (glyphless.data[(y * glyphless.width + x) * 4] < 128 && drawn.data[(y * drawn.width + x) * 4] >= 128) return true;
      return false;
    });
    expect(inkInTextBoxes).toEqual([]);
  });
});

const OPAQUE_FILL_STATE = "ca=1";
const LABEL_FONT_SIZE_MM = 5;
const LABEL_POINTS = LABEL_FONT_SIZE_MM * POINTS_PER_MM * 0.9;
const SWIFT_LABEL_ASCENT = { latin: 0.77, japanese: 0.88 } as const;

type TextRole = "table" | "badge" | "title" | "label" | "left";

function ascentOf(face: string): number {
  const font = readFileSync(resolve(repositoryRoot, "fonts", face));
  return table(font, "hhea").readInt16BE(4) / table(font, "head").readUInt16BE(18);
}

const SAME_BASELINE_POINTS = 0.5;

function linesOf(items: TextItem[]): TextItem[] {
  const lines: TextItem[] = [];
  for (const item of items) {
    const last = lines.at(-1);
    const continues = last !== undefined && last.page === item.page && Math.abs(last.transform[5] - item.transform[5]) <= SAME_BASELINE_POINTS && Math.abs(last.transform[0] - item.transform[0]) <= SAME_BASELINE_POINTS && item.transform[4] >= last.transform[4];
    if (continues) lines[lines.length - 1] = { ...last, text: last.text + item.text, width: item.transform[4] + item.width - last.transform[4] };
    else lines.push(item);
  }
  return lines;
}

function withoutSpaces(text: string): string {
  return text.replace(/\s/gu, "");
}

function labelIsAnchoredRight(pageRecord: SheetSceneRecord["pages"][number]): boolean {
  const label = pageRecord.label;
  const [left, , width] = pageRecord.printAreaOnPaper ?? [0, 0, (pageRecord.paperSize ?? [0, 0])[0], 0];
  return label !== undefined && label.origin[0] - left + label.size[0] / 2 >= width / 2;
}

function writtenBySheetTitle(record: SheetSceneRecord, item: TextItem, underlayTexts: Set<string>): boolean {
  return record.output.kind === "sheet" && !underlayTexts.has(withoutSpaces(item.text));
}

async function underlayTextsOf(page: Page, record: SheetSceneRecord): Promise<Set<string>> {
  const texts = new Set<string>();
  for (const underlay of record.underlays.filter((found) => found.file.endsWith(".pdf"))) {
    for (const item of await textWithFontsOf(page, new Uint8Array(readFileSync(resolve(sheetPdf, record.scene, underlay.file))))) texts.add(withoutSpaces(item.text));
  }
  return texts;
}

function titleBlockOf(items: TextItem[], record: SheetSceneRecord, page: number, underlayTexts: Set<string>): { left: number; right: number } {
  const lines = items.filter((item) => item.page === page && writtenBySheetTitle(record, item, underlayTexts) && !/^\d{1,2}$/u.test(item.text));
  return { left: Math.min(...lines.map((item) => item.transform[4])), right: Math.max(...lines.map((item) => item.transform[4] + item.width)) };
}

function textRole(record: SheetSceneRecord, swift: TextItem, underlayTexts: Set<string>): TextRole {
  const pageRecord = record.pages[swift.page - 1];
  if (/^\d{1,2}$/u.test(swift.text) && record.output.kind === "sheet") return "badge";
  if (writtenBySheetTitle(record, swift, underlayTexts)) return "title";
  const label = pageRecord.label?.text;
  if (swift.transform[0] > LABEL_POINTS && label !== undefined && withoutSpaces(label).includes(withoutSpaces(swift.text))) return "label";
  const frame = pageRecord.descriptions?.frame;
  if (frame) {
    const origin = a5FrameOf(record, pageRecord)?.[0] ?? 0;
    const x = swift.transform[4] / POINTS_PER_MM;
    if (x >= frame[0] - origin - 1 && x <= frame[0] - origin + frame[2] + 1) return "table";
  }
  return "left";
}

function changesTheDrawing(state: string): boolean {
  return isNotPlain(state) && state !== OPAQUE_FILL_STATE;
}

async function failuresOverScenes(check: (name: string) => Promise<void> | void): Promise<string[]> {
  const failures: string[] = [];
  for (const name of sheetSceneList.scenes) {
    try {
      await check(name);
    } catch (error) {
      failures.push(`${name}: ${String(error instanceof Error ? error.message : error).split("\n").slice(0, 16).join(" ")}`);
    }
  }
  return failures;
}

const GROUPS_THE_STAGE_NAMES = [
  "descriptions",
  "descriptions-japanese",
  "description-symbols",
  "cell-not-default",
  "sheet-pdf-tests",
  "split-ranges",
  "split-export",
  "course-baseline",
  "whole-window-sheets",
  "turned-window",
  "several-windows",
  "paper-badges",
  "off-paper-window",
  "overflowing-symbols",
  "far-special",
  "sheet-a4-portrait",
  "sheet-a4-landscape",
  "sheet-a3-portrait",
  "sheet-a3-landscape",
  "frame-a5-portrait",
  "frame-a5-landscape",
  "frame-a4-portrait",
  "frame-a4-landscape",
  "frame-a3-portrait",
  "frame-a3-landscape",
  "map-table",
  "label-avoids-table",
  "pdf-underlay-page-2",
  "pdf-underlay-rotate",
  "pdf-underlay-gray",
  "pdf-underlay-dim",
  "pdf-underlay-gray-over-colour",
  "pdf-underlay-sheet",
  "assignment",
  "sheet-circles-0",
  "sheet-circles-turned",
] as const;

test.describe("印刷の PDF", () => {
  test.describe.configure({ timeout: 1_200_000 });

  test("EveryGroupTheStageNamesHasAGoldenScene", () => {
    for (const group of GROUPS_THE_STAGE_NAMES) expect(sheetSceneList.groups[group]?.length ?? 0, group).toBeGreaterThan(0);
    for (const record of sheetSceneList.scenes.map(sheetSceneRecord)) expect(record.groups.length, record.scene).toBeGreaterThan(0);
  });

  test("PrintPdfPagesMatchSwiftAt200Dpi", async ({ page }) => {
    await openPdfCheck(page);
    const rows: Record<string, unknown>[] = [];
    const compared = new Set<string>();
    const failures: string[] = [];
    failures.push(...(await failuresOverScenes(async (name) => {
      const record = sheetSceneRecord(name);
      for (const result of await judgeSheetAgainstSwift(page, name, webSheetPdf(name))) {
        const where = `${name} ${result.page}`;
        rows.push({ scene: name, page: result.page, method: result.method, ...result.judgement, boxExclusionShareOfPage: result.boxExclusion.excludedShareOfPrintArea });
        if (!result.mediaBox.map((value, index) => Math.abs(value - result.expectedMediaBox[index])).every((difference) => difference <= 0.01)) failures.push(`${where} MediaBox ${result.mediaBox} ${result.expectedMediaBox}`);
        if (pdfFails(result.judgement)) failures.push(`${where} ${JSON.stringify(result.judgement)}`);
        if (result.judgement.excludedShareOfPrintArea > TEXT_SHARE_LIMIT) failures.push(`${where} excluded ${result.judgement.excludedShareOfPrintArea}`);
      }
      compared.add(record.scene);
    })));
    mkdirSync(outDir, { recursive: true });
    writeFileSync(resolve(outDir, "judgements.json"), JSON.stringify(rows, null, 2));
    expect(failures).toEqual([]);
    expect([...compared].sort()).toEqual([...sheetSceneList.scenes].sort());
    for (const group of GROUPS_THE_STAGE_NAMES) expect(sheetSceneList.groups[group].every((scene) => compared.has(scene)), group).toBe(true);
  });

  test("PrintPdfTextMatchesSwift", async ({ page }) => {
    await openPdfCheck(page);
    const labelAscent = { latin: ascentOf("Arimo-Bold.ttf"), japanese: Math.max(ascentOf("Arimo-Bold.ttf"), ascentOf("BIZUDGothic-Bold.ttf")) };
    const roles = new Set<TextRole>();
    const failures = await failuresOverScenes(async (name) => {
      const record = sheetSceneRecord(name);
      if (record.output.kind === "descriptions" || record.output.kind === "symbols") return;
      const swiftItems = await textWithFontsOf(page, swiftSheetPdf(name));
      const swift = linesOf(
        swiftItems.flatMap((item) => {
          const frame = a5FrameOf(record, record.pages[item.page - 1]);
          return frame ? shifted([item], [frame[0], frame[1]]) : [item];
        }),
      );
      const web = linesOf(await textWithFontsOf(page, webSheetPdf(name)));
      const underlayTexts = await underlayTextsOf(page, record);
      expect(web.map((item) => [item.page, withoutSpaces(item.text.normalize("NFC"))]), name).toEqual(swift.map((item) => [item.page, withoutSpaces(item.text.normalize("NFC"))]));
      const mismatches = web.flatMap((item, index) => {
        const role = textRole(record, swift[index], underlayTexts);
        roles.add(role);
        const pageRecord = record.pages[item.page - 1];
        switch (role) {
          case "table":
            return centredTextMismatches(swift[index], item, isBoldFont(item));
          case "badge":
            return [];
          case "title": {
            const found: TextMismatch[] = [];
            const swiftBlock = titleBlockOf(swift, record, item.page, underlayTexts);
            const webBlock = titleBlockOf(web, record, item.page, underlayTexts);
            const right = Math.abs(webBlock.right - swiftBlock.right) / POINTS_PER_MM;
            if (!(right <= TEXT_POSITION_TOLERANCE_MM)) found.push({ text: item.text, what: "title block right", value: right });
            const x = Math.abs(item.transform[4] - webBlock.left - (swift[index].transform[4] - swiftBlock.left)) / POINTS_PER_MM;
            if (!(x <= TEXT_POSITION_TOLERANCE_MM)) found.push({ text: item.text, what: "x in the title block", value: x });
            const y = Math.abs(item.transform[5] - swift[index].transform[5]) / POINTS_PER_MM;
            if (!(y <= TEXT_POSITION_TOLERANCE_MM)) found.push({ text: item.text, what: "baseline", value: y });
            const share = Math.abs(item.width - swift[index].width) / swift[index].width;
            if (!(share <= JAPANESE_WIDTH_SHARE)) found.push({ text: item.text, what: "width share", value: share });
            return found;
          }
          case "label": {
            const text = pageRecord.label?.text ?? "";
            const shift = -((isAscii(text) ? labelAscent.latin : labelAscent.japanese) - (isAscii(text) ? SWIFT_LABEL_ASCENT.latin : SWIFT_LABEL_ASCENT.japanese)) * LABEL_FONT_SIZE_MM;
            const y = Math.abs((item.transform[5] - swift[index].transform[5]) / POINTS_PER_MM - shift);
            const anchoredRight = labelIsAnchoredRight(pageRecord);
            const edge = (line: TextItem) => (anchoredRight ? line.transform[4] + line.width : line.transform[4]) / POINTS_PER_MM;
            const x = Math.abs(edge(item) - edge(swift[index]));
            const found: TextMismatch[] = [];
            if (!(y <= TEXT_POSITION_TOLERANCE_MM)) found.push({ text: item.text, what: "label baseline", value: y });
            if (!(x <= TEXT_POSITION_TOLERANCE_MM)) found.push({ text: item.text, what: anchoredRight ? "label right edge" : "label x", value: x });
            return found;
          }
          case "left":
            return leftTextMismatches(swift[index], item).filter((mismatch) => mismatch.what !== "x" || startsALine(swift, index));
        }
      });
      expect(mismatches, name).toEqual([]);
    });
    expect(failures).toEqual([]);
    expect([...roles].sort()).toEqual(["badge", "label", "left", "table", "title"]);
  });

  test("PrintPdfColoursAndBlendsMatchSwift", async ({ page }) => {
    await openPdfCheck(page);
    const seenStates = new Set<string>();
    const failures = await failuresOverScenes(async (name) => {
      const swift = await drawingOf(page, swiftSheetPdf(name));
      const web = await drawingOf(page, webSheetPdf(name));
      expect(web.length, name).toBe(swift.length);
      swift.forEach((drawn, index) => {
        const where = `${name} ${index + 1}`;
        expect(nearSet(web[index].textFills, drawn.textFills), `${where} text ${web[index].textFills} ${drawn.textFills}`).toBe(true);
        expect(nearSet(web[index].fills, drawn.fills), `${where} fills ${web[index].fills} ${drawn.fills}`).toBe(true);
        expect(nearSet(web[index].strokes, drawn.strokes), `${where} strokes ${web[index].strokes} ${drawn.strokes}`).toBe(true);
        expect(web[index].states.filter(changesTheDrawing), `${where} states`).toEqual(drawn.states.filter(changesTheDrawing));
        for (const state of drawn.states) seenStates.add(state);
      });
    });
    expect(failures).toEqual([]);
    expect(seenStates.has("BM=multiply") && [...seenStates].some((state) => state.startsWith("ca="))).toBe(true);
  });

  test("PrintPdfIsDrawnInVectorsLikeSwift", async ({ page }) => {
    await openPdfCheck(page);
    const failures = await failuresOverScenes(async (name) => {
      const record = sheetSceneRecord(name);
      const swift = await drawingOf(page, swiftSheetPdf(name));
      const web = await drawingOf(page, webSheetPdf(name));
      expect(web.length, name).toBe(swift.length);
      const hasImageUnderlay = record.underlays.some((underlay) => underlay.kind === "image");
      web.forEach((drawn, index) => {
        const where = `${name} ${index + 1}`;
        if (!hasImageUnderlay) expect(drawn.images, where).toBe(0);
        const drawsPerPage = record.output.kind === "sheet" ? (record.windows ?? []).length : 1;
        const pdfPagesKeptAsForms = record.underlays.filter((underlay) => underlay.file.endsWith(".pdf")).length * drawsPerPage;
        expect({ images: drawn.images, forms: drawn.forms, filledPaths: drawn.filledPaths, strokedPaths: drawn.strokedPaths }, where).toEqual({
          images: swift[index].images,
          forms: swift[index].forms + pdfPagesKeptAsForms,
          filledPaths: swift[index].filledPaths,
          strokedPaths: swift[index].strokedPaths,
        });
      });
    });
    expect(failures).toEqual([]);
  });

  test("PrintPdfEmbedsOnlyTheGlyphsItUses", async () => {
    const faces = ["Arimo-Bold", "Arimo-Regular", "BIZUDGothic-Bold", "BIZUDGothic-Regular"];
    const bundled = Object.fromEntries(faces.map((face) => [face, glyphCount(readFileSync(resolve(repositoryRoot, `fonts/${face}.ttf`)))])) as Record<string, number>;
    const failures = await failuresOverScenes((name) => {
      const fonts = embeddedFonts(Buffer.from(webSheetPdf(name)));
      expect(fonts.length > 0, name).toBe(sheetSceneRecord(name).pages.some((swiftPage) => swiftPage.fonts.length > 0));
      const names = fonts.map((font) => font.baseFont);
      expect(new Set(names.map((font) => font.split("+")[1])).size, name).toBe(names.length);
      const copiedFromUnderlays = new Set(
        sheetSceneRecord(name)
          .underlays.filter((underlay) => underlay.file.endsWith(".pdf"))
          .flatMap((underlay) => embeddedFonts(readFileSync(resolve(sheetPdf, name, underlay.file))).map((font) => font.baseFont)),
      );
      for (const font of fonts) {
        expect(font.baseFont, name).toMatch(/^[A-Z]{6}\+/u);
        const face = font.baseFont.split("+")[1];
        if (!(face in bundled)) {
          expect(copiedFromUnderlays.has(font.baseFont), `${name} ${font.baseFont}`).toBe(true);
          continue;
        }
        expect(font.glyphs, `${name} ${face}`).toBeLessThan(bundled[face] / 4);
        expect(font.hasToUnicode, `${name} ${face}`).toBe(true);
      }
    });
    expect(failures).toEqual([]);
  });
});
