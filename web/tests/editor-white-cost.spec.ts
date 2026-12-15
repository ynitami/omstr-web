import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { BEND_LEVELS, COURSE_ID, LEG_COUNT, LEG_SPAN, WAVE_HEIGHT, bentLegsEvent, segmentMiddle, type BendLevel } from "./fixtures/bentLegs.ts";
import { coursePaint } from "./support/canvasScenes.ts";
import { chooseSlot, clickMap, drawn, enterStage, importProject, mapState, openInEditor, pageOf, type Point } from "./support/mapPage.ts";
import { launchProjects } from "./support/projects.ts";
import { OCAD_UNDERLAY } from "./support/mapSymbolsPage.ts";
import { dragBend, wholeCourseScale } from "./support/bendDrag.ts";
import { eachPainted, finishMeasuring, installLatencyLog, recordCosts, startMeasuring, summary, type Measured } from "./support/frameTiming.ts";

const LEVELS: BendLevel[] = ["few", "mid", "many"];
const SAMPLES = 40;
const WORK_LIMIT_MS = 40;
const SELECTED_LEG = 4;
const OCAD_FOLDER = resolve(coursePaint, "white-corridor-100-ocad-insert");

function whiteBentLegsEvent(level: BendLevel): Record<string, unknown> {
  const project = bentLegsEvent(level) as { event: Record<string, unknown> & { courses: Record<string, unknown>[] } };
  const ocad = JSON.parse(readFileSync(resolve(OCAD_FOLDER, "project.json"), "utf8")) as { event: { underlays: Record<string, unknown>[] } };
  const underlay = { ...ocad.event.underlays[0], toReference: { a: 1, b: 0, c: 0, d: 1, tx: SELECTED_LEG * LEG_SPAN - 60, ty: 60 } };
  project.event.underlays = [underlay];
  project.event.referenceUnderlayID = OCAD_UNDERLAY;
  project.event.mapScale = 10000;
  const course = project.event.courses[0];
  const elements = course.elements as { control: { id: string } }[];
  course.symbolSizePercent = 100;
  course.drawsWholeMapInCircles = true;
  course.symbolHiding = [{ underlay: OCAD_UNDERLAY, hiddenEverywhere: ["403.0"], hiddenInWhite: [] }];
  course.mask = {
    sections: [
      {
        id: "section-all",
        first: elements[0].control.id,
        last: elements.at(-1)!.control.id,
        style: "window",
        radius: { value: 75, unit: "groundMetres" },
        width: { value: 100, unit: "groundMetres" },
      },
    ],
    edits: [],
    keepClear: { value: 1, unit: "printMillimetres" },
    whiteContent: "white",
    whiteOpacityPercent: 100,
  };
  return { ...project, formatVersion: 11 };
}

async function launchWhite(playwright: Parameters<typeof launchProjects>[0], browserName: string, label: string, level: BendLevel) {
  const window = await launchProjects(playwright, browserName, label);
  await importProject(window.page, label, whiteBentLegsEvent(level), { [OCAD_UNDERLAY]: readFileSync(resolve(OCAD_FOLDER, "synthetic.ocd")) });
  const pane = await openInEditor(window.page, 0);
  await expect.poll(async () => (await mapState(pane)).underlays.every((underlay: { status: { kind: string } }) => underlay.status.kind === "loaded")).toBe(true);
  return { window, pane };
}

async function prepare(page: Page, bends: number): Promise<void> {
  await enterStage(page, 3);
  await page.evaluate((course) => window.omstrEditorTesting!.show(course, false), COURSE_ID);
  await drawn(page);
  const pointsPerMm = await wholeCourseScale(page);
  await page.evaluate(([centre, scale]) => window.omstrEditorTesting!.setViewport(centre, scale), [{ x: (LEG_COUNT * LEG_SPAN) / 2, y: 0 }, pointsPerMm] as const);
  await drawn(page);
  await expect.poll(() => page.evaluate(() => window.omstrEditorTesting!.buildingHiddenSymbols())).toBe(false);
  await drawn(page);
  const layers = await page.evaluate(() => window.omstrEditorTesting!.layers());
  expect(
    layers.filter((layer) => layer.clips).map((layer) => layer.id),
    "円の中の層を描いてから測る",
  ).toEqual([`underlay-${OCAD_UNDERLAY}-below-circles`, `underlay-${OCAD_UNDERLAY}-above-circles`]);
  expect(await page.evaluate(() => window.omstrEditorTesting!.white()), "白を描いてから測る").not.toBeNull();
  await clickMap(page, segmentMiddle(SELECTED_LEG, bends, Math.floor((bends + 1) / 2)));
  expect((await mapState(page)).selection?.kind, "曲線のレッグを選んで曲げ点の取っ手を出す").toBe("leg");
  await installLatencyLog(page);
}

async function onTheMap(page: Page, candidates: Point[]): Promise<Point> {
  for (const candidate of candidates) {
    const at = await pageOf(page, candidate);
    if (await page.evaluate((point) => document.elementFromPoint(point.x, point.y)?.getAttribute("data-testid") === "map-canvas", at)) return at;
  }
  throw new Error("カードに隠れていない地図の点が無い");
}

const AWAY_FROM_THE_CARD: Point[] = [1.5, 2.5, 6.5, 7.5].flatMap((legs) => [-3, 3].map((waves) => ({ x: LEG_SPAN * legs, y: WAVE_HEIGHT * waves })));

async function pan(page: Page): Promise<Measured> {
  const start = await onTheMap(page, AWAY_FROM_THE_CARD);
  await page.mouse.move(start.x, start.y);
  await page.getByTestId("map-canvas").focus();
  await page.keyboard.down(" ");
  await page.mouse.down();
  await startMeasuring(page);
  await eachPainted(page, Array.from({ length: SAMPLES }, (_, index) => () => page.mouse.move(start.x + (index + 1) * 3, start.y + ((index % 2) - 0.5) * 2)));
  const measured = await finishMeasuring(page, SAMPLES);
  await page.mouse.up();
  await page.keyboard.up(" ");
  return measured;
}

async function zoom(page: Page): Promise<Measured> {
  const centre = await pageOf(page, { x: (LEG_COUNT * LEG_SPAN) / 2, y: 0 });
  await page.mouse.move(centre.x, centre.y);
  await drawn(page);
  await page.keyboard.down("Alt");
  await startMeasuring(page);
  await eachPainted(page, Array.from({ length: SAMPLES }, (_, index) => () => page.mouse.wheel(0, index % 2 === 0 ? -20 : 20)));
  const measured = await finishMeasuring(page, SAMPLES);
  await page.keyboard.up("Alt");
  return measured;
}

async function drawWhite(page: Page): Promise<Measured> {
  await chooseSlot(page, "addWhite");
  await page.getByTestId("dock-white-shape-rectangle").click();
  await drawn(page);
  const undoBefore = (await mapState(page)).undo.count;
  const start = await onTheMap(page, AWAY_FROM_THE_CARD);
  await page.mouse.move(start.x, start.y);
  await drawn(page);
  await page.mouse.down();
  await drawn(page);
  await startMeasuring(page);
  await eachPainted(page, Array.from({ length: SAMPLES }, (_, index) => () => page.mouse.move(start.x + (index + 1) * 4, start.y + (index + 1) * 2)));
  const measured = await finishMeasuring(page, SAMPLES);
  await page.mouse.up();
  await drawn(page);
  expect((await mapState(page)).undo.count, "白の手修正を描いた").toBe(undoBefore + 1);
  return measured;
}

const OPERATIONS: { name: string; title: string; measure: (page: Page, bends: number, record: Record<string, unknown>) => Promise<Measured> }[] = [
  { name: "pan", title: "白の段階で地図を引く", measure: (page) => pan(page) },
  { name: "zoom", title: "白の段階でホイールで拡大と縮小", measure: (page) => zoom(page) },
  { name: "draw-white", title: "白の手修正の四角を引いて描く", measure: (page) => drawWhite(page) },
  { name: "drag-bend", title: "白の段階で曲げ点を引いて動かす", measure: (page, bends, record) => dragBend(page, bends, SELECTED_LEG, record) },
];

test.describe("白と円の中の層があっても、1 回の仕事は軽い", () => {
  test.describe.configure({ timeout: 240_000 });

  for (const operation of OPERATIONS) {
    test(`${operation.title}ときの 1 回の仕事の中央値は、曲げ点が多い段で ${WORK_LIMIT_MS} ms 以下`, async ({ playwright, browserName }) => {
      const results: Record<string, ReturnType<typeof summary> & Record<string, unknown>> = {};
      for (const level of LEVELS) {
        const { window: projects, pane } = await launchWhite(playwright, browserName, `white-${operation.name}-${level}`, level);
        try {
          await prepare(pane, BEND_LEVELS[level]);
          const extra: Record<string, unknown> = {};
          const measured = await operation.measure(pane, BEND_LEVELS[level], extra);
          const paintedClips = await pane.evaluate(() => window.omstrEditorProbe!.paintedClips());
          expect(measured.latencies).toHaveLength(SAMPLES);
          expect(measured.works.length).toBeGreaterThanOrEqual(SAMPLES);
          expect(paintedClips, `${level} の段で、円の中の層の切り抜きを測るフレームの中で描く`).toBeGreaterThan(0);
          results[level] = { ...summary(measured), paintedClips, ...extra };
        } finally {
          await projects.close();
        }
      }
      recordCosts("white-costs", operation.name, browserName, { ratio: results.many.workMedian / results.few.workMedian, ...results });
      expect(results.many.workMedian, `多の段の仕事 中央値 ${results.many.workMedian.toFixed(1)} ms・p95 ${results.many.workP95.toFixed(1)} ms`).toBeLessThanOrEqual(WORK_LIMIT_MS);
    });
  }
});
