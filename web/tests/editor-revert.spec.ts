import { expect, test, type Page } from "@playwright/test";
import { committedProject, COURSE_CONTROLS, courseProject, dragMap, drawn, enterStage, launchWithProject, mapState, type Point } from "./support/mapPage.ts";

const CONTROL_31 = COURSE_CONTROLS[1].at;
const MOVED_31 = { x: 50, y: -25 };

type Snapshot = { courses: number; position31: Point };

async function snapshot(pane: Page): Promise<Snapshot> {
  const event = (JSON.parse(await committedProject(pane)) as { event: { courses: unknown[]; controls: { code: string; position: Point }[] } }).event;
  return { courses: event.courses.length, position31: event.controls.find((control) => control.code === "31")!.position };
}

async function open(pane: Page): Promise<void> {
  await enterStage(pane, 2);
  await pane.getByTestId("course-picker").selectOption("course-a");
  await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 50, y: -15 }, 6));
  await drawn(pane);
}

async function addCourse(pane: Page): Promise<void> {
  await pane.getByTestId("add-course").click();
  await drawn(pane);
}

async function move31(pane: Page): Promise<void> {
  await pane.getByTestId("course-picker").selectOption("course-a");
  await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 50, y: -15 }, 6));
  await drawn(pane);
  await dragMap(pane, CONTROL_31, MOVED_31);
  await drawn(pane);
}

async function waitForAutosave(pane: Page): Promise<void> {
  await expect(pane.getByTestId("save-state")).toHaveText("保存済み");
}

async function revert(pane: Page): Promise<void> {
  await pane.getByTestId("save-menu-open").click();
  await pane.getByTestId("revert").click();
  await expect(pane.getByTestId("confirm-message")).toHaveText("最後に保存した版に戻しますか。取り消しの履歴は消えます。");
  await expect(pane.getByTestId("confirm-yes")).toHaveText("戻す");
  await pane.getByTestId("confirm-yes").click();
  await drawn(pane);
}

async function expectNothingToUndo(pane: Page, reverted: string): Promise<void> {
  await expect(pane.getByTestId("undo")).toBeDisabled();
  expect((await mapState(pane)).undo.count).toBe(0);
  await pane.getByTestId("map-canvas").focus();
  await pane.keyboard.press("ControlOrMeta+z");
  await drawn(pane);
  expect(await committedProject(pane)).toBe(reverted);
}

function expectNear(point: Point, expected: Point): void {
  expect(point.x).toBeCloseTo(expected.x, 3);
  expect(point.y).toBeCloseTo(expected.y, 3);
}

test.describe("保存した版に戻す", () => {
  test("RevertGoesBackToTheVersionSavedLast", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "revert-opened", courseProject());
    try {
      await open(pane);
      const opened = await snapshot(pane);
      expect(opened.courses).toBe(2);
      await addCourse(pane);
      await move31(pane);
      await waitForAutosave(pane);
      const edited = await snapshot(pane);
      expect(edited.courses).toBe(3);
      expectNear(edited.position31, MOVED_31);
      await revert(pane);
      const reverted = await snapshot(pane);
      expect(reverted.courses).toBe(opened.courses);
      expectNear(reverted.position31, opened.position31);
      await expectNothingToUndo(pane, await committedProject(pane));
      await waitForAutosave(pane);

      await addCourse(pane);
      await pane.getByTestId("save-menu-open").click();
      await pane.getByTestId("save-now").click();
      await waitForAutosave(pane);
      const saved = await snapshot(pane);
      expect(saved.courses).toBe(3);
      await move31(pane);
      await pane.getByTestId("map-canvas").focus();
      await addCourse(pane);
      expect((await snapshot(pane)).courses).toBe(4);
      await revert(pane);
      const backToSaved = await snapshot(pane);
      expect(backToSaved.courses).toBe(saved.courses);
      expectNear(backToSaved.position31, saved.position31);
      await expectNothingToUndo(pane, await committedProject(pane));
    } finally {
      await projects.close();
    }
  });
});
