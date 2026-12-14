import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { screensDir } from "./support/environment.ts";
import { chooseSlot, clickMap, drawn, launchWithProject, mapState, type Point } from "./support/mapPage.ts";
import { anchors, apartFromTheLastClick, BEND_AT, GRIP_VIEW, bendsOf, distance, distanceToPath, dragFrom, expectSelection, gripProject, handlesOf, hoverMap, LEG_MIDDLE, legPath, lengthOf, openGrips, storedProject, type Handle } from "./support/legGrips.ts";

const ONE_SCREEN_POINT_AT_GRIP_VIEW = 1 / GRIP_VIEW.pointsPerMm;

const FAR_BEND = { x: 150, y: -60 };
const FAR_CONTROLS = [
  { id: "control-s", code: "S1", kind: "start" as const, at: { x: -60, y: 0 } },
  { id: "control-31", code: "31", at: { x: 0, y: 0 } },
  { id: "control-32", code: "32", at: { x: 300, y: 0 } },
  { id: "control-f", code: "F1", kind: "finish" as const, at: { x: 360, y: 0 } },
];
const LEG = { from: "course-a-1", to: "course-a-2" };
const HANDLE_NOTE = "方向線（レッグ 31→32）: ドラッグで曲がり方を変えます。⌥ を押しながらだと反対側の方向線と切り離します";

async function smoothBend(pane: Page): Promise<void> {
  await chooseSlot(pane, "select");
  await clickMap(pane, BEND_AT);
  await apartFromTheLastClick(pane);
  await clickMap(pane, BEND_AT, { clickCount: 2 });
  await expectSelection(pane, { kind: "bend", ...LEG, index: 0 });
}

function handle(handles: Handle[], segment: number, end: "start" | "end"): Handle {
  const found = handles.find((each) => each.segment === segment && each.end === end);
  if (!found) throw new Error(`no handle ${segment} ${end} in ${JSON.stringify(handles)}`);
  return found;
}

function angleOf(from: Point, to: Point): number {
  return Math.atan2(to.y - from.y, to.x - from.x);
}

function expectNear(actual: Point, expected: Point, within: number, message?: string): void {
  expect(distance(actual, expected), `${message ?? ""} ${JSON.stringify(actual)} ≈ ${JSON.stringify(expected)}`).toBeLessThanOrEqual(within);
}

async function undoName(pane: Page): Promise<string | null> {
  return (await mapState(pane)).undo.name;
}

test.describe("取っ手", () => {
  test("ABendDoubleClickedTurnsSmoothAndShowsItsHandles", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "handles-smooth", gripProject({ bentLeg: true }));
    try {
      await openGrips(pane);
      expect(await handlesOf(pane)).toEqual([]);
      await smoothBend(pane);
      const handles = await handlesOf(pane);
      expect(handles).toHaveLength(2);
      const drawnHandles = await anchors(pane, "handle");
      expect(drawnHandles).toHaveLength(2);
      for (const each of handles) expect(drawnHandles.some((at) => distance(at, each.position) < 1e-6), JSON.stringify(each)).toBe(true);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-leg-handles-and-pluses.png`) });
      expect(await anchors(pane, "handle-line")).toHaveLength(0);
      expect((await pane.evaluate(() => window.omstrEditorTesting!.overlayKinds())).filter((kind) => kind === "handle-line")).toHaveLength(2);

      const second = handle(handles, 1, "start");
      await hoverMap(pane, second.position);
      expect((await mapState(pane)).status.lines.at(-1)).toBe(HANDLE_NOTE);
      expect(await anchors(pane, "hover")).toEqual([second.position]);

      await apartFromTheLastClick(pane);
      await clickMap(pane, BEND_AT, { clickCount: 2 });
      expect(await handlesOf(pane)).toEqual([]);
      expect(await anchors(pane, "handle")).toEqual([]);
    } finally {
      await projects.close();
    }
  });

  test("DraggingAHandleTurnsTheOppositeOneUnlessOptionIsHeld", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "handles-option", gripProject({ bentLeg: true }));
    try {
      await openGrips(pane);
      await smoothBend(pane);
      const before = await handlesOf(pane);
      const opposite = handle(before, 0, "end");
      const start = handle(before, 1, "start").position;
      await dragFrom(pane, start, { x: start.x, y: start.y - 6 });
      await expectSelection(pane, { kind: "handle", ...LEG, segment: 1, end: "start" });
      const turned = await handlesOf(pane);
      const moved = handle(turned, 1, "start");
      const turnedOpposite = handle(turned, 0, "end");
      expect(distance(turnedOpposite.position, opposite.position)).toBeGreaterThan(0.5);
      expect(Math.abs(Math.cos(angleOf(BEND_AT, moved.position) - angleOf(BEND_AT, turnedOpposite.position)) + 1)).toBeLessThan(1e-6);
      expect(distance(turnedOpposite.position, BEND_AT)).toBeCloseTo(distance(opposite.position, BEND_AT), 6);

      await dragFrom(pane, moved.position, { x: moved.position.x + 4, y: moved.position.y + 8 }, ["Alt"]);
      const held = await handlesOf(pane);
      expect(handle(held, 0, "end").position).toEqual(turnedOpposite.position);
      expectNear(handle(held, 1, "start").position, { x: moved.position.x + 4, y: moved.position.y + 8 }, 0.05);
    } finally {
      await projects.close();
    }
  });

  test("DeletingASelectedHandlePullsItBackAndKeepsTheLegSelected", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "handles-delete", gripProject({ bentLeg: true }));
    try {
      await openGrips(pane);
      await smoothBend(pane);
      await clickMap(pane, handle(await handlesOf(pane), 1, "start").position);
      await expectSelection(pane, { kind: "handle", segment: 1, end: "start" });
      await pane.keyboard.press("Backspace");
      await drawn(pane);
      expect((await handlesOf(pane)).map((each) => each.end)).toEqual(["end"]);
      await expectSelection(pane, { kind: "leg", ...LEG });
      await pane.keyboard.press("ControlOrMeta+z");
      await drawn(pane);
      expect(await handlesOf(pane)).toHaveLength(2);
    } finally {
      await projects.close();
    }
  });

  test("TheCurveToolAlsoReshapesThroughHandles", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "handles-curve", gripProject({ bentLeg: true }));
    try {
      await openGrips(pane);
      await smoothBend(pane);
      await chooseSlot(pane, "curve");
      const start = handle(await handlesOf(pane), 0, "end").position;
      const target = { x: start.x - 3, y: start.y - 5 };
      await dragFrom(pane, start, target);
      expectNear(handle(await handlesOf(pane), 0, "end").position, target, 0.05);
    } finally {
      await projects.close();
    }
  });
});

test.describe("＋", () => {
  test("APlusSitsOnEverySegmentOfTheSelectedLeg", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "plus-segments", gripProject({ bentLeg: true }));
    try {
      await openGrips(pane);
      await chooseSlot(pane, "select");
      await clickMap(pane, { x: 47.5, y: -25 });
      await expectSelection(pane, { kind: "leg", ...LEG });
      const path = await legPath(pane);
      const pluses = await anchors(pane, "plus");
      expect(pluses).toHaveLength(2);
      for (const plus of pluses) expect(distanceToPath(plus, path)).toBeLessThan(0.05);
      expect(pluses[0].x).toBeLessThan(BEND_AT.x);
      expect(pluses[1].x).toBeGreaterThan(BEND_AT.x);
      await clickMap(pane, BEND_AT);
      await expectSelection(pane, { kind: "bend", index: 0 });
      expect(await anchors(pane, "plus")).toHaveLength(2);
      await chooseSlot(pane, "curve");
      expect(await anchors(pane, "plus")).toHaveLength(2);
      for (const slot of ["gap", "markedRoute"]) {
        await chooseSlot(pane, slot);
        expect(await anchors(pane, "plus"), slot).toEqual([]);
        expect(await anchors(pane, "bend"), slot).toEqual([]);
      }
    } finally {
      await projects.close();
    }
  });

  test("ClickingADrawnPlusInsertsABendAndADoubleClickDoesNotTurnItSmooth", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "plus-click", gripProject());
    try {
      await openGrips(pane);
      await chooseSlot(pane, "select");
      await clickMap(pane, LEG_MIDDLE);
      const [plus] = await anchors(pane, "plus");
      expectNear(plus, LEG_MIDDLE, 0.05, "the drawn plus");
      const before = lengthOf(await legPath(pane));
      await clickMap(pane, plus);
      const bends = await bendsOf(pane);
      expect(bends).toHaveLength(1);
      expectNear(bends[0], plus, 0.05, "the new bend");
      expect(lengthOf(await legPath(pane))).toBeCloseTo(before, 2);
      await expectSelection(pane, { kind: "bend", ...LEG, index: 0 });
      expect((await mapState(pane)).card).toBeNull();
      expect(await undoName(pane)).toBe("曲げ点を足す");
      await pane.keyboard.press("ControlOrMeta+z");
      await drawn(pane);
      expect(await bendsOf(pane)).toEqual([]);
      await pane.keyboard.press("Escape");
      await clickMap(pane, { x: 46, y: -20 });
      await expectSelection(pane, { kind: "leg", ...LEG });
      expect(await anchors(pane, "plus")).toEqual([plus]);
      await apartFromTheLastClick(pane);
      await clickMap(pane, plus, { clickCount: 2 });
      expect(await bendsOf(pane)).toHaveLength(1);
      expect(await handlesOf(pane), "the double-click that inserted the bend").toEqual([]);
      await apartFromTheLastClick(pane);
      await clickMap(pane, plus, { clickCount: 2 });
      expect(await handlesOf(pane), "a later double-click on the bend").toHaveLength(2);
    } finally {
      await projects.close();
    }
  });

  test("DraggingADrawnPlusAddsABendWithTheSelectAndTheCurveTools", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "plus-drag", gripProject());
    try {
      await openGrips(pane);
      for (const slot of ["select", "curve"]) {
        await chooseSlot(pane, slot);
        await pane.keyboard.press("Escape");
        await chooseSlot(pane, slot);
        await clickMap(pane, LEG_MIDDLE);
        await expectSelection(pane, { kind: "leg", ...LEG }, slot);
        const [plus] = await anchors(pane, "plus");
        const target = { x: plus.x, y: plus.y - 8 };
        await dragFrom(pane, plus, target);
        const bends = await bendsOf(pane);
        expect(bends, slot).toHaveLength(1);
        expectNear(bends[0], target, 0.05, slot);
        expect(await undoName(pane), slot).toBe("レッグを曲げる");
        await pane.keyboard.press("ControlOrMeta+z");
        await drawn(pane);
        expect(await bendsOf(pane), slot).toEqual([]);
      }
    } finally {
      await projects.close();
    }
  });

  test("BendsOfAnUnselectedLegAreHiddenAndAClickThereSelectsTheLeg", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "plus-hidden", gripProject({ bentLeg: true }));
    try {
      await openGrips(pane);
      await chooseSlot(pane, "select");
      expect(await anchors(pane, "bend")).toEqual([]);
      expect(await anchors(pane, "plus")).toEqual([]);
      await clickMap(pane, BEND_AT);
      await expectSelection(pane, { kind: "leg", ...LEG });
      expect(await anchors(pane, "bend")).toEqual([BEND_AT]);
    } finally {
      await projects.close();
    }
  });

  test("AZoomedOutLegStillShowsAPlus", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "plus-zoomed", gripProject());
    try {
      await openGrips(pane);
      await chooseSlot(pane, "select");
      await clickMap(pane, LEG_MIDDLE);
      await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 50, y: -30 }, 0.6));
      const pluses = await anchors(pane, "plus");
      expect(pluses).toHaveLength(1);
      await clickMap(pane, pluses[0]);
      expect(await bendsOf(pane)).toHaveLength(1);
    } finally {
      await projects.close();
    }
  });

  test("AddBendHereOnAZoomedOutLegKeepsItsShape", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "plus-menu-zoomed", gripProject({ controls: FAR_CONTROLS, legs: [{ from: "control-31", to: "control-32", gaps: [], shape: [{ bend: FAR_BEND }, {}] }] }));
    try {
      await openGrips(pane, 2, { centre: FAR_BEND, pointsPerMm: 6 });
      await chooseSlot(pane, "select");
      await clickMap(pane, FAR_BEND);
      await pane.evaluate((centre) => window.omstrEditorTesting!.setViewport(centre, 0.6), FAR_BEND);
      await drawn(pane);
      const path = await legPath(pane);
      const onPath = path[Math.round(path.length * 0.2)];
      await clickMap(pane, onPath, { button: "right" });
      await pane.getByRole("menuitem", { name: "ここに曲げ点を足す" }).click();
      await drawn(pane);
      expect(await bendsOf(pane)).toHaveLength(2);
      expect(await undoName(pane)).toBe("曲げ点を足す");
      const after = await legPath(pane);
      for (let step = 0; step <= 20; step += 1) expect(distanceToPath(path[Math.round(((path.length - 1) * step) / 20)], after)).toBeLessThanOrEqual(0.01);
    } finally {
      await projects.close();
    }
  });
});

test.describe("曲線の道具", () => {
  test("TheCurveToolBendsALegWhereItIsGrabbed", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "curve-bend", gripProject({ bentLeg: true }));
    try {
      await openGrips(pane);
      await chooseSlot(pane, "curve");
      await dragFrom(pane, { x: 62.5, y: -25 }, { x: 66, y: -32 });
      const bends = await bendsOf(pane);
      expect(bends).toHaveLength(2);
      expect(bends.some((bend) => distance(bend, { x: 66, y: -32 }) < ONE_SCREEN_POINT_AT_GRIP_VIEW)).toBe(true);
      expect(bends.some((bend) => distance(bend, BEND_AT) < 0.05)).toBe(true);
      expect(await undoName(pane)).toBe("レッグを曲げる");
    } finally {
      await projects.close();
    }
  });

  test("OptionDraggingAControlWithTheCurveToolDuplicatesIt", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "curve-duplicate", gripProject());
    try {
      await openGrips(pane);
      const count = (await storedProject(pane)).event.controls.length;
      await chooseSlot(pane, "curve");
      await dragFrom(pane, { x: 40, y: -20 }, { x: 40, y: -40 }, ["Alt"]);
      const controls = (await storedProject(pane)).event.controls;
      expect(controls).toHaveLength(count + 1);
      expect(controls.find((control) => control.id === "control-31")?.position).toEqual({ x: 40, y: -20 });
    } finally {
      await projects.close();
    }
  });
});
