import { expect, test, type Page } from "@playwright/test";
import { clickMap, committedProject, COURSE_CONTROLS, courseProject, drawn, enterStage, launchWithProject, mapState } from "./support/mapPage.ts";

const CONTROL_32 = COURSE_CONTROLS[2].at;

async function openCardOf32(pane: Page): Promise<void> {
  await enterStage(pane, 2);
  await pane.getByTestId("course-picker").selectOption("course-a");
  await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 50, y: -15 }, 6));
  await drawn(pane);
  await clickMap(pane, CONTROL_32);
  await expect(pane.getByTestId("card-title")).toHaveText("コントロール 32");
}

async function typeCode(pane: Page, code: string): Promise<void> {
  const field = pane.getByTestId("card-code");
  await field.fill(code);
  await field.press("Enter");
  await drawn(pane);
}

function codesOf(projectJson: string): string[] {
  return (JSON.parse(projectJson) as { event: { controls: { code: string }[] } }).event.controls.map((control) => control.code);
}

async function controlRowCodes(pane: Page): Promise<string[]> {
  return (await mapState(pane)).controls.rows.map((row) => row.code);
}

test.describe("カードでコードを変える", () => {
  test("TheCodeIsChangedOnTheCardForEveryCourseAndCanBeUndone", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "card-code-change", courseProject());
    try {
      await openCardOf32(pane);
      await expect(pane.getByTestId("card-code")).toHaveValue("32");
      await expect(pane.getByTestId("card-code-shared")).toHaveText("コース B のコードも変わります");
      await typeCode(pane, " 52 ");
      expect((await mapState(pane)).undo.name).toBe("コードを変える");
      expect(codesOf(await committedProject(pane))).toEqual(["S1", "31", "52", "F1"]);
      await expect(pane.getByTestId("card-title")).toHaveText("コントロール 52");
      await expect(pane.getByTestId("card-code-refusal")).toBeHidden();
      await pane.getByTestId("course-picker").selectOption("course-b");
      await drawn(pane);
      expect(await controlRowCodes(pane)).toEqual(["S1", "52", "F1"]);
      await pane.getByTestId("undo").click();
      await drawn(pane);
      expect(codesOf(await committedProject(pane))).toEqual(["S1", "31", "32", "F1"]);
      expect(await controlRowCodes(pane)).toEqual(["S1", "32", "F1"]);
      await pane.getByTestId("redo").click();
      await drawn(pane);
      expect(await controlRowCodes(pane)).toEqual(["S1", "52", "F1"]);
    } finally {
      await projects.close();
    }
  });

  test("AnEmptyOrTakenCodeIsRefusedWithTheReasonAndChangesNothing", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "card-code-refused", courseProject());
    try {
      await openCardOf32(pane);
      const before = await committedProject(pane);
      const undoBefore = (await mapState(pane)).undo.count;
      const refusal = pane.getByTestId("card-code-refusal");
      await typeCode(pane, "  ");
      await expect(refusal).toHaveText("コードを空にはできません");
      expect(await committedProject(pane)).toBe(before);
      await typeCode(pane, "31");
      await expect(refusal).toHaveText("コード 31 はほかのコントロールで使っています");
      expect(await committedProject(pane)).toBe(before);
      expect((await mapState(pane)).undo.count).toBe(undoBefore);
      await pane.getByTestId("card-code").pressSequentially("5");
      await expect(refusal).toBeHidden();
    } finally {
      await projects.close();
    }
  });
});
