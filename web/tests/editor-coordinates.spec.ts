import { expect, test, type Page } from "@playwright/test";
import { canvasBox, clickMap, drawn, mapState, mapView, enterStage, launchWithProject, type Point } from "./support/mapPage.ts";

const CONTROL_31 = { x: 40, y: -10 };

async function pickedCode(page: Page, point: Point): Promise<string | null> {
  const hit = await page.evaluate((at) => window.omstrEditorTesting!.hitTest(at), point);
  return hit.picked && "code" in hit.picked ? hit.picked.code : null;
}

async function reachOf(page: Page, centre: Point, code: string): Promise<number> {
  let inside = 0;
  let outside = 50;
  for (let step = 0; step < 40; step++) {
    const middle = (inside + outside) / 2;
    if ((await pickedCode(page, { x: centre.x + middle, y: centre.y })) === code) inside = middle;
    else outside = middle;
  }
  return inside;
}

test.describe("画面と地図の点", () => {
  test("APressAtAControlsScreenPointSelectsItAndTwoPixelsOutsideDoesNot", async ({ playwright, browserName }) => {
    const { window, pane } = await launchWithProject(playwright, browserName, "map-coordinates");
    try {
      await enterStage(pane, 2);
      const view = await mapView(pane);
      const ratio = await pane.evaluate(() => devicePixelRatio);
      expect(ratio).toBe(browserName === "webkit" ? 2 : 1);
      const reach = await reachOf(pane, CONTROL_31, "31");
      expect(reach).toBeGreaterThan(0);
      await clickMap(pane, { x: CONTROL_31.x + reach - 1 / view.pointsPerMm, y: CONTROL_31.y });
      const picked = (await mapState(pane)).selection;
      expect(picked && "code" in picked ? picked.code : null).toBe("31");
      await clickMap(pane, { x: 60, y: -35 });
      expect((await mapState(pane)).selection).toBeNull();
      await clickMap(pane, { x: CONTROL_31.x + reach + 2 / view.pointsPerMm, y: CONTROL_31.y });
      expect((await mapState(pane)).selection).toBeNull();
    } finally {
      await window.close();
    }
  });

  test("TheVisibleCanvasFollowsTheWindowAndKeepsTheCentre", async ({ playwright, browserName }) => {
    const { window, pane } = await launchWithProject(playwright, browserName, "map-canvas-size");
    try {
      const ratio = await pane.evaluate(() => devicePixelRatio);
      const before = await canvasBox(pane);
      expect(before.backingWidth).toBe(Math.round(before.width * ratio));
      expect(before.backingHeight).toBe(Math.round(before.height * ratio));
      const centre = (await mapView(pane)).centre;
      await pane.setViewportSize({ width: 900, height: 640 });
      await expect.poll(async () => (await canvasBox(pane)).width).toBeLessThan(before.width);
      await drawn(pane);
      const after = await canvasBox(pane);
      expect(after.backingWidth).toBe(Math.round(after.width * ratio));
      expect(after.backingHeight).toBe(Math.round(after.height * ratio));
      const view = await mapView(pane);
      expect(view.cssWidth).toBe(after.width);
      expect(view.centre.x).toBeCloseTo(centre.x, 9);
      expect(view.centre.y).toBeCloseTo(centre.y, 9);
    } finally {
      await window.close();
    }
  });
});
