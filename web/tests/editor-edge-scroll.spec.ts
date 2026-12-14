import { expect, test, type Page } from "@playwright/test";
import { EDGE_MAX_STEP, edgeStep } from "../src/editor/edgeScroll.ts";
import { canvasBox, chooseSlot, clickMap, drawn, launchWithProject, mapState, mapView, pageOf, type Point } from "./support/mapPage.ts";
import { apartFromTheLastClick, BEND_AT, gripProject, openGrips } from "./support/legGrips.ts";

const MAP_INSET = 12;
const SWIFT_EDGE_MARGIN = 24;
const HELD_MS = 400;
const CONTROL_31 = { x: 40, y: -20 };

type Edges = { left: number; right: number; top: number; bottom: number; canvasLeft: number; canvasTop: number };

async function edgesOf(pane: Page): Promise<Edges> {
  const box = await canvasBox(pane);
  const hint = (await pane.getByTestId("map-hint").boundingBox())!;
  const dock = (await pane.getByTestId("dock-area").boundingBox())!;
  return {
    left: box.left + MAP_INSET,
    right: box.left + box.width - MAP_INSET,
    top: hint.y + hint.height,
    bottom: dock.y,
    canvasLeft: box.left,
    canvasTop: box.top,
  };
}

async function centre(pane: Page): Promise<Point> {
  return (await mapView(pane)).centre;
}

async function traceDots(pane: Page): Promise<number> {
  await drawn(pane);
  return (await pane.evaluate(() => window.omstrEditorTesting!.overlayKinds())).filter((kind) => kind === "trace-dot").length;
}

async function pressAndHold(pane: Page, from: Point, through: Point[], at?: Point): Promise<void> {
  const start = await pageOf(pane, from);
  await pane.mouse.move(start.x, start.y);
  await pane.mouse.down();
  for (const point of through) {
    const next = await pageOf(pane, point);
    await pane.mouse.move(next.x, next.y, { steps: 4 });
  }
  if (at) await pane.mouse.move(at.x, at.y, { steps: 8 });
  await drawn(pane);
}

async function stillWhileHeld(pane: Page): Promise<boolean> {
  const before = await centre(pane);
  await pane.waitForTimeout(HELD_MS);
  await drawn(pane);
  const after = await centre(pane);
  return before.x === after.x && before.y === after.y;
}

const middleX = (edges: Edges) => (edges.left + edges.right) / 2;
const middleY = (edges: Edges) => (edges.top + edges.bottom) / 2;

async function traceTo(pane: Page, at: (edges: Edges) => Point): Promise<void> {
  await pressAndHold(pane, CONTROL_31, [{ x: 45, y: -22 }]);
  expect((await mapState(pane)).tracing, "the press became a trace").toBe(true);
  const target = at(await edgesOf(pane));
  await pane.mouse.move(target.x, target.y, { steps: 8 });
  await drawn(pane);
}

async function release(pane: Page): Promise<void> {
  await pane.mouse.up();
  await drawn(pane);
}

test.describe("端での送り", () => {
  test("TracingNearTheEdgeOfTheVisibleMapScrollsTheMap", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "edge-trace", gripProject());
    try {
      await openGrips(pane);
      await chooseSlot(pane, "curve");
      await traceTo(pane, (edges) => ({ x: edges.right - 4, y: middleY(edges) }));
      const before = await centre(pane);
      const dots = await traceDots(pane);
      await pane.waitForTimeout(HELD_MS);
      await drawn(pane);
      const after = await centre(pane);
      expect(after.x).toBeGreaterThan(before.x);
      expect(after.y).toBeCloseTo(before.y, 6);
      expect(await traceDots(pane), "the trace went on under the pointer").toBeGreaterThan(dots);
      await release(pane);
      expect((await mapState(pane)).tracing).toBe(false);
    } finally {
      await projects.close();
    }
  });

  test("EdgeScrollingStartsWithin24PointsOfTheVisibleEdge", async ({ playwright, browserName }) => {
    const visible = { x: 0, y: 100, width: 400, height: 300 };
    expect(edgeStep({ x: 200, y: 250 }, visible)).toEqual({ x: 0, y: 0 });
    expect(edgeStep({ x: 25, y: 250 }, visible)).toEqual({ x: 0, y: 0 });
    expect(edgeStep({ x: 23, y: 250 }, visible).x).toBeLessThan(0);
    expect(edgeStep({ x: 390, y: 390 }, visible).y).toBeGreaterThan(0);
    expect(edgeStep({ x: -50, y: 250 }, visible).x).toBe(-EDGE_MAX_STEP);

    const { window: projects, pane } = await launchWithProject(playwright, browserName, "edge-margins", gripProject());
    try {
      await openGrips(pane);
      await chooseSlot(pane, "curve");
      await expect(pane.getByTestId("dock-legend")).toBeVisible();
      const cases: { name: string; at: (edges: Edges) => Point; scrolls: boolean }[] = [
        { name: "below the hint, outside the margin", at: (edges) => ({ x: middleX(edges), y: edges.top + SWIFT_EDGE_MARGIN + 2 }), scrolls: false },
        { name: "below the hint, inside the margin", at: (edges) => ({ x: middleX(edges), y: edges.top + SWIFT_EDGE_MARGIN - 2 }), scrolls: true },
        { name: "above the dock and its legend, outside the margin", at: (edges) => ({ x: middleX(edges), y: edges.bottom - SWIFT_EDGE_MARGIN - 2 }), scrolls: false },
        { name: "above the dock and its legend, inside the margin", at: (edges) => ({ x: middleX(edges), y: edges.bottom - SWIFT_EDGE_MARGIN + 2 }), scrolls: true },
        { name: "36 px in from the canvas's left side, outside", at: (edges) => ({ x: edges.canvasLeft + MAP_INSET + SWIFT_EDGE_MARGIN + 2, y: middleY(edges) }), scrolls: false },
        { name: "36 px in from the canvas's left side, inside", at: (edges) => ({ x: edges.canvasLeft + MAP_INSET + SWIFT_EDGE_MARGIN - 2, y: middleY(edges) }), scrolls: true },
        { name: "36 px in from the canvas's right side, outside", at: (edges) => ({ x: edges.right - SWIFT_EDGE_MARGIN - 2, y: middleY(edges) }), scrolls: false },
        { name: "36 px in from the canvas's right side, inside", at: (edges) => ({ x: edges.right - SWIFT_EDGE_MARGIN + 2, y: middleY(edges) }), scrolls: true },
      ];
      for (const each of cases) {
        await traceTo(pane, each.at);
        expect(!(await stillWhileHeld(pane)), each.name).toBe(each.scrolls);
        await pane.keyboard.press("Escape");
        await release(pane);
        await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 50, y: -30 }, 6));
        await drawn(pane);
      }

      const before = await centre(pane);
      await traceTo(pane, (edges) => ({ x: middleX(edges), y: edges.top + 4 }));
      await pane.waitForTimeout(HELD_MS);
      await drawn(pane);
      expect((await centre(pane)).y, "the map's upper side comes into view").toBeGreaterThan(before.y);
      await release(pane);
    } finally {
      await projects.close();
    }
  });

  test("OnlyATraceScrollsAtTheEdgeAndReleaseOrEscapeStopsIt", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "edge-only-trace", gripProject({ bentLeg: true }));
    try {
      await openGrips(pane);
      const edges = await edgesOf(pane);
      const edge = { x: edges.right - 4, y: (edges.top + edges.bottom) / 2 };

      await chooseSlot(pane, "select");
      await pressAndHold(pane, CONTROL_31, [], edge);
      expect(await stillWhileHeld(pane), "dragging a control").toBe(true);
      await release(pane);
      await pane.keyboard.press("ControlOrMeta+z");
      await drawn(pane);

      await clickMap(pane, BEND_AT);
      await apartFromTheLastClick(pane);
      await pressAndHold(pane, BEND_AT, [], edge);
      expect((await mapState(pane)).selection?.kind, "dragging a bend").toBe("bend");
      expect(await stillWhileHeld(pane), "dragging a bend").toBe(true);
      await release(pane);
      await pane.keyboard.press("ControlOrMeta+z");
      await drawn(pane);

      await pressAndHold(pane, { x: 10, y: -50 }, [], edge);
      expect(await stillWhileHeld(pane), "dragging the map").toBe(true);
      await release(pane);
      await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 50, y: -30 }, 6));
      await drawn(pane);

      await chooseSlot(pane, "curve");
      await traceTo(pane, () => edge);
      expect(await stillWhileHeld(pane), "tracing at the edge").toBe(false);
      await release(pane);
      expect(await stillWhileHeld(pane), "after the release").toBe(true);

      await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 50, y: -30 }, 6));
      await drawn(pane);
      await traceTo(pane, () => edge);
      await pane.keyboard.press("Escape");
      await drawn(pane);
      expect((await mapState(pane)).tracing).toBe(false);
      expect(await stillWhileHeld(pane), "after Escape while still held").toBe(true);
      await release(pane);
    } finally {
      await projects.close();
    }
  });
});
