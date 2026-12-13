import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { BEND_LEVELS, COURSE_ID, LEG_COUNT, LEG_SPAN, WAVE_HEIGHT, bentLegsEvent, legPoints, segmentMiddle, type BendLevel } from "./fixtures/bentLegs.ts";
import { canvasBox, chooseSlot, clickMap, drawn, enterStage, launchWithProject, mapState, pageOf, type Point } from "./support/mapPage.ts";
import { testOutDir } from "./support/environment.ts";

const LEVELS: BendLevel[] = ["few", "mid", "many"];
const SAMPLES = 40;
const TRACE_POINTS = 200;
const TRACE_WINDOW = 20;
const WORK_LIMIT_MS = 16;
const SELECTED_LEG = 4;

type Costs = Record<string, number>;
type Measured = { latencies: number[]; works: number[]; costs: Costs };
type LatencyLog = { inputs: number[]; frames: number[] };

declare global {
  interface Window {
    omstrLatencyLog?: LatencyLog;
  }
}

function median(values: number[]): number {
  const sorted = [...values].sort((a, b) => a - b);
  const middle = Math.floor(sorted.length / 2);
  return sorted.length % 2 === 1 ? sorted[middle] : (sorted[middle - 1] + sorted[middle]) / 2;
}

function percentile95(values: number[]): number {
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.ceil(sorted.length * 0.95) - 1)];
}

function summary(measured: Measured) {
  return {
    workMedian: median(measured.works),
    workP95: percentile95(measured.works),
    latencyMedian: median(measured.latencies),
    latencyP95: percentile95(measured.latencies),
    ...measured,
  };
}

async function installLatencyLog(page: Page): Promise<void> {
  await page.evaluate(() => {
    const log: LatencyLog = { inputs: [], frames: [] };
    window.omstrLatencyLog = log;
    for (const type of ["pointermove", "pointerdown", "wheel"]) window.addEventListener(type, (event) => log.inputs.push(event.timeStamp), { capture: true });
    new MutationObserver(() => log.frames.push(performance.now())).observe(document.body, { attributes: true, attributeFilter: ["data-frames"] });
  });
}

async function startMeasuring(page: Page): Promise<void> {
  await page.evaluate(() => {
    window.omstrLatencyLog!.inputs.length = 0;
    window.omstrLatencyLog!.frames.length = 0;
    window.omstrEditorProbe!.resetFrameCosts();
  });
}

async function finishMeasuring(page: Page, samples: number): Promise<Measured> {
  return page.evaluate((count) => {
    const { inputs, frames } = window.omstrLatencyLog!;
    const latencies = inputs.map((input) => {
      const frame = frames.find((at) => at >= input);
      if (frame === undefined) throw new Error("入力のあとに塗り終えたフレームが無い");
      return frame - input;
    });
    const taken = window.omstrEditorProbe!.frameCosts();
    const costs = Object.fromEntries(Object.entries(taken).map(([name, total]) => [name, total / count]));
    return { latencies, works: window.omstrEditorProbe!.frameWorks(), costs };
  }, samples);
}

async function frameCount(page: Page): Promise<number> {
  return page.evaluate(() => Number(document.body.dataset.frames ?? "0"));
}

async function untilPainted(page: Page, before: number): Promise<void> {
  await page.waitForFunction((count) => Number(document.body.dataset.frames ?? "0") > count, before, { polling: "raf" });
}

async function eachPainted(page: Page, sends: (() => Promise<void>)[]): Promise<void> {
  for (const send of sends) {
    const before = await frameCount(page);
    await send();
    await untilPainted(page, before);
  }
}

async function prepare(page: Page, bends: number): Promise<void> {
  await enterStage(page, 2);
  await page.evaluate((course) => window.omstrEditorTesting!.show(course, false), COURSE_ID);
  await drawn(page);
  const box = await canvasBox(page);
  const width = LEG_COUNT * LEG_SPAN;
  const pointsPerMm = Math.min((box.width * 0.9) / width, (box.height * 0.5) / (WAVE_HEIGHT * 2));
  await page.evaluate(([centre, scale]) => window.omstrEditorTesting!.setViewport(centre, scale), [{ x: width / 2, y: 0 }, pointsPerMm] as const);
  await drawn(page);
  await clickMap(page, segmentMiddle(SELECTED_LEG, bends, Math.floor((bends + 1) / 2)));
  const selection = (await mapState(page)).selection;
  expect(selection?.kind, "曲線のレッグを選んで曲げ点の取っ手を出す").toBe("leg");
  await installLatencyLog(page);
}

function pathAcross(): Point[] {
  return Array.from({ length: SAMPLES }, (_, index) => ({ x: LEG_SPAN * (1 + ((LEG_COUNT - 2) * index) / (SAMPLES - 1)), y: WAVE_HEIGHT / 2 }));
}

async function pan(page: Page): Promise<Measured> {
  const start = await pageOf(page, { x: LEG_SPAN * 2.5, y: -WAVE_HEIGHT * 2 });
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

async function hover(page: Page): Promise<Measured> {
  const path = await Promise.all(pathAcross().map((point) => pageOf(page, point)));
  await page.mouse.move(path[0].x, path[0].y - 40);
  await drawn(page);
  await startMeasuring(page);
  await eachPainted(page, path.map((at) => () => page.mouse.move(at.x, at.y)));
  return finishMeasuring(page, SAMPLES);
}

async function dragBend(page: Page, bends: number): Promise<Measured> {
  const bend = legPoints(SELECTED_LEG, bends)[Math.floor((bends - 1) / 2) + 1];
  const start = await pageOf(page, bend);
  const undoBefore = (await mapState(page)).undo.count;
  await page.mouse.move(start.x, start.y);
  await drawn(page);
  await page.mouse.down();
  await drawn(page);
  await startMeasuring(page);
  await eachPainted(page, Array.from({ length: SAMPLES }, (_, index) => () => page.mouse.move(start.x + (index % 10) + 1, start.y + Math.floor(index / 10) + 1)));
  const measured = await finishMeasuring(page, SAMPLES);
  await page.mouse.up();
  await drawn(page);
  expect((await mapState(page)).undo.count, "曲げ点を引いて動かした").toBe(undoBefore + 1);
  return measured;
}

async function trace(page: Page): Promise<Record<string, Measured>> {
  await chooseSlot(page, "curve");
  const from = { x: SELECTED_LEG * LEG_SPAN, y: 0 };
  const points = Array.from({ length: TRACE_POINTS }, (_, index) => {
    const along = (index + 1) / (TRACE_POINTS + 1);
    return { x: from.x + along * LEG_SPAN, y: -WAVE_HEIGHT * 1.5 * Math.sin(Math.PI * along) };
  });
  const path = await Promise.all(points.map((point) => pageOf(page, point)));
  const start = await pageOf(page, from);
  await page.mouse.move(start.x, start.y);
  await drawn(page);
  await page.mouse.down();
  await drawn(page);
  const moves = path.map((at) => () => page.mouse.move(at.x, at.y));
  await startMeasuring(page);
  await eachPainted(page, moves.slice(0, TRACE_WINDOW));
  const early = await finishMeasuring(page, TRACE_WINDOW);
  await eachPainted(page, moves.slice(TRACE_WINDOW, -TRACE_WINDOW));
  await startMeasuring(page);
  await eachPainted(page, moves.slice(-TRACE_WINDOW));
  const late = await finishMeasuring(page, TRACE_WINDOW);
  await page.mouse.up();
  await drawn(page);
  return { early, late };
}

function record(name: string, browserName: string, result: unknown): void {
  const folder = resolve(testOutDir, "bend-costs");
  mkdirSync(folder, { recursive: true });
  writeFileSync(resolve(folder, `${name}-${browserName}.json`), `${JSON.stringify(result, null, 2)}\n`);
}

const OPERATIONS: { name: string; title: string; measure: (page: Page, bends: number) => Promise<Measured> }[] = [
  { name: "pan", title: "地図を引く", measure: (page) => pan(page) },
  { name: "zoom", title: "ホイールで拡大と縮小", measure: (page) => zoom(page) },
  { name: "hover", title: "光らせる物を動かす", measure: (page) => hover(page) },
  { name: "drag-bend", title: "曲げ点を引いて動かす", measure: (page, bends) => dragBend(page, bends) },
];

test.describe("曲げ点が多くても、1 回の仕事は軽い", () => {
  test.describe.configure({ timeout: 240_000 });

  for (const operation of OPERATIONS) {
    test(`${operation.title}ときの 1 回の仕事の中央値は、曲げ点が多い段で ${WORK_LIMIT_MS} ms 以下`, async ({ playwright, browserName }) => {
      const results: Record<string, ReturnType<typeof summary>> = {};
      for (const level of LEVELS) {
        const { window: projects, pane } = await launchWithProject(playwright, browserName, `bend-${operation.name}-${level}`, bentLegsEvent(level));
        try {
          await prepare(pane, BEND_LEVELS[level]);
          const measured = await operation.measure(pane, BEND_LEVELS[level]);
          expect(measured.latencies).toHaveLength(SAMPLES);
          expect(measured.works.length).toBeGreaterThanOrEqual(SAMPLES);
          results[level] = summary(measured);
        } finally {
          await projects.close();
        }
      }
      const ratio = results.many.workMedian / results.few.workMedian;
      record(operation.name, browserName, { ratio, ...results });
      expect(results.many.workMedian, `多の段の仕事 中央値 ${results.many.workMedian.toFixed(1)} ms・p95 ${results.many.workP95.toFixed(1)} ms`).toBeLessThanOrEqual(WORK_LIMIT_MS);
    });
  }

  test("なぞった点の数ごとの 1 回の仕事を記録する", async ({ playwright, browserName }) => {
    const results: Record<string, unknown> = {};
    for (const level of LEVELS) {
      const { window: projects, pane } = await launchWithProject(playwright, browserName, `bend-trace-${level}`, bentLegsEvent(level));
      try {
        await prepare(pane, BEND_LEVELS[level]);
        const { early, late } = await trace(pane);
        expect(late.latencies).toHaveLength(TRACE_WINDOW);
        results[level] = { early: summary(early), late: summary(late) };
        expect((await mapState(pane)).undo.count, "なぞりを引き終えた").toBeGreaterThan(0);
      } finally {
        await projects.close();
      }
    }
    record("trace", browserName, results);
  });
});
