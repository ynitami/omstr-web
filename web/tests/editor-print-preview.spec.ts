import { expect, test, type Page } from "@playwright/test";
import { writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { judgeWithin, openPdfCheck, pdfFails, PIXELS_PER_MM, POINTS_PER_MM, rasterize, sceneRecord, TEXT_GROW_PIXELS, textRectOnPage, type PaperRect, type PixelRect } from "./support/coursePdf.ts";
import { drawn, enterStage, mapState, mapView } from "./support/mapPage.ts";
import { farthestMm, mapOfPaper, PAPER_DISTANCE_MM, paperOfMap, type Page as PrintedPaper, type PaperRectMm } from "./support/pastedTable.ts";
import { encodePng, type RgbaImage } from "./support/png.ts";
import { openPrintAreaPage } from "./support/printArea.ts";
import { sheetSceneRecord, textWithFontsOf, webSheetPdf } from "./support/sheetPdf.ts";
import { testOutDir } from "./support/environment.ts";
import { coursePdfSceneProject, openScene, sceneProject, type SceneEvent } from "./support/sheetScenes.ts";

const TABLE_SCENE = "map-table-a4-portrait";
const TABLE_COURSE = "A";
const OVERVIEW_SCENE = "circles-overview-RA";
const FORKED_COURSE = "RA";
const PREVIEW_MARGIN_PX = 120;
const OVERVIEW_NOTE = "画面は全体図で、PDF と同じです。枝の文字は青い札で示します。編集するときはバリエーションに戻します";
const REPRESENTATIVE_NOTE = (name: string) => `画面は代表のバリエーション「${name}」です。PDF は全体図（番号なし）になります`;

function printedPaperOf(event: SceneEvent, course: string): PrintedPaper {
  const found = event.courses.find((each) => each.id === course)!;
  return { paper: [210, 297], printArea: found.printArea!, paperPerCanonical: event.mapScale / found.printScale! };
}

function anchoredCorner(page: PrintedPaper, rect: PaperRectMm): { x: number; y: number } {
  const left = (rect.minX + rect.maxX) / 2 < page.paper[0] / 2 ? rect.minX : rect.maxX;
  const edge = (rect.minY + rect.maxY) / 2 < page.paper[1] / 2 ? rect.minY : rect.maxY;
  return { x: left, y: edge };
}

function cornerDistanceMm(page: PrintedPaper, ours: PaperRectMm, theirs: PaperRectMm): number {
  const a = anchoredCorner(page, ours);
  const b = anchoredCorner(page, theirs);
  return Math.max(Math.abs(a.x - b.x), Math.abs(a.y - b.y));
}

function rectOfRecord([x, y, width, height]: PaperRect): PaperRectMm {
  return { minX: x, minY: y, maxX: x + width, maxY: y + height };
}

async function drawnOnPaper(pane: Page, page: PrintedPaper, kind: string): Promise<PaperRectMm | null> {
  const points = await pane.evaluate((wanted) => window.omstrEditorTesting!.overlayPoints(wanted), kind);
  return boundsOnPaper(page, points);
}

async function labelGroundOnPaper(pane: Page, page: PrintedPaper, kind: string): Promise<PaperRectMm | null> {
  const [ground] = await pane.evaluate((wanted) => window.omstrEditorTesting!.overlayItemPoints(wanted), kind);
  return ground ? boundsOnPaper(page, ground) : null;
}

function boundsOnPaper(page: PrintedPaper, points: { x: number; y: number }[]): PaperRectMm | null {
  if (points.length === 0) return null;
  const onPaper = points.map((point) => paperOfMap(page, point));
  return { minX: Math.min(...onPaper.map((point) => point.x)), minY: Math.min(...onPaper.map((point) => point.y)), maxX: Math.max(...onPaper.map((point) => point.x)), maxY: Math.max(...onPaper.map((point) => point.y)) };
}

function sceneOf(load: (edit: (event: SceneEvent) => void) => ReturnType<typeof sceneProject>) {
  let event: SceneEvent | null = null;
  const scene = load((found) => {
    event = found;
  });
  return { scene, event: event! };
}

async function previewPixels(pane: Page, page: PrintedPaper, frame: PaperRectMm): Promise<RgbaImage> {
  const box = await pane.evaluate(() => window.omstrEditorTesting!.canvasBox());
  const cssPerMap = PIXELS_PER_MM * page.paperPerCanonical;
  const topLeft = mapOfPaper(page, { x: frame.minX, y: frame.maxY });
  const centre = { x: topLeft.x - (PREVIEW_MARGIN_PX - box.width / 2) / cssPerMap, y: topLeft.y + (PREVIEW_MARGIN_PX - box.height / 2) / cssPerMap };
  const cornerOnCanvas = async () => {
    await pane.evaluate(({ centre, cssPerMap }) => window.omstrEditorTesting!.setViewport(centre, cssPerMap), { centre, cssPerMap });
    await drawn(pane);
    return pane.evaluate((point) => window.omstrEditorTesting!.screenPointOf(point), topLeft);
  };
  const first = await cornerOnCanvas();
  centre.x += (first.x - Math.round(first.x)) / cssPerMap;
  centre.y -= (first.y - Math.round(first.y)) / cssPerMap;
  const corner = await cornerOnCanvas();
  expect(Math.abs(corner.x - Math.round(corner.x)) + Math.abs(corner.y - Math.round(corner.y))).toBeLessThan(0.01);
  expect((await mapView(pane)).pointsPerMm).toBeCloseTo(cssPerMap, 9);
  const width = Math.round((frame.maxX - frame.minX) * PIXELS_PER_MM);
  const height = Math.round((frame.maxY - frame.minY) * PIXELS_PER_MM);
  const pixels = await pane.evaluate(
    ({ left, top, width, height }) => {
      const overlay = document.querySelector<HTMLCanvasElement>('[data-testid="map-overlay"]')!;
      const ratio = overlay.width / overlay.getBoundingClientRect().width;
      const backing = overlay.getContext("2d")!.getImageData(Math.round(left * ratio), Math.round(top * ratio), Math.round(width * ratio), Math.round(height * ratio)).data;
      const step = Math.round(ratio);
      const rowLength = Math.round(width * ratio);
      const out: number[] = [];
      for (let y = 0; y < height; y++) {
        for (let x = 0; x < width; x++) {
          const sums = [0, 0, 0];
          for (let dy = 0; dy < step; dy++) {
            for (let dx = 0; dx < step; dx++) {
              const offset = ((y * step + dy) * rowLength + x * step + dx) * 4;
              const alpha = backing[offset + 3] / 255;
              for (let channel = 0; channel < 3; channel++) sums[channel] += backing[offset + channel] * alpha + 255 * (1 - alpha);
            }
          }
          out.push(...sums.map((sum) => Math.round(sum / (step * step))), 255);
        }
      }
      return out;
    },
    { left: Math.round(corner.x), top: Math.round(corner.y), width, height },
  );
  return { width, height, data: Uint8Array.from(pixels) };
}

async function writtenTable(pane: Page, pdf: Uint8Array, frame: PaperRectMm, paperHeight: number): Promise<{ picture: RgbaImage; texts: PixelRect[] }> {
  const checker = await pane.context().newPage();
  try {
    await openPdfCheck(checker);
    const picture = await rasterize(checker, pdf, 1, [frame.minX, frame.minY, frame.maxX - frame.minX, frame.maxY - frame.minY]);
    const left = frame.minX * PIXELS_PER_MM;
    const top = (paperHeight - frame.maxY) * PIXELS_PER_MM;
    const texts = (await textWithFontsOf(checker, pdf))
      .filter((item) => item.page === 1)
      .map((item) => textRectOnPage(item, paperHeight * POINTS_PER_MM, TEXT_GROW_PIXELS))
      .map((rect) => ({ minX: rect.minX - Math.floor(left), minY: rect.minY - Math.floor(top), maxX: rect.maxX - Math.floor(left), maxY: rect.maxY - Math.floor(top) }));
    return { picture, texts };
  } finally {
    await checker.close();
  }
}

test.describe("印刷の下見", () => {
  test("ThePrintPreviewDrawsThePastedTableAndTheLabelAvoidsIt", async ({ playwright, browserName }) => {
    const record = sheetSceneRecord(TABLE_SCENE);
    const swift = record.pages[0];
    const { scene, event } = sceneOf((edit) => sceneProject(TABLE_SCENE, undefined, edit));
    const page = printedPaperOf(event, TABLE_COURSE);
    const { window: projects, pane } = await openScene(playwright, browserName, "print-preview-table", scene);
    try {
      await openPrintAreaPage(pane, TABLE_COURSE);
      const table = (await drawnOnPaper(pane, page, "printed-descriptions"))!;
      expect(farthestMm(table, rectOfRecord(swift.descriptions!.frame)), "下見の定義表（紙の mm）").toBeLessThanOrEqual(PAPER_DISTANCE_MM);
      const label = (await labelGroundOnPaper(pane, page, "printed-label"))!;
      const swiftLabel = { minX: swift.label!.origin[0], minY: swift.label!.origin[1], maxX: swift.label!.origin[0] + swift.label!.size[0], maxY: swift.label!.origin[1] + swift.label!.size[1] };
      expect(cornerDistanceMm(page, label, swiftLabel), `下見の札の寄せた角（紙の mm） ${JSON.stringify({ label, swiftLabel })}`).toBeLessThanOrEqual(PAPER_DISTANCE_MM);
      expect(label.minX >= table.maxX || label.maxX <= table.minX || label.minY >= table.maxY || label.maxY <= table.minY, "札が表と重ならない").toBe(true);
      expect(await pane.evaluate(() => window.omstrEditorTesting!.overlayKinds())).not.toContain("representative-label");

      const frame = rectOfRecord(swift.descriptions!.frame);
      const shown = await previewPixels(pane, page, frame);
      const written = await writtenTable(pane, webSheetPdf(TABLE_SCENE), frame, page.paper[1]);
      writeFileSync(resolve(testOutDir, `${browserName}-print-preview-table.png`), encodePng(shown));
      writeFileSync(resolve(testOutDir, `${browserName}-print-preview-table-pdf.png`), encodePng(written.picture));
      const judgement = judgeWithin(written.picture, shown, { minX: 0, minY: 0, maxX: shown.width, maxY: shown.height }, written.texts);
      test.info().annotations.push({ type: "下見の表と PDF の表", description: JSON.stringify(judgement) });
      expect(pdfFails(judgement), `下見の表と PDF の表の画素 ${JSON.stringify(judgement)}`).toBe(false);
    } finally {
      await projects.close();
    }
  });

  test("AForkedCoursePreviewSaysThePdfIsTheOverview", async ({ playwright, browserName }) => {
    const record = sceneRecord(OVERVIEW_SCENE);
    const swift = record.pages[0];
    const { scene, event } = sceneOf((edit) => coursePdfSceneProject(OVERVIEW_SCENE, edit));
    const page = printedPaperOf(event, FORKED_COURSE);
    const { window: projects, pane } = await openScene(playwright, browserName, "print-preview-forked", scene);
    try {
      await openPrintAreaPage(pane, FORKED_COURSE);
      const representative = (await mapState(pane)).forks!.variations[0].name;
      const lines = (await mapState(pane)).status.lines;
      expect(lines).toContain(REPRESENTATIVE_NOTE(representative));
      const kinds = await pane.evaluate(() => window.omstrEditorTesting!.overlayKinds());
      expect(kinds).not.toContain("printed-label");
      expect(kinds).toContain("representative-label");

      await enterStage(pane, 2);
      await pane.getByTestId("outline-page-forks").click();
      await drawn(pane);
      await pane.getByTestId("course-display-overview").click();
      await drawn(pane);
      await openPrintAreaPage(pane, FORKED_COURSE);
      expect((await mapState(pane)).overview).toBe(true);
      expect((await mapState(pane)).status.lines).toContain(OVERVIEW_NOTE);
      const label = (await labelGroundOnPaper(pane, page, "printed-label"))!;
      const swiftLabel = { minX: swift.label!.origin[0], minY: swift.label!.origin[1], maxX: swift.label!.origin[0] + swift.label!.size[0], maxY: swift.label!.origin[1] + swift.label!.size[1] };
      expect(cornerDistanceMm(page, label, swiftLabel), `全体図の札の寄せた角（紙の mm） ${JSON.stringify({ label, swiftLabel })}`).toBeLessThanOrEqual(PAPER_DISTANCE_MM);
      expect(await pane.evaluate(() => window.omstrEditorTesting!.overlayKinds())).not.toContain("representative-label");
      const paper = (await drawnOnPaper(pane, page, "print-frame"))!;
      expect(farthestMm(paper, rectOfRecord(swift.printAreaOnPaper)), "紙（紙の mm）").toBeLessThanOrEqual(PAPER_DISTANCE_MM);
    } finally {
      await projects.close();
    }
  });
});
