import { expect, test, type Page } from "@playwright/test";
import { launchProjects } from "./support/projects.ts";
import { chooseSlot, clickMap, committedProject, drawn, enterStage, importProject, mapState, openInEditor, syntheticEvent } from "./support/mapPage.ts";

async function courseControlCount(page: Page): Promise<number> {
  const event = (JSON.parse(await committedProject(page)) as { event: { courses: { elements: { control?: unknown }[] }[] } }).event;
  return event.courses[0]?.elements.filter((element) => element.control).length ?? 0;
}

test.describe("自己診断の置き換え", () => {
  test("PlacesThroughTheWindowAndChangesStage", async ({ playwright, browserName }) => {
    const projects = await launchProjects(playwright, browserName, "self-test");
    try {
      await importProject(projects.page, "self-test", syntheticEvent("自己診断", [], []));
      const pane = await openInEditor(projects.page, 0);
      await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 50, y: -40 }, 6));
      await drawn(pane);
      await enterStage(pane, 2);
      await pane.getByTestId("add-course").click();
      await drawn(pane);
      await chooseSlot(pane, "control");
      await clickMap(pane, { x: 40, y: -20 });
      await clickMap(pane, { x: 70, y: -15 });
      expect(await courseControlCount(pane)).toBe(2);

      await clickMap(pane, { x: 40, y: -20 });
      const opened = await mapState(pane);
      expect(opened.selection?.kind).toBe("control");
      expect(await courseControlCount(pane)).toBe(2);
      await clickMap(pane, { x: 95, y: -65 });
      expect(await courseControlCount(pane)).toBe(2);
      await clickMap(pane, { x: 95, y: -65 });
      expect(await courseControlCount(pane)).toBe(3);

      await enterStage(pane, 3);
      const switched = await mapState(pane);
      expect(switched.stage).toBe(3);
      expect(switched.tool.slot).toBe("select");
      const before = await committedProject(pane);
      await clickMap(pane, { x: 40, y: -20 });
      expect(await committedProject(pane)).toBe(before);
      await enterStage(pane, 2);
      const returned = await mapState(pane);
      expect(returned.stage).toBe(2);
      expect(returned.tool.slot).toBe("control");
      expect(returned.selection).toBeNull();
    } finally {
      await projects.close();
    }
  });
});
