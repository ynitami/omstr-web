import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { screensDir } from "./support/environment.ts";
import { clickMap, controlPosition, committedProject, drawn, dragMap, launchWithProject, mapState } from "./support/mapPage.ts";
import { areaAround, centreOf, choosePaper, drawnFrame, openPrintAreaPage, printAreaProject, sizeOf, storedArea, undoCount, useFrameTool, type Area } from "./support/printArea.ts";

const LANDSCAPE_A4 = areaAround({ x: 30, y: -30 }, 297, 210);

async function pressKeys(pane: Page, keys: string): Promise<void> {
  await pane.getByTestId("map-canvas").focus();
  await pane.keyboard.press(keys);
  await drawn(pane);
}

function expectArea(actual: Area | undefined, expected: Area, digits = 6): void {
  expect(actual).toBeDefined();
  for (const side of ["minX", "minY", "maxX", "maxY"] as const) expect(actual![side], side).toBeCloseTo(expected[side], digits);
}

test.describe("印刷範囲", () => {
  test("DraggingInsideMovesTheWholeFrameEvenOverTheCourse", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "print-area-inside", printAreaProject({ a: { printArea: LANDSCAPE_A4 } }));
    try {
      await openPrintAreaPage(pane);
      await useFrameTool(pane);
      const before = await committedProject(pane);
      const count = await undoCount(pane);
      await dragMap(pane, controlPosition(before, "41"), { x: 61, y: -29 });
      const moved = await storedArea(pane);
      expect(sizeOf(moved!)[0]).toBeCloseTo(297, 6);
      expect(sizeOf(moved!)[1]).toBeCloseTo(210, 6);
      expect(centreOf(moved!).x).toBeCloseTo(60, 0);
      expect(centreOf(moved!).y).toBeCloseTo(-50, 0);
      expectArea(await drawnFrame(pane), moved!);
      const after = await committedProject(pane);
      expect(controlPosition(after, "41")).toEqual(controlPosition(before, "41"));
      expect(await undoCount(pane)).toBe(count + 1);
      await pressKeys(pane, "ControlOrMeta+z");
      expect(await storedArea(pane)).toEqual(LANDSCAPE_A4);
      await pressKeys(pane, "ControlOrMeta+Shift+z");
      expect(await storedArea(pane)).toEqual(moved);
    } finally {
      await projects.close();
    }
  });

  test("ClickingInsideTheFrameSaysToDrag", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "print-area-click", printAreaProject({ a: { printArea: LANDSCAPE_A4 } }));
    try {
      await openPrintAreaPage(pane);
      await useFrameTool(pane);
      const count = await undoCount(pane);
      await clickMap(pane, { x: 100, y: -80 });
      await drawn(pane);
      expect((await mapState(pane)).pressNote).toBe("枠の中を引くと枠が動きます");
      expect(await storedArea(pane)).toEqual(LANDSCAPE_A4);
      expect(await undoCount(pane)).toBe(count);
    } finally {
      await projects.close();
    }
  });

  test("TheFirstFrameBecomesTheCoursesOwnOnlyWhenItIsMovedOrItsPaperIsChosen", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "print-area-first", printAreaProject());
    try {
      await openPrintAreaPage(pane);
      await expect(pane.getByTestId("print-area-title")).toHaveText("A4 縦・1:10000");
      await expect(pane.getByTestId("print-area-note")).toHaveText("まだ決めていない最初の枠です。枠を動かすか用紙を選ぶと決まります");
      await expect(pane.getByTestId("print-area-reset")).toBeDisabled();
      const first = await drawnFrame(pane);
      expect(sizeOf(first)[0]).toBeCloseTo(210, 6);
      expect(sizeOf(first)[1]).toBeCloseTo(297, 6);
      await pane.getByTestId("course-picker").selectOption({ label: "紙 B" });
      await drawn(pane);
      await pane.getByTestId("course-picker").selectOption({ label: "紙 A" });
      await drawn(pane);
      expect(await storedArea(pane, "a")).toBeUndefined();
      expect(await storedArea(pane, "b")).toBeUndefined();
      expect(await undoCount(pane)).toBe(0);

      await useFrameTool(pane);
      const centre = centreOf(first);
      await dragMap(pane, { x: centre.x + 15, y: centre.y + 10 }, { x: centre.x + 25, y: centre.y + 15 });
      const moved = await storedArea(pane, "a");
      expect(sizeOf(moved!)[0]).toBeCloseTo(210, 6);
      expect(sizeOf(moved!)[1]).toBeCloseTo(297, 6);
      expect(centreOf(moved!).x).toBeCloseTo(centre.x + 10, 0);
      expect(centreOf(moved!).y).toBeCloseTo(centre.y + 5, 0);
      await expect(pane.getByTestId("print-area-note")).toHaveCount(0);
      expect(await undoCount(pane)).toBe(1);

      await pane.getByTestId("course-picker").selectOption({ label: "紙 B" });
      await drawn(pane);
      const firstOfB = await drawnFrame(pane);
      await choosePaper(pane, "a5", "portrait");
      expectArea(await storedArea(pane, "b"), areaAround(centreOf(firstOfB), 148, 210));
      expect(await undoCount(pane)).toBe(2);
    } finally {
      await projects.close();
    }
  });

  test("OtherToolsDoNotMoveTheFrame", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "print-area-other-tools", printAreaProject({ a: { printArea: LANDSCAPE_A4 } }));
    try {
      await openPrintAreaPage(pane);
      expect((await mapState(pane)).tool.slot).not.toBe("printArea");
      await dragMap(pane, { x: 100, y: -80 }, { x: 130, y: -100 });
      expect(await storedArea(pane)).toEqual(LANDSCAPE_A4);
      expect(await undoCount(pane)).toBe(0);
      await useFrameTool(pane);
      await dragMap(pane, { x: 100, y: -80 }, { x: 130, y: -100 });
      expect(await storedArea(pane)).not.toEqual(LANDSCAPE_A4);
    } finally {
      await projects.close();
    }
  });

  test("ThePrintAreaPageChoosesThePaperAndGoesBackToTheFirstFrame", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "print-area-page", printAreaProject({ a: { printArea: LANDSCAPE_A4 } }));
    try {
      await openPrintAreaPage(pane);
      const centre = centreOf(LANDSCAPE_A4);
      await expect(pane.getByTestId("print-paper-size-a4")).toHaveAttribute("aria-pressed", "true");
      await expect(pane.getByTestId("print-paper-orientation-landscape")).toHaveAttribute("aria-pressed", "true");
      await expect(pane.getByTestId("print-area-title")).toHaveText("A4 横・1:10000");
      await expect(pane.getByTestId("print-area-note")).toHaveCount(0);
      await pane.getByTestId("print-paper-size-a3").click();
      await drawn(pane);
      expectArea(await storedArea(pane), areaAround(centre, 420, 297));
      await expect(pane.getByTestId("print-area-title")).toHaveText("A3 横・1:10000");
      expect(await undoCount(pane)).toBe(1);
      await pane.getByTestId("print-paper-orientation-portrait").click();
      await drawn(pane);
      expectArea(await storedArea(pane), areaAround(centre, 297, 420));
      await pane.getByTestId("print-paper-size-a5").click();
      await drawn(pane);
      expectArea(await storedArea(pane), areaAround(centre, 148, 210));
      expect(await undoCount(pane)).toBe(3);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-print-area-page.png`) });
      await pane.getByTestId("print-area-reset").click();
      await drawn(pane);
      expect(await storedArea(pane)).toBeUndefined();
      await expect(pane.getByTestId("print-area-note")).toHaveText("まだ決めていない最初の枠です。枠を動かすか用紙を選ぶと決まります");
      await expect(pane.getByTestId("print-area-reset")).toBeDisabled();
      await pressKeys(pane, "ControlOrMeta+z");
      expectArea(await storedArea(pane), areaAround(centre, 148, 210));
    } finally {
      await projects.close();
    }
  });

  test("ThePrintAreaFollowsTheTopBarCourse", async ({ playwright, browserName }) => {
    const other = areaAround({ x: 200, y: -100 }, 148, 210);
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "print-area-course", printAreaProject({ a: { printArea: LANDSCAPE_A4 }, b: { printArea: other } }));
    try {
      await openPrintAreaPage(pane);
      await expect(pane.getByTestId("print-area-title")).toHaveText("A4 横・1:10000");
      expectArea(await drawnFrame(pane), LANDSCAPE_A4);
      await pane.getByTestId("course-picker").selectOption({ label: "紙 B" });
      await drawn(pane);
      await expect(pane.getByTestId("print-area-title")).toHaveText("A5 縦・1:10000");
      expectArea(await drawnFrame(pane), other);
    } finally {
      await projects.close();
    }
  });
});
