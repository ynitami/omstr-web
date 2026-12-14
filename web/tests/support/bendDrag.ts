import { expect, type Page } from "@playwright/test";
import { COURSE_ID, LEG_COUNT, LEG_SPAN, WAVE_HEIGHT, legPoints } from "../fixtures/bentLegs.ts";
import { eachPainted, finishMeasuring, startMeasuring, type Measured } from "./frameTiming.ts";
import { bendsOf, distance } from "./legGrips.ts";
import { canvasBox, drawn, mapState, pageOf, type Point } from "./mapPage.ts";

const SAMPLES = 40;
const MAX_DOUBLINGS = 8;
const BISECTIONS = 12;
const AWAY_PX = 30;

export async function wholeCourseScale(page: Page): Promise<number> {
  const box = await canvasBox(page);
  return Math.min((box.width * 0.9) / (LEG_COUNT * LEG_SPAN), (box.height * 0.5) / (WAVE_HEIGHT * 2));
}

async function hoverLightsTheBend(page: Page, bend: Point, scale: number): Promise<boolean> {
  await page.evaluate(([at, ppm]) => window.omstrEditorTesting!.setViewport(at, ppm), [bend, scale] as const);
  await drawn(page);
  const at = await pageOf(page, bend);
  await page.mouse.move(at.x, at.y - AWAY_PX);
  await drawn(page);
  await page.mouse.move(at.x, at.y);
  await drawn(page);
  const lit = await page.evaluate(() => window.omstrEditorTesting!.overlayAnchors("hover"));
  return lit.some((anchor) => distance(anchor, bend) < 1e-9);
}

async function smallestZoomLightingTheBend(page: Page, bend: Point, from: number): Promise<number> {
  let shown = from;
  let hidden: number | null = null;
  for (let doubling = 0; !(await hoverLightsTheBend(page, bend, shown)); doubling += 1) {
    expect(doubling, "拡大すれば曲げ点が光る").toBeLessThan(MAX_DOUBLINGS);
    hidden = shown;
    shown *= 2;
  }
  if (hidden !== null) {
    for (let step = 0; step < BISECTIONS; step += 1) {
      const middle = Math.sqrt(shown * hidden);
      if (await hoverLightsTheBend(page, bend, middle)) shown = middle;
      else hidden = middle;
    }
  }
  expect(await hoverLightsTheBend(page, bend, shown), "測る拡大率で曲げ点が光る").toBe(true);
  return shown;
}

export async function dragBend(page: Page, bends: number, legFrom: number, record: Record<string, unknown>): Promise<Measured> {
  const index = Math.floor((bends - 1) / 2) + 1;
  const bend = legPoints(legFrom, bends)[index];
  const scale = await smallestZoomLightingTheBend(page, bend, await wholeCourseScale(page));
  record.pointsPerMm = scale;
  const leg = [`control-${legFrom}`, `control-${legFrom + 1}`, COURSE_ID] as const;
  const before = await bendsOf(page, ...leg);
  const undoBefore = (await mapState(page)).undo.count;
  const start = await pageOf(page, bend);
  await page.mouse.down();
  await drawn(page);
  await startMeasuring(page);
  await eachPainted(page, Array.from({ length: SAMPLES }, (_, step) => () => page.mouse.move(start.x + (step % 10) + 1, start.y + Math.floor(step / 10) + 1)));
  const measured = await finishMeasuring(page, SAMPLES);
  await page.mouse.up();
  await drawn(page);
  const after = await bendsOf(page, ...leg);
  expect(after.length, "曲げ点の数は変わらない").toBe(before.length);
  expect(distance(after[index - 1], before[index - 1]), "引いた曲げ点が動いた").toBeGreaterThan(0);
  expect((await mapState(page)).undo.count, "曲げ点を引いて動かした").toBe(undoBefore + 1);
  return measured;
}
