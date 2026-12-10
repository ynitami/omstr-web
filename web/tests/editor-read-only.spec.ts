import { expect, test, type Page } from "@playwright/test";
import { chooseSlot, clickMap, committedProject, drawn, enterStage, launchWithProject, mapState, openAnotherPane, projectIdOf, storedEvent, waitSaved } from "./support/mapPage.ts";

async function documentAndSteps(page: Page) {
  const state = await mapState(page);
  return { document: await committedProject(page), undo: state.undo.count, redo: state.redo.count };
}

test.describe("読むだけと引き継ぎ", () => {
  test("ASecondPageReadsOnlyAndTakesOverWhenTheFirstCloses", async ({ playwright, browserName }) => {
    const { window: projects, pane: first } = await launchWithProject(playwright, browserName, "map-read-only");
    try {
      const id = projectIdOf(first);
      const second = await openAnotherPane(projects, id);
      await expect(second.getByTestId("read-only")).toBeVisible();
      await expect(first.getByTestId("read-only")).toBeHidden();
      await enterStage(second, 2);
      await chooseSlot(second, "control");
      const before = await documentAndSteps(second);
      await clickMap(second, { x: 60, y: -35 });
      expect(await documentAndSteps(second)).toEqual(before);

      await enterStage(first, 2);
      await chooseSlot(first, "control");
      await clickMap(first, { x: 60, y: -35 });
      await waitSaved(first);
      await first.close();

      await expect(second.getByTestId("read-only")).toBeHidden();
      await drawn(second);
      await expect.poll(async () => (await storedEvent(second, id)).controls.length).toBe(5);
      expect(JSON.parse(await committedProject(second)).event.controls).toHaveLength(5);
      await expect.poll(async () => second.evaluate(() => window.omstrEditorTesting!.report()?.stages[1].warnings)).toBe(3);

      await second.getByTestId("add-course").click();
      await drawn(second);
      await waitSaved(second);
      const stored = await storedEvent(second, id);
      expect(stored.controls).toHaveLength(5);
      expect(stored.courses).toHaveLength(3);
    } finally {
      await projects.close();
    }
  });

  test("ReadOnlyKeepsEveryEditingDoorShut", async ({ playwright, browserName }) => {
    const { window: projects, pane: first } = await launchWithProject(playwright, browserName, "map-read-only-gate");
    try {
      await enterStage(first, 2);
      await chooseSlot(first, "control");
      await clickMap(first, { x: 60, y: -35 });
      await first.getByTestId("undo").click();
      await drawn(first);
      await waitSaved(first);
      const second = await openAnotherPane(projects, projectIdOf(first));
      await expect(second.getByTestId("read-only")).toBeVisible();
      await enterStage(second, 2);
      await clickMap(second, { x: 80, y: 0 });
      const before = await documentAndSteps(second);
      const ways: [string, () => Promise<unknown>][] = [
        ["コースを足す", () => second.getByTestId("add-course").click({ force: true })],
        ["⌘Z", () => second.keyboard.press("ControlOrMeta+z")],
        ["やり直す", () => second.getByTestId("redo").click({ force: true })],
        ["Delete", () => second.keyboard.press("Delete")],
        ["メニュー", () => clickMap(second, { x: 80, y: 0 }, { button: "right" })],
      ];
      for (const [name, way] of ways) {
        await second.getByTestId("map-canvas").focus();
        await way();
        await drawn(second);
        expect(await documentAndSteps(second), name).toEqual(before);
      }
      await expect(second.getByTestId("map-menu")).toBeHidden();
    } finally {
      await projects.close();
    }
  });
});
