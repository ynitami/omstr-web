import { expect, test, type Page } from "@playwright/test";
import { drawn, enterStage, launchWithProject, mapState } from "./support/mapPage.ts";

const PAGE_STYLE = { labelWidth: 84, numberWidth: 64, columnSpacing: 8, boxPadding: 10, pagePadding: 12 };

async function openCourseSettings(pane: Page): Promise<void> {
  await enterStage(pane, 2);
  await pane.getByTestId("course-picker").selectOption("course-a");
  await pane.getByTestId("page-menu").selectOption("courseSettings");
  await drawn(pane);
}

async function showPage(pane: Page, name: string): Promise<void> {
  await pane.getByTestId("page-menu").selectOption(name);
  await drawn(pane);
}

test.describe("コースの設定のページ", () => {
  test("TheCourseSettingsRowsGoThroughTheFormRow", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "course-settings-rows");
    try {
      await openCourseSettings(pane);
      const sidebar = (await pane.getByTestId("sidebar").boundingBox())!;
      const climb = (await pane.getByTestId("course-climb").boundingBox())!;
      const name = (await pane.getByTestId("course-name").boundingBox())!;
      expect(climb.width).toBeCloseTo(PAGE_STYLE.numberWidth, 0);
      expect(Math.abs(climb.x - name.x)).toBeLessThanOrEqual(1);
      expect(Math.abs(name.x - sidebar.x - (PAGE_STYLE.pagePadding + PAGE_STYLE.boxPadding + PAGE_STYLE.labelWidth + PAGE_STYLE.columnSpacing))).toBeLessThanOrEqual(1);

      await pane.getByTestId("course-name").fill("A 改");
      await pane.getByTestId("course-name").press("Tab");
      await drawn(pane);
      expect((await mapState(pane)).courseSettings!.name).toBe("A 改");
      expect((await mapState(pane)).undo.name).toBe("コース名を変える");
      await pane.getByTestId("course-climb").fill("120");
      await pane.getByTestId("course-climb").press("Tab");
      await drawn(pane);
      expect((await mapState(pane)).courseSettings!.climb).toBe(120);
      await pane.getByTestId("course-print-scale").selectOption("15000");
      await drawn(pane);
      expect((await mapState(pane)).courseSettings!.printScale).toBe(15000);
      await expect(pane.getByTestId("course-length")).toHaveText(`${Math.round((await mapState(pane)).courseSettings!.lengthMetres!)} m`);
    } finally {
      await projects.close();
    }
  });

  test("DeletingTheCourseLivesInTheHeaderMenuOfTheCourseSettingsPageOnly", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "course-settings-delete");
    try {
      await openCourseSettings(pane);
      await expect(pane.getByTestId("page-actions")).toHaveCount(1);
      await expect(pane.getByTestId("page-body").getByTestId("page-action-delete-course")).toHaveCount(0);
      await pane.getByTestId("page-actions").click();
      const remove = pane.getByTestId("page-action-delete-course");
      await expect(remove).toHaveText("このコースを消す");
      await expect(remove).toHaveAttribute("data-destructive", "true");
      await remove.click();
      await drawn(pane);
      expect((await mapState(pane)).courses.map((course) => course.id)).toEqual(["course-b"]);
      await pane.getByTestId("undo").click();
      await drawn(pane);
      expect((await mapState(pane)).courses.map((course) => course.id)).toEqual(["course-a", "course-b"]);

      await showPage(pane, "controls");
      expect((await mapState(pane)).page.actions).toEqual([]);
      await expect(pane.getByTestId("page-actions")).toHaveCount(0);
    } finally {
      await projects.close();
    }
  });

  test("TheLengthExplanationOpensFromItsInfoButtonAndClosesWhenThePageChanges", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "course-settings-info");
    try {
      await openCourseSettings(pane);
      expect((await mapState(pane)).page.openInfo).toBeNull();
      await pane.getByTestId("info-course-length").click();
      await drawn(pane);
      expect((await mapState(pane)).page.openInfo).toBe("course-length");
      await expect(pane.getByTestId("info-note")).toBeVisible();
      await showPage(pane, "controls");
      expect((await mapState(pane)).page.openInfo).toBeNull();
      await showPage(pane, "courseSettings");
      await expect(pane.getByTestId("info-note")).toHaveCount(0);
    } finally {
      await projects.close();
    }
  });

  test("TheFinishInstructionIsChosenInTheCourseSettings", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "course-settings-finish");
    try {
      await openCourseSettings(pane);
      await expect(pane.getByTestId("description-grid")).toHaveCount(0);
      await expect(pane.getByTestId("finish-instruction-length")).toBeDisabled();
      await pane.getByTestId("finish-instruction").click();
      await expect(pane.getByTestId("description-grid")).toHaveAttribute("data-column", "finish");
      await pane.getByTestId("description-symbol-16.2").click();
      await drawn(pane);
      const chosen = await mapState(pane);
      expect(chosen.courseSettings?.finishInstruction?.symbol).toBe("16.2");
      expect(chosen.controls.rows.at(-1)?.instruction?.symbol).toBe("16.2");
      expect(chosen.undo.name).toBe("フィニッシュへの指示を変える");
      await expect(pane.getByTestId("description-grid")).toHaveCount(0);
      await expect(pane.getByTestId("finish-instruction-length")).toBeEnabled();
      await pane.getByTestId("undo").click();
      await drawn(pane);
      expect((await mapState(pane)).courseSettings?.finishInstruction?.symbol).toBeNull();
    } finally {
      await projects.close();
    }
  });
});
