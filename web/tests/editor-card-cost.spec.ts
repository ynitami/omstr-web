import { expect, test, type Page } from "@playwright/test";
import { BEND_LEVELS, COURSE_ID, LEG_COUNT, LEG_SPAN, WAVE_HEIGHT, bentLegsEvent, legPoints, segmentMiddle, type BendLevel } from "./fixtures/bentLegs.ts";
import { canvasBox, clickMap, drawn, enterStage, launchWithProject, mapState, pageOf, type Point } from "./support/mapPage.ts";
import { eachPainted, finishMeasuring, installLatencyLog, recordCosts, startMeasuring, summary, type Measured } from "./support/frameTiming.ts";

const LEVELS: BendLevel[] = ["few", "mid", "many"];
const SAMPLES = 40;
const WORK_LIMIT_MS = 16;
const SELECTED_LEG = 4;
const MOVED_CONTROL = 6;

type CardWatch = { rebuilt: number; moved: number; pointFetches: number; placements: number };

declare global {
  interface Window {
    omstrCardWatch?: { rebuilt: number; moved: number };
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
  const state = await mapState(page);
  expect(state.selection?.kind, "曲線のレッグを選ぶ").toBe("leg");
  expect(state.card?.subject, "レッグのカードが開いている").toBe("leg");
  await expect(page.getByTestId("map-card")).toBeVisible();
  await installLatencyLog(page);
  await page.evaluate(() => {
    const watch = { rebuilt: 0, moved: 0 };
    window.omstrCardWatch = watch;
    const card = document.querySelector('[data-testid="map-card"]')!;
    new MutationObserver((records) => {
      for (const change of records) {
        if (change.type === "childList") watch.rebuilt += 1;
        else watch.moved += 1;
      }
    }).observe(card, { childList: true, subtree: true, attributes: true, attributeFilter: ["style"] });
  });
}

async function cardWatch(page: Page): Promise<CardWatch> {
  return page.evaluate(() => ({ ...window.omstrCardWatch!, ...window.omstrEditorProbe!.cardWork() }));
}

async function resetCardWatch(page: Page): Promise<void> {
  await page.evaluate(() => {
    window.omstrCardWatch!.rebuilt = 0;
    window.omstrCardWatch!.moved = 0;
  });
}

async function clearOfTheCard(page: Page, candidates: Point[]): Promise<Point> {
  const card = (await page.getByTestId("map-card").boundingBox())!;
  for (const candidate of candidates) {
    const at = await pageOf(page, candidate);
    const near = 80;
    if (at.x < card.x - near || at.x > card.x + card.width + near || at.y < card.y - near || at.y > card.y + card.height + near) return at;
  }
  throw new Error("カードに重ならない点が無い");
}

const CLEAR_SPOTS: Point[] = [1.5, 8.5, 2.5, 7.5].flatMap((leg) => [-2, 2].map((side) => ({ x: LEG_SPAN * leg, y: WAVE_HEIGHT * side })));

async function pan(page: Page): Promise<Measured> {
  const start = await clearOfTheCard(page, CLEAR_SPOTS);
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
  const box = await canvasBox(page);
  const card = (await page.getByTestId("map-card").boundingBox())!;
  const cardOnTheRight = card.x + card.width / 2 > box.left + box.width / 2;
  const centre = { x: cardOnTheRight ? box.left + 60 : box.left + box.width - 60, y: box.top + box.height / 2 };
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
  const across = Array.from({ length: SAMPLES }, (_, index) => ({ x: LEG_SPAN * (1 + ((LEG_COUNT - 2) * index) / (SAMPLES - 1)), y: WAVE_HEIGHT / 2 }));
  const path = await Promise.all(across.map((point) => pageOf(page, point)));
  await page.mouse.move(path[0].x, path[0].y - 40);
  await drawn(page);
  await startMeasuring(page);
  await eachPainted(page, path.map((at) => () => page.mouse.move(at.x, at.y)));
  return finishMeasuring(page, SAMPLES);
}

async function dragControl(page: Page): Promise<Measured> {
  const start = await pageOf(page, { x: MOVED_CONTROL * LEG_SPAN, y: 0 });
  const undoBefore = (await mapState(page)).undo.count;
  await page.mouse.move(start.x, start.y);
  await drawn(page);
  await page.mouse.down();
  await drawn(page);
  await startMeasuring(page);
  await eachPainted(page, Array.from({ length: SAMPLES }, (_, index) => () => page.mouse.move(start.x + (index % 10) + 6, start.y + Math.floor(index / 10) + 6)));
  const measured = await finishMeasuring(page, SAMPLES);
  await page.mouse.up();
  await drawn(page);
  expect((await mapState(page)).undo.count, "コントロールを引いて動かした").toBe(undoBefore + 1);
  return measured;
}

async function clickRows(page: Page): Promise<Measured> {
  const rows = (await mapState(page)).controls.rows.map((row) => row.id);
  expect(rows.length).toBe(LEG_COUNT + 1);
  await startMeasuring(page);
  await eachPainted(page, Array.from({ length: SAMPLES }, (_, index) => () => page.getByTestId(`control-row-${rows[1 + (index % (rows.length - 2))]}`).click()));
  const measured = await finishMeasuring(page, SAMPLES);
  expect((await mapState(page)).selection?.kind, "一覧の行を押してコントロールを選んだ").toBe("control");
  return measured;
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

type Operation = { name: string; title: string; keepsTheCard: boolean; movesTheCard: boolean; measure: (page: Page, bends: number) => Promise<Measured> };

const OPERATIONS: Operation[] = [
  { name: "pan", title: "カードを開いたまま地図を引く", keepsTheCard: true, movesTheCard: true, measure: (page) => pan(page) },
  { name: "zoom", title: "カードを開いたままホイールで拡大と縮小", keepsTheCard: true, movesTheCard: true, measure: (page) => zoom(page) },
  { name: "hover", title: "カードを開いたまま光らせる物を動かす", keepsTheCard: true, movesTheCard: false, measure: (page) => hover(page) },
  { name: "drag-control", title: "カードを開いてからコントロールを引く", keepsTheCard: false, movesTheCard: false, measure: (page) => dragControl(page) },
  { name: "row-click", title: "一覧の行を押して地図を送る", keepsTheCard: false, movesTheCard: false, measure: (page) => clickRows(page) },
  { name: "drag-bend", title: "カードを開いてから曲げ点を引く", keepsTheCard: false, movesTheCard: false, measure: (page, bends) => dragBend(page, bends) },
];

test.describe("カードを開いていても、1 回の仕事は軽い", () => {
  test.describe.configure({ timeout: 240_000 });

  for (const operation of OPERATIONS) {
    test(`${operation.title}ときの 1 回の仕事の中央値は、曲げ点が多い段で ${WORK_LIMIT_MS} ms 以下`, async ({ playwright, browserName }) => {
      const results: Record<string, ReturnType<typeof summary> & { card: CardWatch }> = {};
      for (const level of LEVELS) {
        const { window: projects, pane } = await launchWithProject(playwright, browserName, `card-${operation.name}-${level}`, bentLegsEvent(level));
        try {
          await prepare(pane, BEND_LEVELS[level]);
          await resetCardWatch(pane);
          const before = await cardWatch(pane);
          const measured = await operation.measure(pane, BEND_LEVELS[level]);
          const after = await cardWatch(pane);
          expect(measured.works.length).toBeGreaterThanOrEqual(SAMPLES);
          expect(measured.costs.card, "カードの置き場所の仕事が 1 回の仕事に入っている").toBeGreaterThan(0);
          if (operation.keepsTheCard) {
            await expect(pane.getByTestId("map-card")).toBeVisible();
            expect(after.placements - before.placements, "フレームごとにカードを置き直した").toBeGreaterThanOrEqual(SAMPLES);
            expect(after.rebuilt, "カードの DOM の節を作り直さない").toBe(0);
            expect(after.pointFetches - before.pointFetches, "隠してはいけない点を Rust から取り直さない").toBe(0);
          }
          if (operation.movesTheCard) expect(after.moved, "カードの枠が動いた").toBeGreaterThan(0);
          results[level] = { ...summary(measured), card: { ...after, pointFetches: after.pointFetches - before.pointFetches, placements: after.placements - before.placements } };
        } finally {
          await projects.close();
        }
      }
      recordCosts("card-costs", operation.name, browserName, results);
      expect(results.many.workMedian, `多の段の仕事 中央値 ${results.many.workMedian.toFixed(1)} ms・p95 ${results.many.workP95.toFixed(1)} ms`).toBeLessThanOrEqual(WORK_LIMIT_MS);
    });
  }
});
