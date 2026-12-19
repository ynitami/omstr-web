import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { paperPictureLevel } from "../src/editor/paperPictureLevel.ts";
import { expectScreenCanvasPixels } from "./support/coarseCanvasEdges.ts";
import { judgeWithin, openPdfCheck, pdfFails, PIXELS_PER_MM, POINTS_PER_MM, TEXT_GROW_PIXELS, textRectOnPage, type PaperRect, type PixelRect } from "./support/coursePdf.ts";
import { testOutDir } from "./support/environment.ts";
import { drawn, mapState, mapView, type PaperPictureKey, type Point } from "./support/mapPage.ts";
import { overlayPixels, type CssRect } from "./support/overlayCanvas.ts";
import { encodePng, type RgbaImage } from "./support/png.ts";
import { dragPaper, onPaper, openSheetOnPaper } from "./support/sheetPage.ts";
import { textWithFontsOf } from "./support/sheetPdf.ts";
import { openScene, sceneProject, type SceneEvent } from "./support/sheetScenes.ts";

const SCENE = "sheet-two-windows";
const SHEET = "練習";
const SECOND_SHEET = "練習 2";
const PAPER = { width: 297, height: 210 };
const COMPARED_LEVEL = 8;
const CLEARANCE_SKIPPED_MM = 8;
const DESK_GRAY = Math.round(0.78 * 255);
const SELECTED_MARKS = ["paper-north-dial", "paper-angle-tag", "paper-angle-tag-text", "paper-size-tag", "paper-size-tag-text", "paper-size-handle"];
const OTHER_MAP = resolve(import.meta.dirname, "../../fixtures/ocad/synthetic-without-text.ocd");

type StoredSheet = { id: string; name: string; windows: { id: string; paperCenter: Point }[] };

function withSecondSheet(event: SceneEvent) {
  const sheets = event.sheets as unknown as StoredSheet[];
  const first = sheets[0];
  sheets.push({ ...structuredClone(first), id: "second-sheet", name: SECOND_SHEET, windows: [{ ...structuredClone(first.windows[0]), id: "second-window", paperCenter: { x: 100, y: 90 } }] });
}

function withoutNotices(event: SceneEvent) {
  const [sheet] = event.sheets as unknown as (StoredSheet & { windows: { rotationDegrees: number }[] })[];
  sheet.windows[0].paperCenter = { x: 84, y: 105 };
  sheet.windows[0].rotationDegrees = 0;
}

async function pictureState(pane: Page) {
  return pane.evaluate(() => window.omstrEditorProbe!.paperPicture());
}

async function paperPictureTasks(pane: Page): Promise<number> {
  return pane.evaluate(() => window.omstrEditorProbe!.startedWorkerTasks("paperPicture"));
}

async function revision(pane: Page): Promise<number> {
  return pane.evaluate(() => window.omstrEditorTesting!.revision());
}

async function shownPicture(pane: Page): Promise<PaperPictureKey> {
  await expect.poll(async () => {
    const state = await pictureState(pane);
    return state.shown !== null && !state.building;
  }, { timeout: 60_000 }).toBe(true);
  await drawn(pane);
  return (await pictureState(pane)).shown!;
}

async function lookAt(pane: Page, paper: Point, pointsPerMm: number): Promise<void> {
  await pane.evaluate(({ centre, pointsPerMm }) => window.omstrEditorTesting!.setViewport(centre, pointsPerMm), { centre: onPaper(paper), pointsPerMm });
  await drawn(pane);
}

async function lookAtWholePixels(pane: Page, paper: Point, pointsPerMm: number, ratio: number): Promise<void> {
  const centre = onPaper(paper);
  const topLeftOnBacking = async () => {
    await pane.evaluate(({ centre, pointsPerMm }) => window.omstrEditorTesting!.setViewport(centre, pointsPerMm), { centre, pointsPerMm });
    await drawn(pane);
    const point = await pane.evaluate(() => window.omstrEditorTesting!.screenPointOf({ x: 0, y: 210 }));
    return { x: point.x * ratio, y: point.y * ratio };
  };
  const first = await topLeftOnBacking();
  centre.x += (first.x - Math.round(first.x)) / ratio / pointsPerMm;
  centre.y -= (first.y - Math.round(first.y)) / ratio / pointsPerMm;
  const aligned = await topLeftOnBacking();
  expect(Math.abs(aligned.x - Math.round(aligned.x)) + Math.abs(aligned.y - Math.round(aligned.y))).toBeLessThan(0.01);
}

async function cssOfPaper(pane: Page, paper: Point): Promise<Point> {
  return pane.evaluate((point) => window.omstrEditorTesting!.screenPointOf(point), onPaper(paper));
}

async function visiblePaper(pane: Page): Promise<CssRect> {
  const box = await pane.evaluate(() => window.omstrEditorTesting!.canvasBox());
  const topLeft = await cssOfPaper(pane, { x: CLEARANCE_SKIPPED_MM, y: CLEARANCE_SKIPPED_MM });
  const bottomRight = await cssOfPaper(pane, { x: PAPER.width - CLEARANCE_SKIPPED_MM, y: PAPER.height - CLEARANCE_SKIPPED_MM });
  const left = Math.max(0, Math.ceil(topLeft.x));
  const top = Math.max(0, Math.ceil(topLeft.y));
  return { left, top, width: Math.floor(Math.min(box.width, bottomRight.x)) - left, height: Math.floor(Math.min(box.height, bottomRight.y)) - top };
}

async function exportedSheetPdf(pane: Page): Promise<Uint8Array> {
  await pane.getByTestId("export-menu-open").click();
  const [download] = await Promise.all([pane.waitForEvent("download"), pane.getByTestId("export-sheet-pdf").click()]);
  return new Uint8Array(readFileSync(await download.path()));
}

async function writtenPaper(pane: Page, pdf: Uint8Array, area: CssRect, ratio: number): Promise<{ picture: RgbaImage; texts: PixelRect[] }> {
  const pointsPerMm = (await mapView(pane)).pointsPerMm;
  const topLeft = await pane.evaluate(() => window.omstrEditorTesting!.screenPointOf({ x: 0, y: 210 }));
  const minX = (area.left - topLeft.x) / pointsPerMm;
  const minYFromTop = (area.top - topLeft.y) / pointsPerMm;
  const width = area.width / pointsPerMm;
  const height = area.height / pointsPerMm;
  const checker = await pane.context().newPage();
  try {
    await openPdfCheck(checker);
    const raster = await checker.evaluate((request) => window.omstrPdfCheck.raster(request), {
      pdf: Buffer.from(pdf).toString("base64"),
      page: 1,
      pixelsPerMm: COMPARED_LEVEL,
      paper: [minX, PAPER.height - minYFromTop - height, width, height] as PaperRect,
    });
    const scale = COMPARED_LEVEL / PIXELS_PER_MM;
    const left = minX * COMPARED_LEVEL;
    const top = minYFromTop * COMPARED_LEVEL;
    const texts = (await textWithFontsOf(checker, pdf))
      .filter((item) => item.page === 1)
      .map((item) => textRectOnPage(item, PAPER.height * POINTS_PER_MM, 0))
      .map((rect) => ({
        minX: Math.floor(rect.minX * scale - left) - TEXT_GROW_PIXELS * ratio,
        minY: Math.floor(rect.minY * scale - top) - TEXT_GROW_PIXELS * ratio,
        maxX: Math.ceil(rect.maxX * scale - left) + TEXT_GROW_PIXELS * ratio,
        maxY: Math.ceil(rect.maxY * scale - top) + TEXT_GROW_PIXELS * ratio,
      }));
    return { picture: { width: raster.width, height: raster.height, data: new Uint8Array(Buffer.from(raster.pixels, "base64")) }, texts };
  } finally {
    await checker.close();
  }
}

function croppedTo(image: RgbaImage, width: number, height: number): RgbaImage {
  const data = new Uint8Array(width * height * 4);
  for (let y = 0; y < height; y++) data.set(image.data.subarray(y * image.width * 4, (y * image.width + width) * 4), y * width * 4);
  return { width, height, data };
}

async function marksOnBacking(pane: Page, area: CssRect, ratio: number): Promise<PixelRect[]> {
  const paths = await pane.evaluate((kinds) => kinds.flatMap((kind) => window.omstrEditorTesting!.overlayScreenPaths(kind)), SELECTED_MARKS);
  const rects: PixelRect[] = [];
  for (const path of paths) {
    const anchor = await pane.evaluate((point) => window.omstrEditorTesting!.screenPointOf(point), path.anchor);
    const xs = path.points.map((point) => anchor.x + point.x);
    const ys = path.points.map((point) => anchor.y - point.y);
    const grow = 4;
    rects.push({
      minX: Math.floor((Math.min(...xs) - grow - area.left) * ratio),
      minY: Math.floor((Math.min(...ys) - grow - area.top) * ratio),
      maxX: Math.ceil((Math.max(...xs) + grow - area.left) * ratio),
      maxY: Math.ceil((Math.max(...ys) + grow - area.top) * ratio),
    });
  }
  return rects;
}

async function selectedWindowInside(pane: Page, area: CssRect, ratio: number): Promise<PixelRect> {
  const [outline] = await pane.evaluate(() => window.omstrEditorTesting!.overlayItemPoints("paper-window-outline"));
  const corners = await Promise.all(outline.map((point) => pane.evaluate((at) => window.omstrEditorTesting!.screenPointOf(at), point)));
  const xs = corners.map((point) => point.x);
  const ys = corners.map((point) => point.y);
  const inset = 0.2;
  const [minX, maxX] = [Math.min(...xs), Math.max(...xs)];
  const [minY, maxY] = [Math.min(...ys), Math.max(...ys)];
  return {
    minX: Math.ceil((minX + (maxX - minX) * inset - area.left) * ratio),
    minY: Math.ceil((minY + (maxY - minY) * inset - area.top) * ratio),
    maxX: Math.floor((maxX - (maxX - minX) * inset - area.left) * ratio),
    maxY: Math.floor((maxY - (maxY - minY) * inset - area.top) * ratio),
  };
}

async function deskShadeBelowPaper(pane: Page): Promise<{ inside: number; nearEdge: number; farFromEdge: number }> {
  const edge = await cssOfPaper(pane, { x: PAPER.width / 2, y: PAPER.height });
  const grayAt = async (dy: number) => (await overlayPixels(pane, { left: Math.round(edge.x), top: Math.round(edge.y) + dy, width: 1, height: 1 }, "css")).data[0];
  return { inside: await grayAt(-3), nearEdge: await grayAt(2), farFromEdge: await grayAt(40) };
}

test.describe("紙で見る画面の絵", () => {
  test("ThePaperPictureIsBuiltInAWorkerAndKeyedByTheSheet", async ({ playwright, browserName }) => {
    expect(paperPictureLevel(100, { width: 420, height: 297 })).toBe(8);
    expect(paperPictureLevel(100, PAPER)).toBe(16);
    expect(paperPictureLevel(3, PAPER)).toBe(4);
    expect(paperPictureLevel(6, PAPER)).toBe(8);

    const { window: projects, pane } = await openScene(playwright, browserName, "paper-picture-keys", sceneProject(SCENE, (bytes) => bytes, withSecondSheet), { deviceScaleFactor: 2 });
    try {
      expect(await pane.evaluate(() => window.devicePixelRatio)).toBe(2);
      await openSheetOnPaper(pane, SHEET);
      await lookAt(pane, { x: 150, y: 105 }, 3);
      const first = await shownPicture(pane);
      expect(first.sheet).toBe("id-4");
      expect(first.pixelsPerMillimetre).toBe(paperPictureLevel(3 * 2, PAPER));
      expect(first.pixelsPerMillimetre).toBeGreaterThan(paperPictureLevel(3, PAPER));
      expect(first.document).toBe(await revision(pane));
      const built = await paperPictureTasks(pane);
      expect(built).toBeGreaterThanOrEqual(1);

      await lookAt(pane, { x: 120, y: 90 }, 3);
      await drawn(pane);
      expect(await paperPictureTasks(pane), "同じ鍵では作り直さない").toBe(built);

      await lookAt(pane, { x: 150, y: 105 }, 1.5);
      expect((await shownPicture(pane)).pixelsPerMillimetre).toBe(4);
      expect(await paperPictureTasks(pane), "倍率の段が変わると作り直す").toBe(built + 1);

      const before = await revision(pane);
      await openSheetOnPaper(pane, SECOND_SHEET);
      await lookAt(pane, { x: 150, y: 105 }, 1.5);
      expect((await shownPicture(pane)).sheet).toBe("second-sheet");
      expect(await revision(pane)).toBe(before);
      const afterSwitch = await paperPictureTasks(pane);
      expect(afterSwitch, "シートを替えると作り直す").toBeGreaterThan(built + 1);
      await openSheetOnPaper(pane, SHEET);
      await lookAt(pane, { x: 150, y: 105 }, 1.5);
      const back = await shownPicture(pane);
      expect(back.sheet).toBe("id-4");
      expect(await paperPictureTasks(pane), "前のシートに戻ると作り直す").toBeGreaterThan(afterSwitch);

      await lookAt(pane, { x: 150, y: 105 }, 1.5);
      await pane.evaluate(() => window.omstrEditorProbe!.holdNextPaperPicture(3_000));
      const shownBeforeMove = (await pictureState(pane)).shown;
      await dragPaper(pane, { x: 230, y: 120 }, { x: 236, y: 126 });
      const whileMoving = await pictureState(pane);
      expect(whileMoving.building, "窓を動かすと作り直す").toBe(true);
      expect(whileMoving.shown, "作り直す間は前の絵を出す").toEqual(shownBeforeMove);
      const moved = await shownPicture(pane);
      expect(moved.document).toBe(await revision(pane));
      expect(moved.document).toBeGreaterThan(shownBeforeMove!.document);

      await pane.evaluate(() => window.omstrEditorProbe!.holdNextPaperPicture(4_000));
      await dragPaper(pane, { x: 236, y: 126 }, { x: 240, y: 130 });
      await dragPaper(pane, { x: 240, y: 130 }, { x: 244, y: 134 });
      const last = await revision(pane);
      expect((await shownPicture(pane)).document).toBe(last);
      await pane.waitForTimeout(4_500);
      await drawn(pane);
      expect((await pictureState(pane)).shown!.document, "遅れて届いた前の鍵の絵を捨てる").toBe(last);

      const onUnderlays = async (change: () => Promise<void>) => {
        const before = await paperPictureTasks(pane);
        await pane.getByTestId("page-menu").selectOption("underlays");
        await drawn(pane);
        await change();
        await drawn(pane);
        await openSheetOnPaper(pane, SHEET);
        const shown = await shownPicture(pane);
        expect(shown.pixelsPerMillimetre).toBe(4);
        return { shown, built: (await paperPictureTasks(pane)) - before };
      };
      const gray = await onUnderlays(() => pane.getByTestId("underlay-grayscale").check());
      expect(gray.shown.document).toBe(await revision(pane));
      expect(gray.built, "下絵を白黒にすると作り直す").toBe(1);
      const dim = await onUnderlays(async () => {
        await pane.getByTestId("underlay-dim").fill("40");
        await pane.getByTestId("underlay-dim").dispatchEvent("change");
      });
      expect(dim.shown.document).toBe(await revision(pane));
      expect(dim.built, "下絵を薄くすると作り直す").toBe(1);
      const beforeReplace = await revision(pane);
      const replaced = await onUnderlays(async () => {
        await pane.getByTestId("underlay-relink-file").setInputFiles({ name: "synthetic.ocd", mimeType: "application/octet-stream", buffer: readFileSync(OTHER_MAP) });
        await expect.poll(() => pane.evaluate(() => window.omstrEditorTesting!.underlayWork().loads)).toBe(1);
      });
      expect(await revision(pane), "文書は変わらず、下絵の世代だけが変わる").toBe(beforeReplace);
      expect(replaced.built, "下絵の世代が変わると作り直す").toBe(1);

      await lookAt(pane, { x: PAPER.width / 2, y: PAPER.height / 2 }, 2.5);
      await shownPicture(pane);
      const shade = await deskShadeBelowPaper(pane);
      test.info().annotations.push({ type: "紙の下の灰色", description: JSON.stringify(shade) });
      expect(Math.abs(shade.farFromEdge - DESK_GRAY), "影の外は机の色").toBeLessThanOrEqual(1);
      expect(shade.nearEdge, "紙の下の縁に影が落ちる").toBeLessThan(DESK_GRAY - 8);
      expect(shade.inside, "影は紙の絵の外にだけ落ちる").toBeGreaterThan(DESK_GRAY);

      const records = (await pictureState(pane)).built;
      test.info().annotations.push({ type: "紙の絵を作った時間", description: JSON.stringify(records.map((record) => ({ sheet: record.key.sheet, level: record.key.pixelsPerMillimetre, builtMs: Math.round(record.builtMs), pdfMs: Math.round(record.timings.pdfMs), rasterMs: Math.round(record.timings.rasterMs), wasmMemoryBytes: record.wasmMemoryBytes }))) });
      expect(await pane.evaluate(() => window.omstrEditorProbe!.mainThreadPdfWrites()), "主スレッドでは PDF を作らない").toBe(0);
    } finally {
      await projects.close();
    }
  });

  test("ThePaperPictureIsTheSheetPdfPage", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await openScene(playwright, browserName, "paper-picture-pdf", sceneProject(SCENE, (bytes) => bytes, withoutNotices));
    try {
      await openSheetOnPaper(pane, SHEET);
      expect((await mapState(pane)).sheets?.open?.notices, "札の枠が絵に重ならない").toEqual([]);
      const exported = await exportedSheetPdf(pane);
      const ratio = await pane.evaluate(() => window.devicePixelRatio);
      await lookAtWholePixels(pane, { x: 190, y: 110 }, COMPARED_LEVEL / ratio, ratio);
      expect((await shownPicture(pane)).pixelsPerMillimetre).toBe(COMPARED_LEVEL);

      const area = await visiblePaper(pane);
      const written = await writtenPaper(pane, exported, area, ratio);
      const judgeArea = async (label: string, inside: PixelRect | null, excluded: PixelRect[]) => {
        const shown = await overlayPixels(pane, area, "backing");
        const width = Math.min(shown.width, written.picture.width);
        const height = Math.min(shown.height, written.picture.height);
        const [canvas, pdf] = [croppedTo(shown, width, height), croppedTo(written.picture, width, height)];
        writeFileSync(resolve(testOutDir, `${browserName}-paper-picture-${label}.png`), encodePng(canvas));
        writeFileSync(resolve(testOutDir, `${browserName}-paper-picture-${label}-pdf.png`), encodePng(pdf));
        const judgement = judgeWithin(pdf, canvas, inside ?? { minX: 0, minY: 0, maxX: width, maxY: height }, [...written.texts, ...excluded]);
        test.info().annotations.push({ type: `紙の絵と PDF（${label}）`, description: JSON.stringify(judgement) });
        expect(judgement.counted, `${label}の絵に地図がある`).toBeGreaterThan(1000);
        expectScreenCanvasPixels(browserName, () => expect(pdfFails(judgement), `${label}の画素 ${JSON.stringify(judgement)}`).toBe(false));
      };
      await judgeArea("選んでいない窓", null, []);

      await pane.mouse.click(...(Object.values(await pane.evaluate((point) => {
        const box = window.omstrEditorTesting!.canvasBox();
        const at = window.omstrEditorTesting!.screenPointOf(point);
        return { x: box.left + at.x, y: box.top + at.y };
      }, onPaper({ x: 230, y: 120 }))) as [number, number]));
      await drawn(pane);
      expect((await mapState(pane)).selectedWindow).toBe("w-A-0.0-230");
      expect((await pictureState(pane)).building, "窓を選んでも絵は作り直さない").toBe(false);
      await judgeArea("選んだ窓", await selectedWindowInside(pane, area, ratio), await marksOnBacking(pane, area, ratio));
    } finally {
      await projects.close();
    }
  });
});
