import { expect, test, type Page } from "@playwright/test";
import { clickMap, COURSE_CONTROLS, drawn, enterStage, launchWithProject, mapState } from "./support/mapPage.ts";

const CONTROL_31 = COURSE_CONTROLS[1].at;

async function openCourseSettings(pane: Page): Promise<void> {
  await enterStage(pane, 2);
  await pane.getByTestId("course-picker").selectOption("course-a");
  await pane.getByTestId("page-menu").selectOption("courseSettings");
  await drawn(pane);
}

async function escapeOnTheMap(pane: Page): Promise<void> {
  await pane.getByTestId("map-canvas").focus();
  await pane.keyboard.press("Escape");
  await drawn(pane);
}

test.describe("情報の窓と Esc", () => {
  test("AMessageShowsAtTheTopOfThePageAndCloses", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "info-message");
    try {
      await pane.getByTestId("underlay-file").setInputFiles({ name: "notes.txt", mimeType: "application/octet-stream", buffer: Buffer.from("text") });
      const message = pane.getByTestId("page-message");
      await expect(message).toBeVisible();
      await expect(message).toContainText("下絵を読めませんでした");
      const messageBox = (await message.boundingBox())!;
      const pageBox = (await pane.getByTestId("page-body").boundingBox())!;
      expect(messageBox.y + messageBox.height).toBeLessThanOrEqual(pageBox.y + 1);
      await pane.getByTestId("message-close").click();
      await expect(message).toBeHidden();
      expect((await mapState(pane)).message).toBeNull();
    } finally {
      await projects.close();
    }
  });

  test("AnInfoButtonOpensItsNoteAndEscapeClosesItFirst", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "info-open");
    try {
      await openCourseSettings(pane);
      await pane.getByTestId("info-course-length").click();
      await expect(pane.getByTestId("info-note")).toHaveText("レッグは直線で測ります。マークトルートと「線に沿う」レッグは経路の長さです。");
      await expect(pane.getByTestId("info-course-length")).toHaveAttribute("aria-expanded", "true");
      await pane.getByTestId("info-course-length").click();
      await expect(pane.getByTestId("info-note")).toHaveCount(0);
      await pane.getByTestId("info-course-length").click();
      await pane.keyboard.press("Escape");
      await expect(pane.getByTestId("info-note")).toHaveCount(0);
      expect((await mapState(pane)).page.openInfo).toBeNull();
      await pane.getByTestId("info-finish-instruction").click();
      await expect(pane.getByTestId("info-note")).toHaveText("空なら最後のレッグから決めます。記号を右クリックすると欄を消せます。");
      await pane.getByTestId("page-menu").selectOption("controls");
      await drawn(pane);
      expect((await mapState(pane)).page.openInfo).toBeNull();
    } finally {
      await projects.close();
    }
  });

  test("EscapeClosesTheInfoFirstThenFollowsTheOrderOfItsOrigin", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "info-escape-order");
    try {
      await openCourseSettings(pane);
      await clickMap(pane, CONTROL_31);
      expect((await mapState(pane)).selection).toMatchObject({ kind: "control", id: "course-a-1", code: "31" });
      await pane.getByTestId("info-course-length").click();
      await escapeOnTheMap(pane);
      expect((await mapState(pane)).page.openInfo).toBeNull();
      expect((await mapState(pane)).selection).toMatchObject({ kind: "control", id: "course-a-1", code: "31" });
      await escapeOnTheMap(pane);
      expect((await mapState(pane)).selection).toBeNull();
    } finally {
      await projects.close();
    }
  });

  test("EscapeInAPageFieldLeavesTheCardAndTheTool", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "info-escape-field");
    try {
      await openCourseSettings(pane);
      await clickMap(pane, CONTROL_31);
      const before = await mapState(pane);
      await pane.getByTestId("course-name").focus();
      await pane.keyboard.press("Escape");
      await drawn(pane);
      const after = await mapState(pane);
      expect(after.selection).toEqual(before.selection);
      expect(after.card).toEqual(before.card);
      expect(after.tool).toEqual(before.tool);
      await pane.getByTestId("course-print-scale").focus();
      await pane.keyboard.press("Escape");
      await drawn(pane);
      expect((await mapState(pane)).selection).toEqual(before.selection);
    } finally {
      await projects.close();
    }
  });
});
