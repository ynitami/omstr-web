import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { screensDir } from "./support/environment.ts";
import { committedProject, drawn, launchWithProject } from "./support/mapPage.ts";
import { openPrintAreaPage, printAreaProject, storedCourse, undoCount } from "./support/printArea.ts";

const PLACED = { topLeft: { x: -40, y: 20 }, cellSize: 6 };

async function placement(pane: Page, course = "a") {
  return storedCourse(await committedProject(pane), course).descriptionPlacement;
}

async function pressKeys(pane: Page, keys: string): Promise<void> {
  await pane.getByTestId("map-canvas").focus();
  await pane.keyboard.press(keys);
  await drawn(pane);
}

async function eventOf(pane: Page): Promise<unknown> {
  return (JSON.parse(await committedProject(pane)) as { event: unknown }).event;
}

test.describe("定義表のページ", () => {
  test("TheDescriptionTablePageSettingsChangeTheEventAndUndoInOneStep", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "description-table", printAreaProject({ a: { description: PLACED } }));
    try {
      await openPrintAreaPage(pane);
      await expect(pane.getByTestId("description-summary")).toHaveText("地図に貼ってあります。欄の大きさを替えても左上の位置は動きません");
      await expect(pane.getByTestId("description-cell")).toHaveText("6.0 mm（5〜7）");
      const before = await eventOf(pane);
      await pane.getByTestId("description-cell-larger").click();
      await drawn(pane);
      expect(await placement(pane)).toEqual({ topLeft: PLACED.topLeft, cellSize: 6.5 });
      await expect(pane.getByTestId("description-cell")).toHaveText("6.5 mm（5〜7）");
      expect(await undoCount(pane)).toBe(1);
      await pressKeys(pane, "ControlOrMeta+z");
      expect(await eventOf(pane)).toEqual(before);
      await pressKeys(pane, "ControlOrMeta+Shift+z");
      expect((await placement(pane))?.cellSize).toBe(6.5);

      await pane.getByTestId("description-cell-larger").click();
      await drawn(pane);
      await expect(pane.getByTestId("description-cell-larger")).toBeDisabled();
      expect((await placement(pane))?.cellSize).toBe(7);
      for (const cell of [6.5, 6, 5.5, 5]) {
        await pane.getByTestId("description-cell-smaller").click();
        await drawn(pane);
        expect((await placement(pane))?.cellSize).toBe(cell);
      }
      await expect(pane.getByTestId("description-cell-smaller")).toBeDisabled();
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-description-table-page.png`) });

      const placed = await eventOf(pane);
      const count = await undoCount(pane);
      await pane.getByTestId("description-remove").click();
      await drawn(pane);
      expect(await placement(pane)).toBeUndefined();
      await expect(pane.getByTestId("description-summary")).toHaveText("地図に貼っていません");
      await expect(pane.getByTestId("description-cell")).toHaveCount(0);
      expect(await undoCount(pane)).toBe(count + 1);
      await pressKeys(pane, "ControlOrMeta+z");
      expect(await eventOf(pane)).toEqual(placed);

      await pane.getByTestId("course-picker").selectOption({ label: "紙 B" });
      await drawn(pane);
      await expect(pane.getByTestId("description-summary")).toHaveText("地図に貼っていません");
      await expect(pane.getByTestId("description-remove")).toHaveCount(0);
    } finally {
      await projects.close();
    }
  });
});
