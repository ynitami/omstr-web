import { expect, test, type Page } from "@playwright/test";
import { BEND_LEVELS, COURSE_ID, LEG_COUNT, LEG_SPAN, WAVE_HEIGHT, bentLegsEvent, legPoints, segmentMiddle, type BendLevel } from "./fixtures/bentLegs.ts";
import { canvasBox, chooseSlot, clickMap, drawn, moveCardOffTheMap, waitEditorReady, enterStage, launchWithProject, mapState, pageOf, type Point } from "./support/mapPage.ts";
import { eachPainted, finishMeasuring, installLatencyLog, median, recordCosts, startMeasuring, summary, type Measured } from "./support/frameTiming.ts";
import { storedProject, type ShapeSegment } from "./support/legGrips.ts";

const LEVELS: BendLevel[] = ["few", "mid", "many"];
const SAMPLES = 40;
const MIN_EDGE_TICKS = SAMPLES / 4;
const TRACE_POINTS = 200;
const TRACE_WINDOW = 20;
const WORK_LIMIT_MS = 40;
const SELECTED_LEG = 4;
const ISOLATED_TIMER_RESOLUTION_MS = 0.005;
const MEASURED_SPANS_PER_TICK = 2;
const TASK_ENTRY_MS = 0.075;
const TASKS_PER_TICK = 2;
const MEDIAN_EXCESS_LIMIT_MS = 0.3;
const LIT_KINDS = ["plus-ring", "hover"];
const MAX_DOUBLINGS = 12;
const SCRIPT_EVENTS = ["TimerFire", "FireAnimationFrame"];
const CUSTOM_OBJECT_AT: Point = { x: LEG_SPAN * 2.5, y: -WAVE_HEIGHT * 2 };

type Prepared = { pointsPerMm: number };

function eventWithACustomObject(level: BendLevel) {
  const project = bentLegsEvent(level);
  const event = project.event as Record<string, unknown>;
  event.custom = {
    colors: [{ id: "color-tape", layer: { position: 0, tier: "top" }, name: "テープ", rgb: { red: 1, green: 0.5, blue: 0 } }],
    symbols: [{ id: "symbol-zone", kind: { area: { border: "color-tape", borderWidth: 0.3, fill: "color-tape" } }, name: "区域" }],
    objects: [
      {
        geometry: { path: { _0: [CUSTOM_OBJECT_AT, { x: CUSTOM_OBJECT_AT.x + 8, y: CUSTOM_OBJECT_AT.y }, { x: CUSTOM_OBJECT_AT.x + 4, y: CUSTOM_OBJECT_AT.y - 6 }], closed: true } },
        id: "object-zone",
        rotationDegrees: 0,
        symbol: "symbol-zone",
      },
    ],
  };
  return project;
}

async function prepare(page: Page, bends: number, stage = 2): Promise<Prepared> {
  await enterStage(page, stage);
  await page.evaluate((course) => window.omstrEditorTesting!.show(course, false), COURSE_ID);
  await drawn(page);
  const box = await canvasBox(page);
  const width = LEG_COUNT * LEG_SPAN;
  const pointsPerMm = Math.min((box.width * 0.9) / width, (box.height * 0.5) / (WAVE_HEIGHT * 2));
  await page.evaluate(([centre, scale]) => window.omstrEditorTesting!.setViewport(centre, scale), [{ x: width / 2, y: 0 }, pointsPerMm] as const);
  await drawn(page);
  await clickMap(page, segmentMiddle(SELECTED_LEG, bends, Math.floor((bends + 1) / 2)));
  expect((await mapState(page)).selection?.kind, "曲線のレッグを選んで取っ手と＋を出す").toBe("leg");
  await installLatencyLog(page);
  return { pointsPerMm };
}

async function kinds(page: Page): Promise<string[]> {
  await drawn(page);
  return page.evaluate(() => window.omstrEditorTesting!.overlayKinds());
}

async function anchorsOf(page: Page, kind: string): Promise<Point[]> {
  await drawn(page);
  return page.evaluate((wanted) => window.omstrEditorTesting!.overlayAnchors(wanted), kind);
}

async function onScreen(page: Page, points: Point[]): Promise<Point[]> {
  const box = await canvasBox(page);
  const card = page.getByTestId("map-card");
  const cover = (await card.isVisible()) ? await card.boundingBox() : null;
  const underTheCard = (at: Point) => cover !== null && at.x > cover.x - 8 && at.x < cover.x + cover.width + 8 && at.y > cover.y - 8 && at.y < cover.y + cover.height + 8;
  const inside: Point[] = [];
  for (const point of points) {
    const at = await pageOf(page, point);
    if (at.x > box.left + 40 && at.x < box.left + box.width - 40 && at.y > box.top + 60 && at.y < box.top + box.height - 160 && !underTheCard(at)) inside.push(point);
  }
  return inside;
}

async function litKinds(page: Page): Promise<string[]> {
  return (await kinds(page)).filter((kind) => LIT_KINDS.includes(kind));
}

async function selectedLegShape(page: Page): Promise<ShapeSegment[]> {
  const project = await storedProject(page);
  const course = project.event.courses.find((each) => each.id === COURSE_ID)!;
  return course.legs.find((leg) => leg.from === `control-${SELECTED_LEG}`)!.shape;
}

const bendCount = (shape: ShapeSegment[]) => shape.filter((segment) => segment.bend).length;

async function hoverGrips(page: Page): Promise<Measured> {
  await expect(page.getByTestId("map-card")).toBeVisible();
  const pluses = await onScreen(page, await anchorsOf(page, "plus"));
  const handles = await onScreen(page, await anchorsOf(page, "handle"));
  expect(pluses.length, "見える＋がある").toBeGreaterThan(0);
  expect(handles.length, "見える取っ手がある").toBeGreaterThan(0);
  const targets = Array.from({ length: SAMPLES }, (_, index) => (index % 2 === 0 ? pluses[(index / 2) % pluses.length] : handles[((index - 1) / 2) % handles.length]));
  const path = await Promise.all(targets.map((point) => pageOf(page, point)));
  await page.mouse.move(path[1].x, path[1].y);
  expect(await anchorsOf(page, "hover"), "取っ手を光らせた").toContainEqual(handles[0]);
  const rebuilt = await watchCardRebuilds(page);
  await startMeasuring(page);
  await eachPainted(page, path.map((at) => () => page.mouse.move(at.x, at.y)));
  const measured = await finishMeasuring(page, SAMPLES);
  expect(await litKinds(page), "最後に光らせた物がある").not.toEqual([]);
  await expect(page.getByTestId("map-card"), "光らせてもカードは開いたまま").toBeVisible();
  expect(await rebuilt(), "カードの中身を作り直さない").toBe(0);
  return measured;
}

async function watchCardRebuilds(page: Page): Promise<() => Promise<number>> {
  await page.evaluate(() => {
    const watch = { rebuilt: 0 };
    (window as unknown as { omstrGripCardWatch: typeof watch }).omstrGripCardWatch = watch;
    new MutationObserver((records) => {
      watch.rebuilt += records.filter((change) => change.type === "childList").length;
    }).observe(document.querySelector('[data-testid="map-card"]')!, { childList: true, subtree: true });
  });
  return () => page.evaluate(() => (window as unknown as { omstrGripCardWatch: { rebuilt: number } }).omstrGripCardWatch.rebuilt);
}

async function dragFromHeld(page: Page, start: Point, lit: () => Promise<void>): Promise<Measured> {
  await page.mouse.move(start.x, start.y);
  await lit();
  await page.mouse.down();
  await page.mouse.move(start.x + 5, start.y + 5);
  await drawn(page);
  await startMeasuring(page);
  await eachPainted(page, Array.from({ length: SAMPLES }, (_, index) => () => page.mouse.move(start.x + (index % 10) + 6, start.y + Math.floor(index / 10) + 6)));
  const measured = await finishMeasuring(page, SAMPLES);
  await page.mouse.up();
  await drawn(page);
  return measured;
}

async function cardClosedWhileMeasuring(page: Page, measuring: Promise<Measured>): Promise<Measured> {
  const measured = await measuring;
  await expect(page.getByTestId("map-card"), "引き始めでカードが閉じた").toBeHidden();
  return measured;
}

async function dragHandle(page: Page): Promise<Measured> {
  await expect(page.getByTestId("map-card")).toBeVisible();
  const before = await selectedLegShape(page);
  const [handle] = await onScreen(page, await anchorsOf(page, "handle"));
  const measured = await dragFromHeld(page, await pageOf(page, handle), async () => {
    expect(await anchorsOf(page, "hover"), "取っ手を光らせた").toContainEqual(handle);
  });
  const after = await selectedLegShape(page);
  expect(bendCount(after), "曲げ点の数は変わらない").toBe(bendCount(before));
  expect(after, "取っ手が動いた").not.toEqual(before);
  return measured;
}

async function grabbablePlusAt(page: Page, scale: number): Promise<Point | null> {
  const centre = { x: (SELECTED_LEG + 0.5) * LEG_SPAN, y: 0 };
  await page.evaluate(([at, ppm]) => window.omstrEditorTesting!.setViewport(at, ppm), [centre, scale] as const);
  for (const plus of await onScreen(page, await anchorsOf(page, "plus"))) {
    const at = await pageOf(page, plus);
    await page.mouse.move(at.x, at.y);
    if ((await kinds(page)).includes("plus-ring")) return plus;
  }
  return null;
}

async function smallestZoomWithAGrabbablePlus(page: Page, from: number): Promise<{ scale: number; plus: Point }> {
  let shown = from;
  let hidden = from / 64;
  for (let doubling = 0; (await grabbablePlusAt(page, shown)) === null; doubling += 1) {
    expect(doubling, "拡大すれば＋をつかめる").toBeLessThan(MAX_DOUBLINGS);
    hidden = shown;
    shown *= 2;
  }
  expect(await grabbablePlusAt(page, hidden), "縮めた端では＋をつかめない").toBeNull();
  for (let step = 0; step < 12; step += 1) {
    const middle = Math.sqrt(shown * hidden);
    if ((await grabbablePlusAt(page, middle)) !== null) shown = middle;
    else hidden = middle;
  }
  return { scale: shown, plus: (await grabbablePlusAt(page, shown))! };
}

async function dragPlus(page: Page, prepared: Prepared, record: Record<string, unknown>): Promise<Measured> {
  await expect(page.getByTestId("map-card")).toBeVisible();
  const { scale, plus } = await smallestZoomWithAGrabbablePlus(page, prepared.pointsPerMm);
  const pluses = await anchorsOf(page, "plus");
  const handles = await anchorsOf(page, "handle");
  Object.assign(record, { pointsPerMm: scale, pluses: pluses.length, handles: handles.length });
  const before = bendCount(await selectedLegShape(page));
  const measured = await dragFromHeld(page, await pageOf(page, plus), async () => {
    expect(await kinds(page), "＋を光らせた").toContain("plus-ring");
  });
  expect(bendCount(await selectedLegShape(page)), "＋を引いて曲げ点が 1 つ増えた").toBe(before + 1);
  return measured;
}

async function trace(page: Page): Promise<Measured> {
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
  await eachPainted(page, moves.slice(0, -TRACE_WINDOW));
  expect((await mapState(page)).tracing, "なぞっている").toBe(true);
  await expect(page.getByTestId("map-card"), "なぞり始めでカードが閉じた").toBeHidden();
  await startMeasuring(page);
  await eachPainted(page, moves.slice(-TRACE_WINDOW));
  const late = await finishMeasuring(page, TRACE_WINDOW);
  await page.mouse.up();
  await drawn(page);
  expect((await mapState(page)).card?.kind, "なぞり終えてなぞりのカードが開いた").toBe("trace");
  return late;
}

type TraceEvent = { name: string; ph: string; ts: number; dur?: number; tid: number; pid: number; args?: { data?: Record<string, unknown> & { name?: string } } };

async function edgeScroll(page: Page, record: Record<string, unknown>): Promise<Measured> {
  await chooseSlot(page, "curve");
  const box = await canvasBox(page);
  const start = await pageOf(page, { x: SELECTED_LEG * LEG_SPAN, y: 0 });
  await page.mouse.move(start.x, start.y);
  await page.mouse.down();
  await page.mouse.move(start.x + 30, start.y - 20, { steps: 4 });
  await drawn(page);
  expect((await mapState(page)).tracing, "なぞっている").toBe(true);
  await expect(page.getByTestId("map-card"), "なぞり始めでカードが閉じた").toBeHidden();
  await page.mouse.move(box.left + box.width - 14, start.y - 20, { steps: 6 });
  const cdp = await page.context().newCDPSession(page);
  const events: TraceEvent[] = [];
  cdp.on("Tracing.dataCollected", (data) => events.push(...(data.value as unknown as TraceEvent[])));
  await cdp.send("Tracing.start", { categories: "devtools.timeline,blink.user_timing", transferMode: "ReportEvents" });
  const centreBefore = (await page.evaluate(() => window.omstrEditorTesting!.view())).centre;
  await page.evaluate(() => {
    window.omstrEditorProbe!.resetFrameCosts();
    performance.mark("omstr-edge-start");
  });
  await page.waitForTimeout(((SAMPLES + 4) * 1000) / 30);
  const works = await page.evaluate(() => {
    performance.mark("omstr-edge-end");
    return window.omstrEditorProbe!.frameWorks();
  });
  const complete = new Promise<void>((resolve) => cdp.once("Tracing.tracingComplete", () => resolve()));
  await cdp.send("Tracing.end");
  await complete;
  await cdp.detach();
  const centreAfter = (await page.evaluate(() => window.omstrEditorTesting!.view())).centre;
  await page.mouse.up();
  await drawn(page);
  expect(centreAfter.x, "端で送った").toBeGreaterThan(centreBefore.x);

  const mark = (name: string) => events.find((event) => event.name === name && event.args?.data?.name === undefined)?.ts ?? events.find((event) => event.name === name)!.ts;
  const from = mark("omstr-edge-start");
  const to = mark("omstr-edge-end");
  const main = events.find((event) => event.name === "TimerFire")!;
  const onMain = events.filter((event) => event.tid === main.tid && event.pid === main.pid && event.ph === "X" && event.ts > from && event.ts < to);
  const timers = onMain.filter((event) => event.name === "TimerFire");
  const frames = onMain.filter((event) => event.name === "FireAnimationFrame");
  const scripts = onMain.filter((event) => SCRIPT_EVENTS.includes(event.name));
  const outermost = scripts.filter((event) => !scripts.some((outer) => outer !== event && outer.ts <= event.ts && outer.ts + outer.dur! >= event.ts + event.dur!));
  const measuredTicks = frames.map((frame, index) => {
    const previous = index === 0 ? from : frames[index - 1].ts + frames[index - 1].dur!;
    const end = frame.ts + frame.dur!;
    return outermost.filter((script) => script.ts > previous && script.ts <= end).reduce((sum, script) => sum + script.dur!, 0) / 1000;
  });
  const allowance = ISOLATED_TIMER_RESOLUTION_MS * MEASURED_SPANS_PER_TICK + TASK_ENTRY_MS * TASKS_PER_TICK;
  const excesses = works.map((work, index) => measuredTicks[index] - (work + allowance));
  const over = excesses.filter((excess) => excess > 0);
  record.cdp = { frames: frames.length, timers: timers.length, works: works.length, measuredTicks, excesses, ticksOver: over.length, largestExcess: Math.max(0, ...over) };
  expect(timers.length, "送りのタイマーが動いた").toBeGreaterThanOrEqual(MIN_EDGE_TICKS);
  expect(works.length, "送りごとに描いた").toBe(frames.length);
  expect(median(excesses), `CDP の時間から実装の仕事を引いた超過の中央値（超えた回 ${over.length}/${excesses.length}、最大 ${Math.max(0, ...over).toFixed(2)} ms）`).toBeLessThanOrEqual(MEDIAN_EXCESS_LIMIT_MS);
  return { latencies: [], works, costs: {} };
}

async function dragCustomObject(page: Page): Promise<Measured> {
  const inside = { x: CUSTOM_OBJECT_AT.x + 4, y: CUSTOM_OBJECT_AT.y - 2 };
  if ((await onScreen(page, [inside])).length === 0) await moveCardOffTheMap(page);
  await clickMap(page, inside);
  expect((await mapState(page)).card?.subject, "選択が移ってレッグのカードは閉じ、カスタムの物のカードになった").toBe("custom");
  const before = JSON.stringify((await storedProject(page)).event);
  const undoBefore = (await mapState(page)).undo.count;
  const measured = await dragFromHeld(page, await pageOf(page, inside), async () => {
    expect(await kinds(page), "カスタムの物を選んだ").toContain("custom-bounds");
  });
  expect((await mapState(page)).undo.count, "カスタムの物を引いて動かした").toBe(undoBefore + 1);
  expect(JSON.stringify((await storedProject(page)).event)).not.toBe(before);
  return measured;
}

async function isolateForFineTimers(page: Page): Promise<void> {
  await page.context().route("**/*", async (route) => {
    const response = await route.fetch();
    await route.fulfill({ response, headers: { ...response.headers(), "cross-origin-opener-policy": "same-origin", "cross-origin-embedder-policy": "require-corp" } });
  });
  await page.evaluate(async () => {
    const registrations = await navigator.serviceWorker.getRegistrations();
    await Promise.all(registrations.map((registration) => registration.unregister()));
  });
  await page.reload();
  await waitEditorReady(page);
  expect(await page.evaluate(() => crossOriginIsolated), "細かい時計を使える").toBe(true);
}

type Operation = { name: string; title: string; stage: number; fineTimers?: boolean; measure: (page: Page, prepared: Prepared, record: Record<string, unknown>) => Promise<Measured> };

const OPERATIONS: Operation[] = [
  { name: "hover-grips", title: "カードを開いたまま＋と取っ手を光らせる", stage: 2, measure: (page) => hoverGrips(page) },
  { name: "drag-handle", title: "取っ手を引く", stage: 2, measure: (page) => cardClosedWhileMeasuring(page, dragHandle(page)) },
  { name: "drag-plus", title: "＋を引いて曲げ点を足す", stage: 2, measure: (page, prepared, record) => cardClosedWhileMeasuring(page, dragPlus(page, prepared, record)) },
  { name: "trace", title: "200 点なぞる後半", stage: 2, measure: (page) => trace(page) },
  { name: "edge-scroll", title: "なぞりながら端で送る", stage: 2, fineTimers: true, measure: (page, _prepared, record) => edgeScroll(page, record) },
  { name: "drag-custom", title: "カスタムの物を引く", stage: 3, measure: (page) => dragCustomObject(page) },
];

test.describe("取っ手・＋・なぞり・端での送り・カスタムの物の 1 回の仕事は軽い", () => {
  test.describe.configure({ timeout: 300_000 });

  for (const operation of OPERATIONS) {
    test(`${operation.title}ときの 1 回の仕事の中央値は、曲げ点が多い段で ${WORK_LIMIT_MS} ms 以下`, async ({ playwright, browserName }) => {
      const results: Record<string, unknown> = {};
      const medians: Record<string, number> = {};
      for (const level of LEVELS) {
        const { window: projects, pane } = await launchWithProject(playwright, browserName, `grip-${operation.name}-${level}`, eventWithACustomObject(level));
        try {
          if (operation.fineTimers) await isolateForFineTimers(pane);
          const prepared = await prepare(pane, BEND_LEVELS[level], operation.stage);
          const record: Record<string, unknown> = {};
          const measured = await operation.measure(pane, prepared, record);
          expect(measured.works.length).toBeGreaterThan(0);
          medians[level] = median(measured.works);
          results[level] = { ...record, ...summary(measured), legPoints: legPoints(SELECTED_LEG, BEND_LEVELS[level]).length };
        } finally {
          await projects.close();
        }
      }
      recordCosts("grip-costs", operation.name, browserName, { ratio: medians.many / medians.few, ...results });
      expect(medians.many, `多の段の仕事 中央値 ${medians.many.toFixed(1)} ms`).toBeLessThanOrEqual(WORK_LIMIT_MS);
    });
  }
});
