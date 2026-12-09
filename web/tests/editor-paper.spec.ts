import { expect, test } from "@playwright/test";
import { clickMap, committedProject, dragMap, drawn, mapState, enterStage, launchWithProject, projectWithSheets } from "./support/mapPage.ts";

test.describe("紙では地図に渡さない", () => {
  test("OnPaperTheMapPressesMenusAndKeysChangeNothing", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-paper-map", projectWithSheets());
    try {
      await enterStage(pane, 4);
      await pane.getByTestId("show-paper").click();
      await drawn(pane);
      expect((await mapState(pane)).paper).toBe(true);
      const before = await committedProject(pane);
      const state = await mapState(pane);
      const control = { x: 40, y: -10 };
      await clickMap(pane, control);
      await dragMap(pane, control, { x: 50, y: -20 });
      await clickMap(pane, control, { button: "right" });
      await expect(pane.getByTestId("map-menu")).toBeHidden();
      await pane.getByTestId("map-canvas").focus();
      for (const key of ["Delete", "Backspace", "Enter", "ArrowUp", "c"]) {
        await pane.keyboard.press(key);
        await drawn(pane);
      }
      expect(await committedProject(pane)).toBe(before);
      expect(await mapState(pane)).toEqual(state);
      for (const stage of [2, 4]) {
        await enterStage(pane, stage);
        const shown = await mapState(pane);
        await expect(pane.getByTestId("editor")).toHaveAttribute("data-paper", String(shown.paper));
        await expect(pane.getByTestId("show-paper")).toHaveAttribute("aria-pressed", String(shown.paper));
        const listed = await pane.evaluate(([number, paper]) => window.omstrEditorTesting!.dockTable(number, paper), [shown.stage, shown.paper] as const);
        expect(shown.dock.map((slot) => slot.name)).toEqual(listed.map((slot) => slot.name));
      }
    } finally {
      await projects.close();
    }
  });
});
