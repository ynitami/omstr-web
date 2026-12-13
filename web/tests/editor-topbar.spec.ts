import { expect, test, type Page } from "@playwright/test";
import { chooseSlot, clickMap, drawn, mapState, enterStage, launchWithProject, projectWithSheets } from "./support/mapPage.ts";

async function pickerOptions(page: Page) {
  return page.getByTestId("course-picker").locator("option").evaluateAll((options) => options.map((option) => (option as HTMLOptionElement).textContent));
}

test.describe("上の帯", () => {
  test("TheCoursePickerListsEveryCourseAndAnAddedCourseIsChosenAndUndone", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-course-picker");
    try {
      expect(await pickerOptions(pane)).toEqual(["すべてのコントロール", "A", "B"]);
      await expect(pane.getByTestId("add-course")).toHaveText("＋ コースを足す");
      await pane.getByTestId("add-course").click();
      await drawn(pane);
      const added = await mapState(pane);
      expect(added.courses).toHaveLength(3);
      expect(added.course).toBe(added.courses[2].id);
      await expect(pane.getByTestId("course-picker")).toHaveValue(added.courses[2].id);
      await pane.getByTestId("map-canvas").focus();
      await pane.keyboard.press("ControlOrMeta+z");
      await drawn(pane);
      expect((await mapState(pane)).courses.map((course) => course.name)).toEqual(["A", "B"]);
      expect(await pickerOptions(pane)).toEqual(["すべてのコントロール", "A", "B"]);
    } finally {
      await projects.close();
    }
  });

  test("TheBarStaysOnOneLineWhenItsTextsGrow", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-top-bar-with-a-name-long-enough-to-crowd-the-bar-on-a-laptop-screen");
    try {
      const mapTop = async () => (await pane.getByTestId("map-canvas").boundingBox())!.y;
      const shortTexts = await mapTop();
      await pane.evaluate(() => {
        document.querySelector("[data-testid=top-findings]")!.textContent = "検査 警告 999・注意 999";
        document.querySelector("[data-testid=save-state]")!.textContent = "保存できませんでした";
      });
      expect(await mapTop()).toBe(shortTexts);
      await expect(pane.getByTestId("save-menu-open")).toBeInViewport({ ratio: 1 });
    } finally {
      await projects.close();
    }
  });

  test("UndoAndRedoFollowRust", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-undo-buttons");
    try {
      const undo = pane.getByTestId("undo");
      const redo = pane.getByTestId("redo");
      await expect(undo).toBeDisabled();
      await expect(redo).toBeDisabled();
      await enterStage(pane, 2);
      await chooseSlot(pane, "control");
      await clickMap(pane, { x: 60, y: -35 });
      const placed = await mapState(pane);
      expect(placed.undo.count).toBe(1);
      await expect(undo).toBeEnabled();
      await expect(undo).toHaveAttribute("title", `取り消す: ${placed.undo.name}（⌘Z）`);
      await undo.click();
      await drawn(pane);
      const undone = await mapState(pane);
      expect(undone.undo.count).toBe(0);
      expect(undone.redo.count).toBe(1);
      await expect(undo).toBeDisabled();
      await expect(redo).toBeEnabled();
      await expect(redo).toHaveAttribute("title", `やり直す: ${undone.redo.name}（⇧⌘Z）`);
      await redo.click();
      await drawn(pane);
      expect((await mapState(pane)).undo.count).toBe(1);
      await expect(redo).toBeDisabled();
    } finally {
      await projects.close();
    }
  });

  test("ThePaperViewOffersOnlyWindowsOnTheDock", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-paper-dock", projectWithSheets());
    try {
      await enterStage(pane, 4);
      await expect(pane.getByTestId("show-paper")).toBeEnabled();
      await pane.getByTestId("show-paper").click();
      await drawn(pane);
      const paper = await mapState(pane);
      expect(paper.paper).toBe(true);
      await expect(pane.getByTestId("show-paper")).toHaveAttribute("aria-pressed", "true");
      const listed = await pane.evaluate(() => window.omstrEditorTesting!.dockTable(4, true));
      expect(paper.dock.map((slot) => slot.name)).toEqual(listed.map((slot) => slot.name));
      await expect(pane.getByTestId("dock-slot")).toHaveCount(listed.length);
      await pane.getByTestId("show-map").click();
      await drawn(pane);
      expect((await mapState(pane)).paper).toBe(false);
    } finally {
      await projects.close();
    }
  });
});
