import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import {
  coursePaint,
  openCanvasCheck,
  openScene,
  sceneInput,
  showOf,
  swiftScene,
  type CanvasView,
  type HandMadeLayer,
  type HandMadeRequest,
  type HandMadeWhite,
  type Opened,
  type RenderRequest,
  type Rendered,
} from "./support/canvasScenes.ts";

type Rgb = [number, number, number];

const MAP_COLOUR: [number, number, number, number] = [0.2, 0.4, 0.6, 1];
const ONLY_IN_WHITE_COLOUR: [number, number, number, number] = [0.9, 0.1, 0.1, 1];
const SIZE = 40;
const SCENE_VIEW: RenderRequest = { centre: { x: 60, y: -60 }, pixelsPerMm: 3, width: 390, height: 390 };
const REUSE = { width: 1600, height: 1600, centre: { x: 35, y: 50 }, pixelsPerMm: 32 };
const PURPLE_VIEW: RenderRequest = { centre: { x: 50, y: -40 }, pixelsPerMm: 6, width: 600, height: 480 };

function rectangle(minX: number, minY: number, maxX: number, maxY: number) {
  return [minX, minY, maxX, minY, maxX, maxY, minX, maxY];
}

function circle(x: number, y: number, radius: number) {
  const ring: number[] = [];
  for (let step = 0; step < 256; step++) {
    const angle = (-2 * Math.PI * step) / 256;
    ring.push(x + radius * Math.cos(angle), y + radius * Math.sin(angle));
  }
  return ring;
}

function pixels(base64: string, width: number) {
  const data = Buffer.from(base64, "base64");
  return {
    data,
    at: (x: number, y: number): Rgb => {
      const offset = (y * width + x) * 4;
      return [data[offset], data[offset + 1], data[offset + 2]];
    },
  };
}

function mix(colour: number[], white: number, factor: number): Rgb {
  return [0, 1, 2].map((channel) => 255 * (colour[channel] * factor + white * (1 - factor))) as Rgb;
}

function near(actual: number[], expected: number[], tolerance = 1.5) {
  return actual.every((value, index) => Math.abs(value - expected[index]) <= tolerance);
}

async function handMade(page: Page, request: HandMadeRequest) {
  return page.evaluate((request) => window.omstrCanvasCheck.renderHandMade(request), request);
}

function whiteLeftHalf(opacity: number, generation: number): HandMadeWhite {
  return { rings: [rectangle(-10, -10, 20.5, SIZE + 10)], opacity, generation, change: null };
}

function mapLayer(whitening: HandMadeLayer["whitening"], colour = MAP_COLOUR, rect: [number, number, number, number] = [0, 0, SIZE, SIZE]): HandMadeLayer {
  return { opacity: 1, blend: "normal", whitening, shapes: [{ rect, color: colour }] };
}

async function render(page: Page, request: RenderRequest = SCENE_VIEW): Promise<Rendered> {
  return page.evaluate((request) => window.omstrCanvasCheck.render(request), request);
}

async function openCourseScene(page: Page, name: string): Promise<Opened> {
  return openScene(page, resolve(coursePaint, name), showOf(name, swiftScene(name)));
}

function underlayOf(opened: Opened) {
  const underlay = opened.layers.find((layer) => layer.content.kind === "underlay")?.content.underlay;
  if (!underlay) throw new Error("下絵の層が無い");
  return underlay;
}

function madeSince(before: Rendered, after: Rendered) {
  return { marks: after.counters.markLayersMade - before.counters.markLayersMade, meshes: after.counters.meshNames.slice(before.counters.meshNames.length) };
}

function differingPixels(a: Rendered, b: Rendered) {
  const [x, y] = [Buffer.from(a.pixels, "base64"), Buffer.from(b.pixels, "base64")];
  let count = 0;
  for (let offset = 0; offset < x.length; offset += 4) {
    if ([0, 1, 2].some((channel) => Math.abs(x[offset + channel] - y[offset + channel]) > 3)) count++;
  }
  return count;
}

test("TheWhiteFactorsFollowTheFormulaInsideOutsideAndOnTheEdge", async ({ page }) => {
  await openCanvasCheck(page);
  const centre = { x: SIZE / 2, y: SIZE / 2 };
  for (const p of [1, 0.5]) {
    const dimmed = await handMade(page, { width: SIZE, height: SIZE, centre, layers: [mapLayer("dimmedInWhite")], white: whiteLeftHalf(p, p * 10) });
    const only = await handMade(page, { width: SIZE, height: SIZE, centre, layers: [mapLayer("onlyInWhite", ONLY_IN_WHITE_COLOUR)], white: whiteLeftHalf(p, p * 10 + 1) });
    const [d, o] = [pixels(dimmed.pixels, SIZE), pixels(only.pixels, SIZE)];
    const cases: { name: string; x: number; w: number }[] = [
      { name: "白の中", x: 10, w: 1 },
      { name: "白の縁", x: 20, w: 0.5 },
      { name: "白の外", x: 30, w: 0 },
    ];
    for (const { name, x, w } of cases) {
      const expectedDimmed = mix(MAP_COLOUR, 1, 1 - p * w);
      const expectedOnly = mix(ONLY_IN_WHITE_COLOUR, 1, p > 0 ? w : 0);
      expect(near(d.at(x, 20), expectedDimmed), `dimmedInWhite ${name} p=${p} ${d.at(x, 20)} ${expectedDimmed}`).toBe(true);
      expect(near(o.at(x, 20), expectedOnly), `onlyInWhite ${name} p=${p} ${o.at(x, 20)} ${expectedOnly}`).toBe(true);
    }
    const inside = d.at(10, 20);
    const underlayInWhite = [0, 1, 2].map((channel) => 255 * (MAP_COLOUR[channel] * (1 - p) + p));
    expect(near(inside, underlayInWhite), `下絵 × (1 − p) ＋ p ${inside} ${underlayInWhite}`).toBe(true);
  }
  const none = await handMade(page, { width: SIZE, height: SIZE, centre, layers: [mapLayer("onlyInWhite", ONLY_IN_WHITE_COLOUR)], white: whiteLeftHalf(0, 99) });
  expect(none.frame).toMatchObject({ layersDrawn: 0, drawn: [] });
  expect(pixels(none.pixels, SIZE).at(10, 20)).toEqual([255, 255, 255]);
});

test("TheWhiteIsFilledByTheWindingRule", async ({ page }) => {
  await openCanvasCheck(page);
  const centre = { x: SIZE / 2, y: SIZE / 2 };
  const overlapping = await handMade(page, {
    width: SIZE,
    height: SIZE,
    centre,
    layers: [mapLayer("dimmedInWhite")],
    white: { rings: [rectangle(0, 0, 25, 25), rectangle(15, 15, SIZE, SIZE)], opacity: 1, generation: 1, change: null },
  });
  const o = pixels(overlapping.pixels, SIZE);
  expect(o.at(20, 20), "重なった所").toEqual([255, 255, 255]);
  expect(o.at(5, 35), "一つ目だけの所").toEqual([255, 255, 255]);
  expect(o.at(35, 5), "二つ目だけの所").toEqual([255, 255, 255]);
  expect(near(o.at(5, 5), mix(MAP_COLOUR, 1, 1)), `白の外 ${o.at(5, 5)}`).toBe(true);
  const holed = await handMade(page, {
    width: SIZE,
    height: SIZE,
    centre,
    layers: [mapLayer("dimmedInWhite")],
    white: { rings: [rectangle(0, 0, SIZE, SIZE), circle(20, 20, 8)], opacity: 1, generation: 2, change: null },
  });
  const h = pixels(holed.pixels, SIZE);
  expect(near(h.at(20, 20), mix(MAP_COLOUR, 1, 1)), `円の穴 ${h.at(20, 20)}`).toBe(true);
  expect(h.at(3, 3), "正方形の白").toEqual([255, 255, 255]);
});

function reuseWhite(holeAt: number, opacity: number, generation: number, change: HandMadeWhite["change"]): HandMadeWhite {
  return { rings: [rectangle(0, 0, 100, 100), circle(holeAt, 50, 10)], opacity, generation, change };
}

async function reusePicture(page: Page, white: HandMadeWhite) {
  return handMade(page, { ...REUSE, digest: true, layers: [{ opacity: 1, blend: "normal", whitening: "dimmedInWhite", shapes: [{ rect: [0, 0, 100, 100], color: MAP_COLOUR }] }], white });
}

async function freshPicture(page: Page, white: HandMadeWhite) {
  await page.evaluate(() => window.omstrCanvasCheck.renderHandMade({ width: 1, height: 1, layers: [], white: null }));
  return reusePicture(page, white);
}

test("MovingTheWhiteRebuildsOnlyAroundTheChangeAndMatchesAFreshPicture", async ({ page }) => {
  await openCanvasCheck(page);
  await freshPicture(page, reuseWhite(30, 1, 0, null));
  const moved = await reusePicture(page, reuseWhite(32, 1, 1, { since: 0, bounds: [20, 40, 42, 60] }));
  expect(moved.frame.whiteRedraw).toBe("partial");
  expect(moved.frame.whitePixels).toBeGreaterThan(0);
  expect(moved.frame.whitePixels).toBeLessThan((REUSE.width * REUSE.height) / 2);
  const fresh = await freshPicture(page, reuseWhite(32, 1, 0, null));
  expect(fresh.frame.whiteRedraw).toBe("full");
  expect(moved.digest).toBe(fresh.digest);
});

test("AChangeMeasuredFromAnotherGenerationRedrawsTheWholeWhite", async ({ page }) => {
  await openCanvasCheck(page);
  await freshPicture(page, reuseWhite(30, 1, 0, null));
  const moved = await reusePicture(page, reuseWhite(60, 1, 2, { since: 1, bounds: [0, 0, 1, 1] }));
  expect(moved.frame.whiteRedraw).toBe("full");
  const fresh = await freshPicture(page, reuseWhite(60, 1, 0, null));
  expect(moved.digest).toBe(fresh.digest);
});

test("AChangedOpacityRedrawsTheWholeWhite", async ({ page }) => {
  await openCanvasCheck(page);
  await freshPicture(page, reuseWhite(30, 1, 0, null));
  const dimmed = await reusePicture(page, reuseWhite(30, 0.5, 1, { since: 0, bounds: null }));
  expect(dimmed.frame).toMatchObject({ whiteRedraw: "full", whitePixels: REUSE.width * REUSE.height });
  const fresh = await freshPicture(page, reuseWhite(30, 0.5, 0, null));
  expect(dimmed.digest).toBe(fresh.digest);
});

test("ChangingTheWhiteNeverRebuildsTheUnderlayTriangles", async ({ page }) => {
  await openCanvasCheck(page);
  const opened = await openCourseScene(page, "white-window-100-ocad-insert");
  const underlay = underlayOf(opened);
  const first = await render(page);
  expect(first.frame.drawn.some((id) => id.endsWith("-north")), `${first.frame.drawn}`).toBe(true);
  expect(first.counters.meshNames.some((name) => name.startsWith(`${underlay}:whole:`))).toBe(true);
  const generation = (await page.evaluate(() => window.omstrCanvasCheck.white()))!.generation;

  await page.evaluate(() => window.omstrCanvasCheck.setWhiteOpacity("A", 50));
  const dimmed = await render(page);
  expect((await page.evaluate(() => window.omstrCanvasCheck.white()))!.generation).toBeGreaterThan(generation);
  expect(madeSince(first, dimmed).meshes).toEqual([]);

  await page.evaluate(() => window.omstrCanvasCheck.addWhiteRectangle("A", [70, -100, 100, -70]));
  const edited = await render(page);
  expect(differingPixels(edited, dimmed)).toBeGreaterThan(100);
  expect(madeSince(dimmed, edited).meshes).toEqual([]);

  const panned = await render(page, { ...SCENE_VIEW, centre: { x: 64, y: -58 }, pixelsPerMm: 4 });
  expect(madeSince(edited, panned)).toEqual({ marks: 0, meshes: [] });

  await page.evaluate(() => window.omstrCanvasCheck.moveCourseControl("A", 2, 4, 0));
  const moved = await render(page);
  const movedMade = madeSince(panned, moved);
  expect(movedMade.marks).toBeGreaterThan(0);
  expect(movedMade.meshes).toEqual([]);
  expect(moved.frame.layersDrawn).toBeGreaterThan(0);

  await page.evaluate((underlay) => window.omstrCanvasCheck.dropNorthLineSymbols(underlay), underlay);
  const withoutNorth = await render(page);
  expect(madeSince(moved, withoutNorth).meshes.filter((name) => name.startsWith(`${underlay}:whole:`))).toEqual([]);
});

function underlaySceneNames(opened: Opened, underlay: string) {
  return opened.layers.flatMap((layer) => (layer.content.underlay === underlay && layer.content.scene ? [layer.content.scene.name] : []));
}

test("MovingAnOcadUnderlayDrawsTheOldScenesUntilTheNewOnesAreBuiltThenDropsTheOldOnes", async ({ page }) => {
  await openCanvasCheck(page);
  const opened = await openCourseScene(page, "white-window-100-ocad-insert");
  const underlay = underlayOf(opened);
  const read = { ...SCENE_VIEW, digest: true };
  const before = await render(page, read);
  const oldMeshes = await page.evaluate(() => window.omstrCanvasCheck.liveMeshes());
  expect(oldMeshes.some((name) => name.startsWith(`${underlay}:whole:`)), `${oldMeshes}`).toBe(true);
  expect(oldMeshes.some((name) => name.startsWith(`${underlay}:`) && !name.startsWith(`${underlay}:whole:`)), `${oldMeshes}`).toBe(true);

  const moved = await page.evaluate(({ underlay, read }) => window.omstrCanvasCheck.moveUnderlay(underlay, 10, 5, read), { underlay, read });
  expect(moved.drewWhileBuilding).toBe(true);
  expect(moved.during.digest).toBe(before.digest);
  const named = underlaySceneNames(moved.opened, underlay);
  const left = moved.meshes.filter((name) => name.startsWith(`${underlay}:`));
  expect(left.filter((name) => oldMeshes.includes(name))).toEqual([]);
  expect(left.filter((name) => !named.includes(name))).toEqual([]);
  expect(left.length).toBeGreaterThan(0);
  expect((await render(page, read)).digest).not.toBe(before.digest);

  const back = await page.evaluate(({ underlay, read }) => window.omstrCanvasCheck.moveUnderlay(underlay, -10, -5, read), { underlay, read });
  const backLeft = back.meshes.filter((name) => name.startsWith(`${underlay}:`));
  expect(backLeft.filter((name) => !underlaySceneNames(back.opened, underlay).includes(name))).toEqual([]);
  expect((await render(page, read)).digest).toBe(before.digest);
});

test("BendingAtStageThreeLightensTheWhiteUntilPressUp", async ({ page }) => {
  await openCanvasCheck(page);
  await openCourseScene(page, "hide-in-white");
  const original = (await page.evaluate(() => window.omstrCanvasCheck.white()))!.opacity;
  expect(original).toBeGreaterThan(0.5);
  const view: CanvasView = { centre: SCENE_VIEW.centre, pointsPerMm: SCENE_VIEW.pixelsPerMm, cssWidth: SCENE_VIEW.width, cssHeight: SCENE_VIEW.height };
  const legMiddle = { x: 27.5, y: -17.5 };
  const from = { x: (legMiddle.x - view.centre.x) * view.pointsPerMm + view.cssWidth / 2, y: view.cssHeight / 2 - (legMiddle.y - view.centre.y) * view.pointsPerMm };
  await page.evaluate(({ view, from }) => window.omstrCanvasCheck.pressAtScreen(view, from, "click"), { view, from });
  const dragged = await page.evaluate(
    ({ view, from, read }) => window.omstrCanvasCheck.dragAtScreen(view, from, { x: from.x, y: from.y + 30 }, 3, { ...read, digest: true }),
    { view, from, read: SCENE_VIEW },
  );
  expect(dragged.seen).toHaveLength(3);
  for (const seen of dragged.seen) {
    expect(seen.lightens).toBe(true);
    expect(seen.white!.opacity).toBe(Math.min(original, 0.5));
  }
  expect(dragged.outcome).not.toBe("");
  expect(await page.evaluate(() => window.omstrCanvasCheck.lightensWhite())).toBe(false);
  expect((await page.evaluate(() => window.omstrCanvasCheck.white()))!.opacity).toBe(original);
});

test("ChangingThePurpleSettingRebuildsTheLoadedUnderlay", async ({ page }) => {
  await openCanvasCheck(page);
  const opened = await openCourseScene(page, "ocad-insert-course-A");
  const underlay = underlayOf(opened);
  const order = (layers: Opened["layers"]) => layers.map((layer) => `${layer.id}:${JSON.stringify(layer.content.positions ?? null)}`);
  const before = await render(page, { ...SCENE_VIEW, digest: true });
  const followed = await page.evaluate((underlay) => window.omstrCanvasCheck.setPurpleBlend(underlay, true, false), underlay);
  expect(order(followed.layers)).not.toEqual(order(opened.layers));
  const reloaded = await page.evaluate((underlay) => window.omstrCanvasCheck.setPurpleBlend(underlay, true, true), underlay);
  expect(order(reloaded.layers)).not.toEqual(order(opened.layers));
  expect((await render(page, { ...SCENE_VIEW, digest: true })).digest).not.toBe(before.digest);
  const moved = await page.evaluate((underlay) => window.omstrCanvasCheck.setLowerPurplePosition(underlay, 0, true), underlay);
  expect(order(moved.layers).length).toBeGreaterThan(0);
});

test("TheOcadUnderlayDisplayFollowsTheAdjustmentFormula", async ({ page }) => {
  await openCanvasCheck(page);
  const opened = await openCourseScene(page, "ocad-insert-course-A");
  const underlay = underlayOf(opened);
  const at = { x: 350, y: 120 };
  const plain = pixels((await render(page)).pixels, SCENE_VIEW.width);
  const flat = [-1, 0, 1].every((dy) => [-1, 0, 1].every((dx) => plain.at(at.x + dx, at.y + dy).join() === plain.at(at.x, at.y).join()));
  expect(flat, `${plain.at(at.x, at.y)}`).toBe(true);
  const colour = plain.at(at.x, at.y).map((value) => value / 255);
  expect(colour.some((value) => value < 0.9)).toBe(true);

  await page.evaluate((underlay) => window.omstrCanvasCheck.setDisplay(underlay, 60, false), underlay);
  const dimmed = pixels((await render(page)).pixels, SCENE_VIEW.width).at(at.x, at.y);
  const expectedDimmed = colour.map((value) => 255 * (value + (1 - value) * 0.6));
  expect(near(dimmed, expectedDimmed, 2), `${dimmed} ${expectedDimmed}`).toBe(true);

  await page.evaluate((underlay) => window.omstrCanvasCheck.setDisplay(underlay, 0, true), underlay);
  const gray = pixels((await render(page)).pixels, SCENE_VIEW.width).at(at.x, at.y);
  const luma = 255 * (0.2126 * colour[0] + 0.7152 * colour[1] + 0.0722 * colour[2]);
  expect(near(gray, [luma, luma, luma], 2), `${gray} ${luma}`).toBe(true);
});

test("HiddenScenesAndOcadScenesAreBuiltInThrowawayWorkers", async ({ page }) => {
  await page.addInitScript(() => {
    const Original = window.Worker;
    const counted = { made: 0 };
    (window as unknown as { workersMade: typeof counted }).workersMade = counted;
    window.Worker = class extends Original {
      constructor(url: string | URL, options?: WorkerOptions) {
        super(url, options);
        counted.made++;
      }
    };
  });
  await openCanvasCheck(page);
  const before = await page.evaluate(() => (window as unknown as { workersMade: { made: number } }).workersMade.made);
  const opened = await openCourseScene(page, "hide-in-white");
  const made = (await page.evaluate(() => (window as unknown as { workersMade: { made: number } }).workersMade.made)) - before;
  expect(opened.scenesBuilt).toBeGreaterThan(1);
  expect(made).toBeGreaterThanOrEqual(opened.scenesBuilt);
  expect(opened.liveWorkers).toBe(0);
  expect(await page.evaluate(() => window.omstrCanvasCheck.liveWorkers())).toBe(0);
});

test("JapaneseFontsAreLoadedOnlyWhenTheLayersNeedThem", async ({ page }) => {
  await openCanvasCheck(page);
  await openCourseScene(page, "image-course-A");
  await render(page);
  expect(await page.evaluate(() => window.omstrCanvasCheck.japaneseFontLoads())).toBe(0);
  await openCourseScene(page, "custom-insert");
  await render(page);
  expect(await page.evaluate(() => window.omstrCanvasCheck.japaneseFontLoads())).toBe(1);
  const texts = await page.evaluate(() => window.omstrCanvasCheck.customTexts());
  expect(texts.length).toBeGreaterThan(0);
  const lines = texts.flatMap((entry) => entry.lines).filter((line) => line.glyphs > 0);
  expect(lines.length).toBeGreaterThan(0);
  expect(lines.filter((line) => !(line.width > 0))).toEqual([]);
});

function purplePixels(rendered: Rendered) {
  const data = Buffer.from(rendered.pixels, "base64");
  let count = 0;
  for (let offset = 0; offset < data.length; offset += 4) if (data[offset] > 120 && data[offset + 1] < 110 && data[offset + 2] > 200) count++;
  return count;
}

test("DrawsTheCourseInPurpleOnTheGpuCanvas", async ({ page }) => {
  await openCanvasCheck(page);
  const input = sceneInput(resolve(coursePaint, "image-course-A"));
  const project = JSON.parse(Buffer.from(input.project, "base64").toString("utf8"));
  project.event.controls = [];
  for (const course of project.event.courses) {
    course.elements = [];
    course.legs = [];
  }
  await page.evaluate((request) => window.omstrCanvasCheck.open(request), { ...input, project: Buffer.from(JSON.stringify(project)).toString("base64"), course: "A", overview: false, stage: null });
  const underlay = (await page.evaluate(() => window.omstrCanvasCheck.relayer())).layers.find((layer) => layer.content.kind === "underlay")!.content.underlay!;
  expect(purplePixels(await render(page, PURPLE_VIEW))).toBe(0);
  const clicks: { kind: "start" | "control" | "finish"; x: number; y: number }[] = [
    { kind: "start", x: 10, y: -10 },
    { kind: "control", x: 40, y: -20 },
    { kind: "control", x: 70, y: -15 },
    { kind: "finish", x: 90, y: -60 },
  ];
  for (const click of clicks) {
    await page.evaluate((kind) => window.omstrCanvasCheck.useAddTool(kind), click.kind);
    await page.evaluate(({ x, y }) => window.omstrCanvasCheck.pressAtMap({ x, y }, 4 / 6, "click"), click);
  }
  expect(purplePixels(await render(page, PURPLE_VIEW))).toBeGreaterThan(500);
  await page.evaluate((underlay) => window.omstrCanvasCheck.setDisplay(underlay, 60, false), underlay);
  expect(purplePixels(await render(page, PURPLE_VIEW))).toBeGreaterThan(500);
});
