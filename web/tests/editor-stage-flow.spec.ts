import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { screensDir } from "./support/environment.ts";
import { chooseSlot, clickMap, committedProject, controlIds, controlPosition, dragMap, drawn, enterStage, launchWithProject, mapState, openInEditor, projectWithSheets, waitSaved } from "./support/mapPage.ts";

const NEW_PLACE = { x: 60, y: 10 };
const MOVED_PLACE = { x: 66, y: 14 };

function courseAControls(projectJson: string): string[] {
  const course = (JSON.parse(projectJson) as { event: { courses: { id: string; elements: { control?: { controlID: string } }[] }[] } }).event.courses.find((entry) => entry.id === "course-a")!;
  return course.elements.flatMap((element) => (element.control ? [element.control.controlID] : []));
}

async function showView(page: Page): Promise<void> {
  await page.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 50, y: -10 }, 6));
  await drawn(page);
}

test.describe("段の流れ", () => {
  test("OpensPlacesDragsTakesOutUndoesChangesStageShowsPaperAndReopens", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "stage-flow", projectWithSheets());
    const shot = (step: string) => pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-stage-flow-${step}.png`) });
    try {
      await showView(pane);
      await shot("1-opened");

      await enterStage(pane, 2);
      await chooseSlot(pane, "control");
      const before = await committedProject(pane);
      await clickMap(pane, NEW_PLACE);
      const placed = controlIds(await committedProject(pane)).filter((id) => !controlIds(before).includes(id));
      expect(placed).toHaveLength(1);
      const id = placed[0];
      expect(courseAControls(await committedProject(pane))).toContain(id);
      const placedAt = controlPosition(await committedProject(pane), id);
      await shot("2-placed");

      await chooseSlot(pane, "select");
      await dragMap(pane, NEW_PLACE, MOVED_PLACE);
      const moved = controlPosition(await committedProject(pane), id);
      expect(Math.abs(moved.x - (placedAt.x + MOVED_PLACE.x - NEW_PLACE.x))).toBeLessThan(0.25);
      expect(Math.abs(moved.y - (placedAt.y + MOVED_PLACE.y - NEW_PLACE.y))).toBeLessThan(0.25);
      await shot("3-dragged");

      await clickMap(pane, MOVED_PLACE, { button: "right" });
      const takeOut = pane.getByTestId("map-menu-item").filter({ has: pane.locator(".label", { hasText: /^このコースから外す$/ }) });
      await takeOut.click();
      await drawn(pane);
      expect(courseAControls(await committedProject(pane))).not.toContain(id);
      await shot("4-taken-out");

      await pane.getByTestId("map-canvas").focus();
      await pane.keyboard.press("ControlOrMeta+z");
      await drawn(pane);
      expect(courseAControls(await committedProject(pane))).toContain(id);
      await shot("5-undone");

      await enterStage(pane, 3);
      expect((await mapState(pane)).stage).toBe(3);
      await shot("6-stage-3");

      await enterStage(pane, 4);
      await pane.getByTestId("show-paper").click();
      await drawn(pane);
      expect((await mapState(pane)).paper).toBe(true);
      await shot("7-paper");

      await pane.getByTestId("show-map").click();
      await drawn(pane);
      await enterStage(pane, 3);
      await waitSaved(pane);
      const saved = await committedProject(pane);
      await pane.getByTestId("back-to-list").click();
      await pane.waitForURL(/\/projects/);
      await expect(pane.locator("body")).toHaveAttribute("data-ready", "true");
      await openInEditor(pane, 0);
      const reopened = await mapState(pane);
      expect({ stage: reopened.stage, course: reopened.course }).toEqual({ stage: 3, course: "course-a" });
      expect(await committedProject(pane)).toBe(saved);
      await showView(pane);
      await shot("8-reopened");
    } finally {
      await projects.close();
    }
  });
});
