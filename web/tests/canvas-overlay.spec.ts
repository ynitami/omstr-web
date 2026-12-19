import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { repositoryRoot } from "./support/environment.ts";
import { canvasScenes, coursePaint, openCanvasCheck, openScene, type CanvasView, type MapPoint, type OverlayItemJson, type OverlayPartJson } from "./support/canvasScenes.ts";

type CssBox = { minX: number; minY: number; maxX: number; maxY: number };

const windows = resolve(canvasScenes, "tags-map-windows");
const paperNotices = resolve(canvasScenes, "tags-paper-notices");
const stage4 = resolve(coursePaint, "stage-4");
const aboveTheMap: CanvasView = { centre: { x: 0, y: 10 }, pointsPerMm: 3, cssWidth: 390, cssHeight: 390 };
const usual: CanvasView = { centre: { x: 60, y: -60 }, pointsPerMm: 3, cssWidth: 390, cssHeight: 390 };
const screens = resolve(repositoryRoot, "tmp/WC-2/screens");

function cssBySwiftFormula(view: CanvasView, map: MapPoint, offset: MapPoint = { x: 0, y: 0 }): MapPoint {
  return {
    x: view.cssWidth / 2 + (map.x - view.centre.x) * view.pointsPerMm + offset.x,
    y: view.cssHeight / 2 - ((map.y - view.centre.y) * view.pointsPerMm + offset.y),
  };
}

function cssBoxOfMapRect(view: CanvasView, [x, y, width, height]: [number, number, number, number]): CssBox {
  const low = cssBySwiftFormula(view, { x, y });
  const high = cssBySwiftFormula(view, { x: x + width, y: y + height });
  return { minX: Math.min(low.x, high.x), minY: Math.min(low.y, high.y), maxX: Math.max(low.x, high.x), maxY: Math.max(low.y, high.y) };
}

function cssBoxOfPart(view: CanvasView, part: OverlayPartJson): CssBox {
  const points: MapPoint[] = [];
  for (const command of part.d) {
    for (let index = 1; index + 1 < command.length; index += 2) {
      const x = command[index] as number;
      const y = command[index + 1] as number;
      points.push(part.anchor ? cssBySwiftFormula(view, { x: part.anchor[0], y: part.anchor[1] }, { x, y }) : cssBySwiftFormula(view, { x, y }));
    }
  }
  expect(points.length).toBeGreaterThan(0);
  return {
    minX: Math.min(...points.map((point) => point.x)),
    minY: Math.min(...points.map((point) => point.y)),
    maxX: Math.max(...points.map((point) => point.x)),
    maxY: Math.max(...points.map((point) => point.y)),
  };
}

type Painted = { ratio: number; width: number; height: number; kinds: string[]; data: Uint8Array };

async function paint(page: Page, view: CanvasView, hover?: MapPoint): Promise<Painted> {
  const painted = await page.evaluate(({ view, hover }) => window.omstrCanvasCheck.renderOverlay(view, hover ? { hover } : {}), { view, hover });
  return { ...painted, data: new Uint8Array(Buffer.from(painted.pixels, "base64")) };
}

function alphaAt(painted: Painted, css: MapPoint) {
  const x = Math.round(css.x * painted.ratio);
  const y = Math.round(css.y * painted.ratio);
  return painted.data[(y * painted.width + x) * 4 + 3];
}

function rgbaAt(painted: Painted, x: number, y: number) {
  const at = (y * painted.width + x) * 4;
  return [painted.data[at], painted.data[at + 1], painted.data[at + 2], painted.data[at + 3]];
}

function items(page: Page, view: CanvasView, hover?: MapPoint): Promise<OverlayItemJson[]> {
  return page.evaluate(({ view, hover }) => window.omstrCanvasCheck.overlayItems(view, hover ? { hover } : {}), { view, hover });
}

test("TheMapWindowTagIsDrawnOnTheTopSideOfItsFrameOnTheScreen", async ({ page }) => {
  await openCanvasCheck(page);
  await openScene(page, windows, { course: "A", overview: false, stage: 4 });
  const view = aboveTheMap;
  const tags = await page.evaluate((ppm) => window.omstrCanvasCheck.windowTags(ppm), view.pointsPerMm);
  const drawn = await items(page, view);
  const frames = drawn.filter((item) => item.kind === "window-outline").map((item) => cssBoxOfPart(view, item.parts[0]));
  expect(tags.length).toBeGreaterThan(0);
  expect(frames.length).toBeGreaterThan(0);
  const painted = await paint(page, view);
  let checked = 0;
  for (const tag of tags) {
    const [minX, minY, maxX, maxY] = tag.rect;
    const box = cssBoxOfMapRect(view, [minX, minY, maxX - minX, maxY - minY]);
    const below = frames.filter((frame) => frame.minX - 0.5 <= box.minX && box.minX <= frame.maxX);
    expect(below.length).toBeGreaterThan(0);
    expect(below.some((frame) => box.maxY < frame.minY)).toBe(true);
    if (box.minX < 0 || box.maxX > view.cssWidth || box.minY < 0 || box.maxY > view.cssHeight) continue;
    expect(alphaAt(painted, { x: box.minX + 2, y: (box.minY + box.maxY) / 2 })).toBe(255);
    expect(alphaAt(painted, { x: (box.minX + box.maxX) / 2, y: box.maxY + (box.maxY - box.minY) })).not.toBe(255);
    checked++;
  }
  expect(checked).toBeGreaterThan(0);
});

test("ThePaperViewPutsARightTopNoticeTagBesideTheTopRightOfItsWindow", async ({ page }) => {
  await openCanvasCheck(page);
  await openScene(page, paperNotices, { course: "A", overview: false, stage: 4 });
  const [sheet] = await page.evaluate(() => window.omstrCanvasCheck.sheets());
  await page.evaluate((sheet) => window.omstrCanvasCheck.showPaper(sheet, null), sheet.id);
  const tried: string[] = [];
  let found: { ppm: number; tag: { rect: [number, number, number, number]; windowRect: [number, number, number, number] } } | null = null;
  for (const ppm of [0.5, 1, 1.5, 2, 3, 4, 6]) {
    const tags = await page.evaluate((ppm) => window.omstrCanvasCheck.paperNoticeTags(ppm), ppm);
    tried.push(`${ppm}: ${tags.map((tag) => tag.placement).join(",")}`);
    const rightTop = tags.find((tag) => tag.placement === "RightTop");
    if (rightTop) {
      found = { ppm, tag: rightTop };
      break;
    }
  }
  expect(found, tried.join(" / ")).not.toBeNull();
  const { ppm, tag } = found!;
  const toMap = ([minX, minY, maxX, maxY]: [number, number, number, number]): [number, number, number, number] => [minX / ppm, minY / ppm, (maxX - minX) / ppm, (maxY - minY) / ppm];
  const windowOnMap = toMap(tag.windowRect);
  const view: CanvasView = { centre: { x: windowOnMap[0] + windowOnMap[2], y: windowOnMap[1] + windowOnMap[3] }, pointsPerMm: ppm, cssWidth: 390, cssHeight: 390 };
  const frame = cssBoxOfMapRect(view, windowOnMap);
  const box = cssBoxOfMapRect(view, toMap(tag.rect));
  expect(box.minY).toBeCloseTo(frame.minY, 6);
  expect(box.minX).toBeCloseTo(frame.maxX + 4, 6);
  const drawn = (await items(page, view)).filter((item) => item.kind === "paper-notice-tag");
  expect(drawn.some((item) => {
    const part = cssBoxOfPart(view, item.parts[0]);
    return Math.abs(part.minX - box.minX) < 1e-6 && Math.abs(part.minY - box.minY) < 1e-6;
  })).toBe(true);
  const painted = await paint(page, view);
  expect(painted.kinds).toContain("paper");
  const nearNotice = (x: number, y: number) => {
    const [red, , blue] = rgbaAt(painted, Math.round(x * painted.ratio), Math.round(y * painted.ratio));
    return red - blue > 50;
  };
  const topEdge = [-0.5, 0, 0.5].some((dy) => nearNotice(box.minX + 10, box.minY + dy));
  const bottomEdge = [-0.5, 0, 0.5].some((dy) => nearNotice(box.minX + 10, box.maxY + dy));
  expect(topEdge && bottomEdge).toBe(true);
  expect(rgbaAt(painted, Math.round((box.minX + 2) * painted.ratio), Math.round((box.maxY - 2) * painted.ratio))).toEqual([255, 255, 255, 255]);
});

test("TheOverlayCanvasDrawsAtPointsPerMmTimesTheDevicePixelRatio", async ({ page }) => {
  await openCanvasCheck(page);
  await openScene(page, stage4, { course: "A", overview: false, stage: 2 });
  await page.evaluate((view) => window.omstrCanvasCheck.pressAtScreen(view, { x: 58.5, y: 45.5 }, "click"), usual);
  const selected = (await items(page, usual)).filter((item) => item.kind === "selected");
  expect(selected.length).toBe(1);
  const ring = cssBoxOfPart(usual, selected[0].parts[0]);
  const centre = { x: (ring.minX + ring.maxX) / 2, y: (ring.minY + ring.maxY) / 2 };
  const radius = (ring.maxX - ring.minX) / 2;
  expect(radius).toBeCloseTo(3.75 * usual.pointsPerMm + 3, 6);
  const painted = await paint(page, usual);
  const ratio = await page.evaluate(() => window.devicePixelRatio);
  expect(painted.ratio).toBe(ratio);
  expect(painted.width).toBe(usual.cssWidth * ratio);
  const row = Math.round(centre.y * ratio);
  const inked: number[] = [];
  for (let x = Math.round(centre.x * ratio); x < painted.width; x++) if (rgbaAt(painted, x, row)[3] > 128) inked.push(x);
  expect(inked.length).toBeGreaterThan(0);
  const middleOfLine = (inked[0] + inked.filter((x) => x - inked[0] < 4 * ratio).at(-1)!) / 2 + 0.5;
  expect(Math.abs(middleOfLine - (centre.x + radius) * ratio)).toBeLessThan(1.5);
});

test("TheStageFlowOpensPlacesWhitensPressesATagAndShowsThePaper", async ({ page }, testInfo) => {
  test.setTimeout(180_000);
  mkdirSync(screens, { recursive: true });
  const shot = (step: string) => page.screenshot({ path: resolve(screens, `${testInfo.project.name}-${step}.png`) });
  await openCanvasCheck(page);
  const opened = await openScene(page, resolve(coursePaint, "white-corridor-50-image"), { course: "A", overview: false, stage: 2 });
  expect(opened.layers.length).toBeGreaterThan(0);
  const whiteBefore = await page.evaluate(() => window.omstrCanvasCheck.white());
  expect(whiteBefore).not.toBeNull();
  await page.evaluate((view) => window.omstrCanvasCheck.renderVisible(view), usual);
  await paint(page, usual);
  await shot("1-open");
  await page.evaluate(() => window.omstrCanvasCheck.useAddTool("control"));
  const added = cssBySwiftFormula(usual, { x: 20, y: -100 });
  await page.evaluate(({ view, screen }) => window.omstrCanvasCheck.pressAtScreen(view, screen, "click"), { view: usual, screen: added });
  expect(await page.evaluate(() => window.omstrCanvasCheck.snapshot())).toContain("MapPoint { x: 20.0, y: -100.0 }");
  await page.evaluate((view) => window.omstrCanvasCheck.renderVisible(view), usual);
  await paint(page, usual);
  await shot("2-course");
  await page.evaluate(() => window.omstrCanvasCheck.setStage(3));
  await page.evaluate(() => window.omstrCanvasCheck.setWhiteOpacity("A", 100));
  await page.evaluate(() => window.omstrCanvasCheck.addWhiteRectangle("A", [70, -100, 100, -70]));
  const whiteAfter = await page.evaluate(() => window.omstrCanvasCheck.white());
  expect(whiteAfter!.opacity).toBe(1);
  expect(whiteAfter!.generation).toBeGreaterThan(whiteBefore!.generation);
  await page.evaluate((view) => window.omstrCanvasCheck.renderVisible(view), usual);
  await paint(page, usual);
  await shot("3-white");
  await openScene(page, windows, { course: "A", overview: false, stage: 4 });
  const tags = await page.evaluate((ppm) => window.omstrCanvasCheck.windowTags(ppm), aboveTheMap.pointsPerMm);
  const [minX, minY, maxX, maxY] = tags[0].rect;
  const onTag = cssBySwiftFormula(aboveTheMap, { x: (minX + maxX) / 2, y: (minY + maxY) / 2 });
  const pressed = await page.evaluate(({ view, screen }) => window.omstrCanvasCheck.pressAtScreen(view, screen, "click"), { view: aboveTheMap, screen: onTag });
  expect(pressed.report).toMatch(/window_tag: Some/);
  await page.evaluate((view) => window.omstrCanvasCheck.renderVisible(view), aboveTheMap);
  await paint(page, aboveTheMap);
  await shot("4-window-tag");
  const [sheet] = await page.evaluate(() => window.omstrCanvasCheck.sheets());
  await page.evaluate((sheet) => window.omstrCanvasCheck.showPaper(sheet, null), sheet.id);
  const paperView: CanvasView = { centre: { x: 148, y: 105 }, pointsPerMm: 1.2, cssWidth: 390, cssHeight: 390 };
  const paper = await paint(page, paperView);
  expect(paper.kinds.slice(0, 2)).toEqual(["desk", "paper"]);
  await shot("5-paper");
});
