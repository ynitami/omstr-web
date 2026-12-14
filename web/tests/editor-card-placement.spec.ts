import { expect, test, type Page } from "@playwright/test";
import { clickMap, COURSE_CONTROLS, drawn, enterStage, launchWithProject, mapState, pageOf, syntheticEvent, TWO_COURSES, type Point } from "./support/mapPage.ts";

const INSET = 12;
const CARD_GAP = 28;

type Box = { x: number; y: number; width: number; height: number };

const CONTROL_31 = COURSE_CONTROLS[1].at;
const CONTROL_32 = COURSE_CONTROLS[2].at;

function lineProject() {
  const controls = [
    { id: "line-s", code: "S1", kind: "start" as const, at: { x: -10, y: -40 } },
    { id: "line-31", code: "31", at: { x: 50, y: -40 } },
    { id: "line-f", code: "F1", kind: "finish" as const, at: { x: 110, y: -40 } },
  ];
  return syntheticEvent("一列の計画", controls, [{ id: "line", name: "L", controls: ["line-s", "line-31", "line-f"] }]);
}

function sampled(points: Point[]): Point[] {
  const between = points.slice(1).flatMap((next, index) => {
    const from = points[index];
    return Array.from({ length: 7 }, (_, step) => ({ x: from.x + ((next.x - from.x) * (step + 1)) / 8, y: from.y + ((next.y - from.y) * (step + 1)) / 8 }));
  });
  return [...points, ...between];
}

function holds(box: Box, point: Point): boolean {
  return point.x >= box.x && point.x < box.x + box.width && point.y >= box.y && point.y < box.y + box.height;
}

async function onPage(pane: Page, points: Point[]): Promise<Point[]> {
  return Promise.all(points.map((point) => pageOf(pane, point)));
}

async function cardBox(pane: Page): Promise<Box> {
  await drawn(pane);
  return (await pane.getByTestId("map-card").boundingBox())!;
}

async function visibleBox(pane: Page): Promise<Box> {
  const area = (await pane.getByTestId("map-area").boundingBox())!;
  const dock = (await pane.getByTestId("dock-area").boundingBox())!;
  const hint = (await pane.getByTestId("map-hint").boundingBox())!;
  const top = hint.y + hint.height;
  return { x: area.x + INSET, y: top, width: area.width - 2 * INSET, height: dock.y - top };
}

function clampedDown(frame: Box, visible: Box): Box {
  const bottom = visible.y + visible.height;
  const lift = frame.y < visible.y ? visible.y - frame.y : frame.y + frame.height > bottom ? bottom - frame.y - frame.height : 0;
  return { ...frame, y: frame.y + lift };
}

function swiftBesidePoint(point: Point, card: Box, visible: Box): Box[] {
  const ys = [point.y - card.height / 2, point.y + CARD_GAP / 2, point.y - CARD_GAP / 2 - card.height];
  const xs = [point.x + CARD_GAP, point.x - CARD_GAP - card.width];
  return ys.flatMap((y) => xs.map((x) => clampedDown({ x, y, width: card.width, height: card.height }, visible)));
}

function firstFree(candidates: Box[], visible: Box, kept: Point[]): Box | undefined {
  return candidates.find((frame) => inside(visible, frame) && kept.every((point) => !holds(frame, point)));
}

function expectAt(card: Box, expected: Box | undefined): void {
  expect(expected).toBeDefined();
  expect(Math.abs(card.x - expected!.x)).toBeLessThanOrEqual(1);
  expect(Math.abs(card.y - expected!.y)).toBeLessThanOrEqual(1);
}

function inside(outer: Box, inner: Box): boolean {
  return inner.x >= outer.x - 1 && inner.y >= outer.y - 1 && inner.x + inner.width <= outer.x + outer.width + 1 && inner.y + inner.height <= outer.y + outer.height + 1;
}

async function openAt(pane: Page, stage: number, course: string, centre: Point, scale = 6): Promise<void> {
  await enterStage(pane, stage);
  await pane.getByTestId("course-picker").selectOption(course);
  await pane.evaluate(([at, pointsPerMm]) => window.omstrEditorTesting!.setViewport(at, pointsPerMm), [centre, scale] as const);
  await drawn(pane);
}

async function setViewport(pane: Page, centre: Point, scale = 6): Promise<void> {
  await pane.evaluate(([at, pointsPerMm]) => window.omstrEditorTesting!.setViewport(at, pointsPerMm), [centre, scale] as const);
  await drawn(pane);
}

async function viewCentre(pane: Page): Promise<Point> {
  return (await pane.evaluate(() => window.omstrEditorTesting!.view())).centre;
}

const WHOLE_PIXEL_ROUNDING = 0.5;

test.describe("カードの置き場所", () => {
  test("TheCardKeepsClearOfItsSubjectAndTheDock", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "card-place-clear", syntheticEvent("置き場所の計画", COURSE_CONTROLS, TWO_COURSES));
    try {
      await openAt(pane, 2, "course-a", { x: 50, y: -15 });
      await clickMap(pane, CONTROL_31);
      const kept = sampled(await onPage(pane, [CONTROL_31, COURSE_CONTROLS[0].at, CONTROL_31, CONTROL_32]));
      const card = await cardBox(pane);
      expect(kept.filter((point) => holds(card, point))).toEqual([]);
      expect(inside(await visibleBox(pane), card)).toBe(true);
      const anchor = (await onPage(pane, [CONTROL_31]))[0];
      const visible = await visibleBox(pane);
      expectAt(card, firstFree(swiftBesidePoint(anchor, card, visible), visible, kept));

      await clickMap(pane, { x: 60, y: -5 });
      expect((await mapState(pane)).card?.subject).toBe("leg");
      const legKept = sampled(await onPage(pane, [CONTROL_31, CONTROL_32, COURSE_CONTROLS[3].at]));
      const legCard = await cardBox(pane);
      expect(legKept.filter((point) => holds(legCard, point))).toEqual([]);
      expect(inside(await visibleBox(pane), legCard)).toBe(true);

      await clickMap(pane, { x: 20, y: -60 });
      const area = (await pane.getByTestId("map-area").boundingBox())!;
      const dock = (await pane.getByTestId("dock-area").boundingBox())!;
      const nearDock = { x: area.x + area.width / 2, y: dock.y - 20 };
      const view = await pane.evaluate(() => window.omstrEditorTesting!.view());
      const box = await pane.evaluate(() => window.omstrEditorTesting!.canvasBox());
      const centre = { x: CONTROL_31.x - (nearDock.x - box.left - view.cssWidth / 2) / 6, y: CONTROL_31.y + (nearDock.y - box.top - view.cssHeight / 2) / 6 };
      await setViewport(pane, centre);
      await clickMap(pane, CONTROL_31);
      const low = await cardBox(pane);
      expect(low.y + low.height).toBeLessThanOrEqual(dock.y + 1);
      expect(inside(await visibleBox(pane), low)).toBe(true);
      expect(sampled(await onPage(pane, [CONTROL_31, COURSE_CONTROLS[0].at, CONTROL_31, CONTROL_32])).filter((point) => holds(low, point))).toEqual([]);
    } finally {
      await projects.close();
    }
  });

  test("AnOpenSymbolGridKeepsTheCardOffTheDockAndScrollsToItsLastSymbol", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "card-place-grid", syntheticEvent("格子の計画", COURSE_CONTROLS, TWO_COURSES));
    try {
      await openAt(pane, 2, "course-a", { x: 50, y: -15 });
      await clickMap(pane, CONTROL_31);
      await pane.getByTestId("description-column-D").click();
      await expect(pane.getByTestId("description-grid")).toHaveAttribute("data-column", "D");
      const card = await cardBox(pane);
      expect(inside(await visibleBox(pane), card)).toBe(true);
      const scroller = pane.getByTestId("description-grid-scroll");
      await scroller.evaluate((element) => {
        element.scrollTop = element.scrollHeight;
      });
      const last = (await scroller.locator("[data-symbol]").last().boundingBox())!;
      expect(inside(card, last)).toBe(true);
    } finally {
      await projects.close();
    }
  });

  test("TheCardSitsAboveOrBelowWhenBothSidesWouldCoverALeg", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "card-place-line", lineProject());
    try {
      await openAt(pane, 2, "line", { x: 50, y: -40 });
      await clickMap(pane, { x: 50, y: -40 });
      const card = await cardBox(pane);
      const [point, start, finish] = await onPage(pane, [{ x: 50, y: -40 }, { x: -10, y: -40 }, { x: 110, y: -40 }]);
      expect(sampled([point, start, point, finish]).filter((each) => holds(card, each))).toEqual([]);
      expect(card.y >= point.y || card.y + card.height <= point.y).toBe(true);
      expect(inside(await visibleBox(pane), card)).toBe(true);
      expect(Math.abs(card.y - (point.y + CARD_GAP / 2))).toBeLessThanOrEqual(WHOLE_PIXEL_ROUNDING);
      const visible = await visibleBox(pane);
      expectAt(card, firstFree(swiftBesidePoint(point, card, visible), visible, sampled([point, start, point, finish])));
    } finally {
      await projects.close();
    }
  });

  test("TheCardMovesWhenThePannedMapBringsItsSubjectUnderIt", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "card-place-pan", syntheticEvent("置き場所の計画", COURSE_CONTROLS, TWO_COURSES));
    try {
      await openAt(pane, 2, "course-b", { x: 50, y: -15 });
      await clickMap(pane, CONTROL_31);
      expect((await mapState(pane)).card?.subject).toBe("poolControl");
      const before = await cardBox(pane);
      const anchorBefore = (await onPage(pane, [CONTROL_31]))[0];
      const centre = await viewCentre(pane);
      const across = (before.x + before.width / 2 - anchorBefore.x) / 6;
      const down = (before.y + before.height / 2 - anchorBefore.y) / 6;
      await setViewport(pane, { x: centre.x - across, y: centre.y + down });
      const after = await cardBox(pane);
      const anchorAfter = (await onPage(pane, [CONTROL_31]))[0];
      expect(holds(before, anchorAfter)).toBe(true);
      expect(holds(after, anchorAfter)).toBe(false);
      const followed = { x: before.x + anchorAfter.x - anchorBefore.x, y: before.y + anchorAfter.y - anchorBefore.y };
      expect(Math.abs(after.x - followed.x) + Math.abs(after.y - followed.y)).toBeGreaterThan(1);
      expect(inside(await visibleBox(pane), after)).toBe(true);
    } finally {
      await projects.close();
    }
  });

  test("DraggingTheCardMovesItTheSameWay", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "card-place-drag", syntheticEvent("置き場所の計画", COURSE_CONTROLS, TWO_COURSES));
    try {
      await openAt(pane, 2, "course-a", { x: 50, y: -15 });
      await clickMap(pane, CONTROL_31);
      const before = await cardBox(pane);
      const header = (await pane.getByTestId("card-title").boundingBox())!;
      const grip = { x: header.x + 10, y: header.y + header.height / 2 };
      await pane.mouse.move(grip.x, grip.y);
      await pane.mouse.down();
      await pane.mouse.move(grip.x + 30, grip.y + 20, { steps: 4 });
      const during = await cardBox(pane);
      expect(during.x - before.x).toBeCloseTo(30, 0);
      expect(during.y - before.y).toBeCloseTo(20, 0);
      await pane.mouse.move(grip.x + 60, grip.y + 40, { steps: 4 });
      await pane.mouse.up();
      const after = await cardBox(pane);
      expect(after.x - before.x).toBeCloseTo(60, 0);
      expect(after.y - before.y).toBeCloseTo(40, 0);
      expect((await mapState(pane)).card?.title).toBe("コントロール 31");

      const centre = await viewCentre(pane);
      await setViewport(pane, { x: centre.x - 2, y: centre.y });
      const panned = await cardBox(pane);
      expect(panned.x - after.x).toBeCloseTo(12, 0);
      expect(panned.y - after.y).toBeCloseTo(0, 0);
    } finally {
      await projects.close();
    }
  });
});
