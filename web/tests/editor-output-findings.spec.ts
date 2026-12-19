import { expect, test, type Page } from "@playwright/test";
import { drawn, enterStage, launchWithProject, mapState } from "./support/mapPage.ts";
import { openSheetOnPaper, openSheetsPage, paperProject } from "./support/sheetPage.ts";
import { checkedState, openFindingsPage } from "./support/findingsScenes.ts";

const FAR_OUT = paperProject([
  { id: "sheet-1", name: "シート 1", drawsTitle: false, windows: [{ id: "window-a", course: "a", at: { x: 70, y: 100 } }, { id: "window-b", course: "b", at: { x: 200, y: 100 } }] },
  { id: "sheet-2", name: "シート 2", drawsTitle: false, windows: [{ id: "window-edge", course: "b", at: { x: 2, y: 100 } }] },
]);

async function openSheetOf(pane: Page): Promise<string | null> {
  return (await mapState(pane)).sheets?.open?.id ?? null;
}

test.describe("出力の段階の所見の行き先", () => {
  test("FindingsKeepTheSheetOnPaperWithItsWindowAndNeitherStageNorTool", async ({ playwright, browserName }) => {
    const { window, pane } = await launchWithProject(playwright, browserName, "output-findings-keep", FAR_OUT);
    try {
      await enterStage(pane, 4);
      await openSheetOnPaper(pane, "シート 1");
      await pane.getByTestId("window-row-2").click();
      await drawn(pane);
      const tool = (await mapState(pane)).tool.label;

      await openFindingsPage(pane);
      let state = await mapState(pane);
      expect(state.page.name).toBe("findings");
      expect(state.stage).toBe(4);
      expect(state.tool.label).toBe(tool);

      await openSheetsPage(pane);
      state = await mapState(pane);
      expect(state.paper).toBe(true);
      expect(await openSheetOf(pane)).toBe("sheet-1");
      expect(state.selectedWindow).toBe("window-b");

      await pane.getByTestId("course-picker").selectOption({ label: "紙 A" });
      await drawn(pane);
      await openFindingsPage(pane);
      await checkedState(pane);
      const edge = pane.getByTestId("finding-row").filter({ hasText: "シート「シート 2」" }).filter({ hasText: "紙の縁" });
      await expect(edge.getByTestId("finding-destination")).toHaveText("紙で見る →");
      await edge.click();
      await drawn(pane);
      state = await mapState(pane);
      expect(state.stage).toBe(4);
      expect(state.paper).toBe(true);
      expect(await openSheetOf(pane)).toBe("sheet-2");
      expect(state.selectedWindow).toBe("window-edge");
      expect(state.course).toBe("b");
    } finally {
      await window.close();
    }
  });

  test("LeavingFindingsForAnotherStagePutsTheCanvasBackOnTheMap", async ({ playwright, browserName }) => {
    const { window, pane } = await launchWithProject(playwright, browserName, "output-findings-leave", FAR_OUT);
    try {
      await enterStage(pane, 4);
      await openSheetOnPaper(pane, "シート 1");
      await openFindingsPage(pane);
      await pane.getByTestId("page-menu").selectOption("white");
      await drawn(pane);
      let state = await mapState(pane);
      expect(state.stage).toBe(3);
      expect(state.paper).toBe(false);
      expect(await openSheetOf(pane)).toBeNull();

      await enterStage(pane, 4);
      state = await mapState(pane);
      expect(state.page.name).toBe("sheets");
      expect(state.paper).toBe(true);
    } finally {
      await window.close();
    }
  });
});
