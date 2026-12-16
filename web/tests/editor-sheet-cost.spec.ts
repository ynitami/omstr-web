import { expect, test, type Page } from "@playwright/test";
import { BEND_LEVELS, COURSE_ID, LEG_COUNT, LEG_SPAN, bentLegsEvent, type BendLevel } from "./fixtures/bentLegs.ts";
import { committedProject, drawn, enterStage, launchWithProject, mapState, pageOf, type Point } from "./support/mapPage.ts";
import { onPaper, openSheetOnPaper, sheetJson, sheetsOf, type PaperPoint, type SheetSpec } from "./support/sheetPage.ts";
import { drawnFrame, openPrintAreaPage, storedArea, useFrameTool } from "./support/printArea.ts";
import { wholeCourseScale } from "./support/bendDrag.ts";
import { eachPainted, finishMeasuring, installLatencyLog, recordCosts, startMeasuring, summary, type Measured } from "./support/frameTiming.ts";

const LEVELS: BendLevel[] = ["few", "mid", "many"];
const SAMPLES = 40;
const WORK_LIMIT_MS = 40;
const PRINT_SCALE = 15000;
const SPLITS_AT = [3, 6];
const COURSE_NAME = "曲線";
const MANUAL_CENTRE: Point = { x: 60, y: 0 };
const PAPER_CENTRES: PaperPoint[] = [
  { x: 60, y: 100 },
  { x: 150, y: 100 },
  { x: 240, y: 100 },
];
const EMPTY_PAPER: PaperPoint = { x: 150, y: 190 };

function sheetCostEvent(level: BendLevel): Record<string, unknown> {
  const project = bentLegsEvent(level) as { event: Record<string, unknown> & { courses: Record<string, unknown>[] } };
  const course = project.event.courses[0];
  course.printScale = PRINT_SCALE;
  course.symbolSizePercent = 100;
  course.drawsWholeMapInCircles = false;
  const elements = course.elements as { control: Record<string, unknown> }[];
  for (const index of SPLITS_AT) elements[index].control.split = { numbering: "continuing", startMark: "start" };
  const ranges = [{}, { after: `${COURSE_ID}-${SPLITS_AT[0]}` }, { after: `${COURSE_ID}-${SPLITS_AT[1]}` }];
  const sheet: SheetSpec = {
    id: "sheet-cost",
    name: "速さ",
    drawsTitle: false,
    windows: [
      { id: "window-manual", course: COURSE_ID, at: PAPER_CENTRES[0], shape: "rectangle", manual: { width: 50, height: 50, mapCenter: MANUAL_CENTRE }, range: ranges[0] },
      { id: "window-turned", course: COURSE_ID, at: PAPER_CENTRES[1], rotation: 30, range: ranges[1] },
      { id: "window-plain", course: COURSE_ID, at: PAPER_CENTRES[2], range: ranges[2] },
    ],
  };
  project.event.sheets = [sheetJson(sheet)];
  return { ...project, formatVersion: 11 };
}

async function windowOf(page: Page, id: string) {
  return sheetsOf(await committedProject(page))[0].windows.find((window) => window.id === id)!;
}

async function prepare(page: Page): Promise<void> {
  await enterStage(page, 2);
  await page.getByTestId("course-picker").selectOption({ label: COURSE_NAME });
  await drawn(page);
  const pointsPerMm = await wholeCourseScale(page);
  await page.evaluate(([centre, scale]) => window.omstrEditorTesting!.setViewport(centre, scale), [{ x: (LEG_COUNT * LEG_SPAN) / 2, y: 0 }, pointsPerMm] as const);
  await drawn(page);
  expect(await page.evaluate(() => window.omstrEditorTesting!.overlayKinds()), "分割の札を描いてから測る").toContain("split-tag");
  await enterStage(page, 4);
  await installLatencyLog(page);
}

async function measureDrag(page: Page, start: Point, step: (index: number) => Point): Promise<Measured> {
  await page.mouse.move(start.x, start.y);
  await drawn(page);
  await page.mouse.down();
  await drawn(page);
  await startMeasuring(page);
  await eachPainted(page, Array.from({ length: SAMPLES }, (_, index) => () => page.mouse.move(start.x + step(index).x, start.y + step(index).y)));
  const measured = await finishMeasuring(page, SAMPLES);
  await page.mouse.up();
  await drawn(page);
  return measured;
}

const SIDEWAYS = (index: number): Point => ({ x: (index + 1) * 3, y: ((index % 2) - 0.5) * 2 });

async function dragManualWindowOnTheMap(page: Page): Promise<Measured> {
  await openSheetOnPaper(page, "速さ");
  await page.getByTestId("window-row-1").click();
  await drawn(page);
  await page.getByTestId("show-map").click();
  await drawn(page);
  const state = await mapState(page);
  expect(state.paper).toBe(false);
  expect(state.selectedWindow).toBe("window-manual");
  const kinds = await page.evaluate(() => window.omstrEditorTesting!.overlayKinds());
  expect(kinds, "窓の枠と取っ手を描いてから測る").toEqual(expect.arrayContaining(["window-outline", "window-center-handle"]));
  const measured = await measureDrag(page, await pageOf(page, MANUAL_CENTRE), SIDEWAYS);
  expect((await windowOf(page, "window-manual")).manualFrame!.mapCenter, "手の窓の中心が動いた").not.toEqual(MANUAL_CENTRE);
  return measured;
}

async function dragPrintFrame(page: Page): Promise<Measured> {
  await openPrintAreaPage(page, COURSE_NAME);
  await useFrameTool(page);
  const frame = await drawnFrame(page);
  const before = await storedArea(page, COURSE_ID);
  const centre = { x: (frame.minX + frame.maxX) / 2, y: (frame.minY + frame.maxY) / 2 };
  const measured = await measureDrag(page, await pageOf(page, centre), SIDEWAYS);
  expect(await storedArea(page, COURSE_ID), "印刷範囲の枠が動いた").not.toEqual(before);
  return measured;
}

async function onThePaper(page: Page, row: number): Promise<void> {
  await openSheetOnPaper(page, "速さ");
  await page.getByTestId(`window-row-${row}`).click();
  await drawn(page);
  const kinds = await page.evaluate(() => window.omstrEditorTesting!.overlayKinds());
  expect(kinds, "紙の窓の枠と回す丸を描いてから測る").toEqual(expect.arrayContaining(["paper-window-outline", "paper-north-dial"]));
}

async function dragWindowOnPaper(page: Page): Promise<Measured> {
  await onThePaper(page, 2);
  const measured = await measureDrag(page, await pageOf(page, onPaper(PAPER_CENTRES[1])), SIDEWAYS);
  expect((await windowOf(page, "window-turned")).paperCenter, "紙の窓が動いた").not.toEqual(PAPER_CENTRES[1]);
  return measured;
}

async function turnDialOnPaper(page: Page): Promise<Measured> {
  await onThePaper(page, 2);
  const [dial] = await page.evaluate(() => window.omstrEditorTesting!.overlayAnchors("paper-north-dial"));
  const start = await pageOf(page, dial);
  const centre = await pageOf(page, onPaper(PAPER_CENTRES[1]));
  const radius = Math.hypot(start.x - centre.x, start.y - centre.y);
  const angle = Math.atan2(start.y - centre.y, start.x - centre.x);
  const measured = await measureDrag(page, start, (index) => {
    const turned = angle + ((index + 1) * Math.PI) / 120;
    return { x: centre.x + radius * Math.cos(turned) - start.x, y: centre.y + radius * Math.sin(turned) - start.y };
  });
  expect((await windowOf(page, "window-turned")).rotationDegrees, "紙の窓が回った").not.toBe(30);
  return measured;
}

async function panPaper(page: Page): Promise<Measured> {
  await onThePaper(page, 2);
  const before = await page.evaluate(() => window.omstrEditorTesting!.view().centre);
  const measured = await measureDrag(page, await pageOf(page, onPaper(EMPTY_PAPER)), SIDEWAYS);
  expect(await page.evaluate(() => window.omstrEditorTesting!.view().centre), "紙が動いた").not.toEqual(before);
  return measured;
}

const OPERATIONS: { name: string; title: string; measure: (page: Page) => Promise<Measured> }[] = [
  { name: "map-window", title: "段階 4 で選んだ手の窓の中心を地図で引く", measure: dragManualWindowOnTheMap },
  { name: "print-frame", title: "印刷範囲の枠を引く", measure: dragPrintFrame },
  { name: "paper-window", title: "紙で窓を引く", measure: dragWindowOnPaper },
  { name: "paper-dial", title: "紙で回す丸を引く", measure: turnDialOnPaper },
  { name: "paper-pan", title: "紙の空いた所を引く", measure: panPaper },
];

test.describe("シートと窓があっても、1 回の仕事は軽い", () => {
  test.describe.configure({ timeout: 240_000 });

  for (const operation of OPERATIONS) {
    test(`${operation.title}ときの 1 回の仕事の中央値は、曲げ点が多い段で ${WORK_LIMIT_MS} ms 以下`, async ({ playwright, browserName }) => {
      const results: Record<string, ReturnType<typeof summary>> = {};
      for (const level of LEVELS) {
        const { window: projects, pane } = await launchWithProject(playwright, browserName, `sheet-${operation.name}-${level}`, sheetCostEvent(level));
        try {
          await prepare(pane);
          const measured = await operation.measure(pane);
          expect(measured.latencies).toHaveLength(SAMPLES);
          expect(measured.works.length).toBeGreaterThanOrEqual(SAMPLES);
          results[level] = summary(measured);
        } finally {
          await projects.close();
        }
      }
      recordCosts("sheet-costs", operation.name, browserName, { bends: BEND_LEVELS, ratio: results.many.workMedian / results.few.workMedian, ...results });
      expect(results.many.workMedian, `多の段の仕事 中央値 ${results.many.workMedian.toFixed(1)} ms・p95 ${results.many.workP95.toFixed(1)} ms`).toBeLessThanOrEqual(WORK_LIMIT_MS);
    });
  }
});
