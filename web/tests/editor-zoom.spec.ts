import { expect, test, type Page } from "@playwright/test";
import { canvasBox, drawn, enterStage, launchWithProject, mapView, pageOf, screenOf, type Point, type View } from "./support/mapPage.ts";

const ACTUAL_SIZE = 72 / 25.4;
const UPPER_SCALE = 181.41732283464566;
const LOWER_SCALE = 0.14173228346456693;
const CONTROL_31 = { x: 40, y: -10 };

function mapAtScreen(view: View, screen: Point): Point {
  return { x: view.centre.x + (screen.x - view.cssWidth / 2) / view.pointsPerMm, y: view.centre.y - (screen.y - view.cssHeight / 2) / view.pointsPerMm };
}

async function watchWheelDefaults(page: Page): Promise<void> {
  await page.evaluate(() => {
    const seen: boolean[] = [];
    (window as unknown as { wheelDefaults: boolean[] }).wheelDefaults = seen;
    window.addEventListener("wheel", (event) => seen.push(event.defaultPrevented), { passive: true });
  });
}

async function wheelDefaults(page: Page): Promise<boolean[]> {
  return page.evaluate(() => (window as unknown as { wheelDefaults: boolean[] }).wheelDefaults);
}

async function wheelAt(page: Page, screen: Point, delta: Point, modifier?: "Meta" | "Control" | "Alt"): Promise<void> {
  const box = await canvasBox(page);
  await page.mouse.move(box.left + screen.x, box.top + screen.y);
  if (modifier) await page.keyboard.down(modifier);
  await page.mouse.wheel(delta.x, delta.y);
  if (modifier) await page.keyboard.up(modifier);
  await drawn(page);
}

async function viewportScale(page: Page): Promise<number> {
  return page.evaluate(() => window.visualViewport?.scale ?? 1);
}

test.describe("拡大と移動", () => {
  test("TheWheelPansAndModifiedWheelsZoomAroundThePointer", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "zoom-wheel");
    try {
      await watchWheelDefaults(pane);
      const start = await mapView(pane);
      await wheelAt(pane, { x: start.cssWidth / 2, y: start.cssHeight / 2 }, { x: 0, y: 120 });
      await expect.poll(async () => (await mapView(pane)).centre.y).toBeCloseTo(start.centre.y - 120 / start.pointsPerMm, 6);
      const panned = await mapView(pane);
      expect(panned.pointsPerMm).toBe(start.pointsPerMm);
      expect(panned.centre.x).toBeCloseTo(start.centre.x, 6);

      for (const modifier of ["Meta", "Control"] as const) {
        const before = await mapView(pane);
        const pointer = { x: before.cssWidth * 0.3, y: before.cssHeight * 0.7 };
        const anchor = mapAtScreen(before, pointer);
        await wheelAt(pane, pointer, { x: 0, y: -40 }, modifier);
        await expect.poll(async () => (await mapView(pane)).pointsPerMm).toBeGreaterThan(before.pointsPerMm);
        const after = await mapView(pane);
        const moved = screenOf(after, anchor);
        expect(Math.abs(moved.x - pointer.x)).toBeLessThanOrEqual(1);
        expect(Math.abs(moved.y - pointer.y)).toBeLessThanOrEqual(1);
      }

      const beforeOut = await mapView(pane);
      await wheelAt(pane, { x: beforeOut.cssWidth / 2, y: beforeOut.cssHeight / 2 }, { x: 0, y: 40 }, "Control");
      await expect.poll(async () => (await mapView(pane)).pointsPerMm).toBeLessThan(beforeOut.pointsPerMm);

      expect(await viewportScale(pane)).toBe(1);
      const defaults = await wheelDefaults(pane);
      expect(defaults.length).toBeGreaterThanOrEqual(4);
      expect(defaults.every(Boolean)).toBe(true);
    } finally {
      await projects.close();
    }
  });

  test("APinchZoomsAroundThePointer", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "zoom-pinch");
    try {
      const before = await mapView(pane);
      const pointer = { x: before.cssWidth * 0.7, y: before.cssHeight * 0.4 };
      const anchor = mapAtScreen(before, pointer);
      const box = await canvasBox(pane);
      const prevented = await pane.evaluate(({ x, y }) => {
        const canvas = document.querySelector<HTMLCanvasElement>("[data-testid=map-canvas]")!;
        const gesture = (type: string, scale: number) => {
          const event = new Event(type, { bubbles: true, cancelable: true });
          Object.defineProperties(event, { scale: { value: scale }, clientX: { value: x }, clientY: { value: y } });
          canvas.dispatchEvent(event);
          return event.defaultPrevented;
        };
        return [gesture("gesturestart", 1), gesture("gesturechange", 1.5), gesture("gesturechange", 2)];
      }, { x: box.left + pointer.x, y: box.top + pointer.y });
      expect(prevented).toEqual([true, true, true]);
      await drawn(pane);
      const after = await mapView(pane);
      expect(after.pointsPerMm).toBeCloseTo(before.pointsPerMm * 2, 6);
      const moved = screenOf(after, anchor);
      expect(Math.abs(moved.x - pointer.x)).toBeLessThanOrEqual(1);
      expect(Math.abs(moved.y - pointer.y)).toBeLessThanOrEqual(1);
      expect(await viewportScale(pane)).toBe(1);
    } finally {
      await projects.close();
    }
  });

  test("TheScaleStopsAtSwiftsLimits", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "zoom-limits");
    try {
      expect(ACTUAL_SIZE * 64).toBeCloseTo(UPPER_SCALE, 10);
      expect(ACTUAL_SIZE * 0.05).toBeCloseTo(LOWER_SCALE, 10);
      const middle = await mapView(pane);
      const centre = { x: middle.cssWidth / 2, y: middle.cssHeight / 2 };
      for (let step = 0; step < 30; step += 1) await wheelAt(pane, centre, { x: 0, y: -400 }, "Meta");
      expect((await mapView(pane)).pointsPerMm).toBeCloseTo(UPPER_SCALE, 9);
      for (let step = 0; step < 60; step += 1) await wheelAt(pane, centre, { x: 0, y: 400 }, "Meta");
      expect((await mapView(pane)).pointsPerMm).toBeCloseTo(LOWER_SCALE, 9);
    } finally {
      await projects.close();
    }
  });

  test("FittingKeepsTheMapClearOfTheDockAndTheHint", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "zoom-fit");
    try {
      await enterStage(pane, 2);
      const check = async () => {
        const view = await mapView(pane);
        const box = await canvasBox(pane);
        const [minX, minY, maxX, maxY] = await pane.evaluate(() => window.omstrEditorTesting!.fitRect());
        const lowerLeft = screenOf(view, { x: minX, y: minY });
        const upperRight = screenOf(view, { x: maxX, y: maxY });
        const dock = (await pane.getByTestId("dock-area").boundingBox())!;
        const hint = (await pane.getByTestId("map-hint").boundingBox())!;
        expect(lowerLeft.y).toBeLessThanOrEqual(dock.y - box.top);
        expect(upperRight.y).toBeGreaterThanOrEqual(hint.y + hint.height - box.top);
        expect(upperRight.x - lowerLeft.x).toBeGreaterThan(view.cssWidth * 0.5);
      };
      await check();
      await pane.getByTestId("map-canvas").focus();
      await wheelAt(pane, { x: 50, y: 50 }, { x: 0, y: -300 }, "Meta");
      await pane.keyboard.press("9");
      await drawn(pane);
      await check();
    } finally {
      await projects.close();
    }
  });

  test("TheMapPansPastItsEdges", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "zoom-past-edges");
    try {
      const start = await mapView(pane);
      const centre = { x: start.cssWidth / 2, y: start.cssHeight / 2 };
      for (let step = 0; step < 4; step += 1) await wheelAt(pane, centre, { x: 0, y: 2000 });
      const expected = start.centre.y - 8000 / start.pointsPerMm;
      await expect.poll(async () => (await mapView(pane)).centre.y).toBeCloseTo(expected, 6);
      const [, minY] = await pane.evaluate(() => window.omstrEditorTesting!.fitRect());
      expect(expected).toBeLessThan(minY - start.cssHeight / start.pointsPerMm);
    } finally {
      await projects.close();
    }
  });

  test("DraggingToTheEdgeDoesNotScroll", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "zoom-edge-drag");
    try {
      await enterStage(pane, 2);
      const before = await mapView(pane);
      const box = await canvasBox(pane);
      const start = await pageOf(pane, CONTROL_31);
      await pane.mouse.move(start.x, start.y);
      await pane.mouse.down();
      await pane.mouse.move(box.left + box.width - 2, start.y, { steps: 10 });
      await pane.waitForTimeout(1000);
      await pane.mouse.move(box.left + box.width - 3, start.y);
      await pane.waitForTimeout(200);
      const held = await mapView(pane);
      await pane.mouse.up();
      await drawn(pane);
      expect(held.centre).toEqual(before.centre);
      expect(held.pointsPerMm).toBe(before.pointsPerMm);
      expect((await pane.evaluate(() => window.omstrEditorTesting!.state())).undo.count).toBe(1);
    } finally {
      await projects.close();
    }
  });
});
