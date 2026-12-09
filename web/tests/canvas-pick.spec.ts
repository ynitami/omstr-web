import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { canvasScenes, coursePaint, openCanvasCheck, openScene, type CanvasView, type MapPoint } from "./support/canvasScenes.ts";

type Scene = { folder: string; course: string; stage: number; printAreaTool?: boolean };
type PressKind = "click" | "hover" | "hits";

const stage4: Scene = { folder: resolve(coursePaint, "stage-4"), course: "A", stage: 4 };
const printing: Scene = { ...stage4, printAreaTool: true };
const windows: Scene = { folder: resolve(canvasScenes, "tags-map-windows"), course: "A", stage: 4 };
const splits: Scene = { folder: resolve(canvasScenes, "tags-splits"), course: "A", stage: 2 };
const variation: Scene = { folder: resolve(coursePaint, "image-variation-RA"), course: "RA", stage: 2 };

const usual: CanvasView = { centre: { x: 60, y: -60 }, pointsPerMm: 3, cssWidth: 390, cssHeight: 390 };
const aboveTheMap: CanvasView = { ...usual, centre: { x: 0, y: 10 } };

const points: { what: string; scene: Scene; view: CanvasView; screen: MapPoint; hover: RegExp; hits: RegExp }[] = [
  { what: "何も無い所", scene: stage4, view: usual, screen: { x: 6.5, y: 6.5 }, hover: /^None$/, hits: /custom_object: None/ },
  { what: "スタート", scene: stage4, view: usual, screen: { x: 58.5, y: 45.5 }, hover: /Control\("s1/, hits: /window_tag: None/ },
  { what: "番号", scene: stage4, view: usual, screen: { x: 149.5, y: 45.5 }, hover: /Number\("31/, hits: /window_tag: None/ },
  { what: "レッグ", scene: stage4, view: usual, screen: { x: 97.5, y: 71.5 }, hover: /Leg \{ from: "s1/, hits: /window_tag: None/ },
  { what: "カスタムのオブジェクト", scene: stage4, view: usual, screen: { x: 227.5, y: 71.5 }, hover: /^None$/, hits: /custom_object: Some/ },
  { what: "置いたコントロール", scene: stage4, view: usual, screen: { x: 292.5, y: 84.5 }, hover: /PoolControl\("35"\)/, hits: /custom_object: None/ },
  { what: "番号とカスタムの重なり", scene: stage4, view: usual, screen: { x: 279.5, y: 188.5 }, hover: /Number\("36/, hits: /custom_object: Some/ },
  { what: "分岐のあるコースの置いたコントロール", scene: variation, view: usual, screen: { x: 318.5, y: 266.5 }, hover: /PoolControl\("32"\)/, hits: /window_tag: None/ },
  { what: "地図の窓の線", scene: windows, view: usual, screen: { x: 84.5, y: 6.5 }, hover: /^None$/, hits: /window_line: Some/ },
  { what: "地図の窓の札", scene: windows, view: aboveTheMap, screen: { x: 189.9, y: 174.6 }, hover: /^None$/, hits: /window_tag: Some/ },
  { what: "分割の札", scene: splits, view: usual, screen: { x: 71.5, y: 136.5 }, hover: /Control\("33@9"\)/, hits: /split_tag: Some\("33@9"\)/ },
  { what: "印刷範囲の枠", scene: printing, view: usual, screen: { x: 15, y: 195 }, hover: /^None$/, hits: /print_area: Some\((?!Inside)/ },
  { what: "印刷範囲の中", scene: printing, view: usual, screen: { x: 195, y: 195 }, hover: /^None$/, hits: /print_area: Some\(Inside\)/ },
];

function mapPointByTheSwiftFormula(view: CanvasView, screen: MapPoint): MapPoint {
  return { x: view.centre.x + (screen.x - view.cssWidth / 2) / view.pointsPerMm, y: view.centre.y - (screen.y - view.cssHeight / 2) / view.pointsPerMm };
}

function upsideDown(view: CanvasView, screen: MapPoint): MapPoint {
  return { x: view.centre.x + (screen.x - view.cssWidth / 2) / view.pointsPerMm, y: view.centre.y + (screen.y - view.cssHeight / 2) / view.pointsPerMm };
}

async function open(page: Page, scene: Scene) {
  await openScene(page, scene.folder, { course: scene.course, overview: false, stage: scene.stage });
  if (scene.printAreaTool) await page.evaluate(() => window.omstrCanvasCheck.usePrintAreaTool(true));
}

function atScreen(page: Page, view: CanvasView, screen: MapPoint, kind: PressKind) {
  return page.evaluate(({ view, screen, kind }) => window.omstrCanvasCheck.pressAtScreen(view, screen, kind).then((pressed) => pressed.report), { view, screen, kind });
}

function atMap(page: Page, point: MapPoint, tolerance: number, kind: PressKind) {
  return page.evaluate(({ point, tolerance, kind }) => window.omstrCanvasCheck.pressAtMap(point, tolerance, kind), { point, tolerance, kind });
}

test("APointOnTheScreenPressesWhatTheSameMapPointPressesInRust", async ({ page }) => {
  test.setTimeout(240_000);
  await openCanvasCheck(page);
  const flippedDiffers: string[] = [];
  for (const point of points) {
    const map = mapPointByTheSwiftFormula(point.view, point.screen);
    const tolerance = 4 / point.view.pointsPerMm;
    await open(page, point.scene);
    const before = await page.evaluate(() => window.omstrCanvasCheck.snapshot());
    const screenHover = await atScreen(page, point.view, point.screen, "hover");
    const screenHits = await atScreen(page, point.view, point.screen, "hits");
    expect(await page.evaluate(() => window.omstrCanvasCheck.snapshot()), point.what).toBe(before);
    expect(screenHover, point.what).toMatch(point.hover);
    expect(screenHits, point.what).toMatch(point.hits);
    expect(await atMap(page, map, tolerance, "hover"), point.what).toBe(screenHover);
    expect(await atMap(page, map, tolerance, "hits"), point.what).toBe(screenHits);
    const flipped = upsideDown(point.view, point.screen);
    if ((await atMap(page, flipped, tolerance, "hover")) !== screenHover || (await atMap(page, flipped, tolerance, "hits")) !== screenHits) flippedDiffers.push(point.what);
    const screenClick = await atScreen(page, point.view, point.screen, "click");
    await open(page, point.scene);
    expect(await atMap(page, map, tolerance, "click"), point.what).toBe(screenClick);
  }
  expect(points.length).toBeGreaterThanOrEqual(12);
  expect(flippedDiffers.length).toBeGreaterThanOrEqual(points.length - 3);
});

const control31 = { x: 40, y: -20 };

async function rimBelow(page: Page) {
  let inside = 0;
  let outside = 10;
  while (outside - inside > 1e-6) {
    const middle = (inside + outside) / 2;
    if (/Control\("31@/.test(await atMap(page, { x: control31.x, y: control31.y - middle }, 0, "hover"))) inside = middle;
    else outside = middle;
  }
  return inside;
}

for (const pointsPerMm of [3, 12]) {
  test(`TheControlIsPickedWithinFourPointsOfItsRimAt${pointsPerMm}PointsPerMm`, async ({ page }) => {
    await openCanvasCheck(page);
    await open(page, stage4);
    const rim = await rimBelow(page);
    expect(rim).toBeGreaterThan(3);
    const view: CanvasView = { centre: control31, pointsPerMm, cssWidth: 390, cssHeight: 390 };
    const below = (cssPixels: number) => ({ x: 195, y: 195 + rim * pointsPerMm + cssPixels });
    expect(await atScreen(page, view, below(3.9), "hover")).toMatch(/Control\("31@/);
    expect(await atScreen(page, view, below(4.1), "hover")).toBe("None");
  });
}

test("TheSameScreenPointPressesTheSameThingWhateverTheDevicePixelRatio", async ({ page }, testInfo) => {
  await openCanvasCheck(page);
  await open(page, stage4);
  const ratio = await page.evaluate(() => window.devicePixelRatio);
  expect(ratio).toBe(testInfo.project.name === "webkit" ? 2 : 1);
  const map = await page.evaluate((view) => window.omstrCanvasCheck.mapPoint(view, { x: 97.5, y: 71.5 }), usual);
  expect(map.x).toBeCloseTo(60 + (97.5 - 195) / 3, 9);
  expect(map.y).toBeCloseTo(-60 - (71.5 - 195) / 3, 9);
  expect(await atScreen(page, usual, { x: 97.5, y: 71.5 }, "hover")).toMatch(/Leg \{ from: "s1/);
});

test("TheVisibleCanvasDrawsAtPointsPerMmTimesTheDevicePixelRatio", async ({ page }) => {
  await openCanvasCheck(page);
  await open(page, stage4);
  const rim = await rimBelow(page);
  const view: CanvasView = { centre: control31, pointsPerMm: 12, cssWidth: 200, cssHeight: 200 };
  const drawn = await page.evaluate((view) => window.omstrCanvasCheck.renderVisible(view), view);
  expect(drawn.width).toBe(200 * drawn.ratio);
  expect(drawn.height).toBe(200 * drawn.ratio);
  const pixels = Buffer.from(drawn.pixels, "base64");
  const purpleness = (x: number, y: number) => {
    const at = (y * drawn.width + x) * 4;
    return pixels[at] + pixels[at + 2] - 2 * pixels[at + 1];
  };
  const centre = 100 * drawn.ratio;
  const ringAlong = (step: [number, number]) => {
    let best = 0;
    let bestAt = 0;
    for (let distance = 0; distance < centre; distance++) {
      const value = purpleness(Math.round(centre + step[0] * distance), Math.round(centre + step[1] * distance));
      if (value > best) [best, bestAt] = [value, distance];
    }
    return bestAt;
  };
  const found = ([[1, 0], [-1, 0], [0, 1]] as [number, number][]).map((step) => ringAlong(step) / (12 * drawn.ratio));
  expect(found.map((millimetres) => rim - 0.6 <= millimetres && millimetres <= rim)).toEqual([true, true, true]);
});

test("TheSplitTagLightsItsControlOnlyBecauseTheHitsAreFilledIn", async ({ page }) => {
  await openCanvasCheck(page);
  await open(page, splits);
  const map = mapPointByTheSwiftFormula(usual, { x: 71.5, y: 136.5 });
  expect(await atScreen(page, usual, { x: 71.5, y: 136.5 }, "hover")).toBe('Some(Control("33@9"))');
  expect(await page.evaluate(({ map }) => window.omstrCanvasCheck.hoverWithoutHits(map, 4 / 3), { map })).not.toBe('Some(Control("33@9"))');
});
