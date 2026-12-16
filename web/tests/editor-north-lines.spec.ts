import { resolve } from "node:path";
import { readFileSync } from "node:fs";
import { expect, test, type Page } from "@playwright/test";
import { committedProject, drawn, enterStage, importProject, mapState, openInEditor } from "./support/mapPage.ts";
import { launchProjects, samplePhoto, sampleProjectPath } from "./support/projects.ts";
import { lineEvent } from "./support/whitePage.ts";
import { launchOcad, OCAD_UNDERLAY, ocadProject, openPage, savedCourses } from "./support/mapSymbolsPage.ts";
import { screensDir } from "./support/environment.ts";
import { northLineSheetProject, showNorthLineWindow } from "./support/northLineSheets.ts";

async function omits(pane: Page): Promise<boolean | undefined> {
  return (await savedCourses(pane)).find((course) => course.name === "A")?.omitsNorthLines;
}

async function drawnAngle(pane: Page): Promise<number> {
  return (JSON.parse(await committedProject(pane)) as { event: { drawnNorthLines: { angleDegrees: number } } }).event.drawnNorthLines.angleDegrees;
}

async function omit(pane: Page, on: boolean): Promise<void> {
  await pane.getByTestId(on ? "course-north-lines-omit" : "course-north-lines-draw").click();
  await drawn(pane);
}

test.describe("磁北線のページ", () => {
  test("WithoutACourseThePageHasNoCourseBoxAndNoSharedHeading", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "north-no-course");
    try {
      await openPage(pane, "northLines");
      await pane.getByTestId("course-picker").selectOption("");
      await drawn(pane);
      expect((await mapState(pane)).page.name).toBe("northLines");
      await expect(pane.getByTestId("course-north-line-box")).toHaveCount(0);
      await expect(pane.getByTestId("north-lines-shared")).toHaveCount(0);
      await expect(pane.getByTestId(`north-line-underlay-${OCAD_UNDERLAY}`)).toBeVisible();
      await expect(pane.getByTestId("drawn-north-line-box")).toBeVisible();
    } finally {
      await window.close();
    }
  });

  test("ThePageToggleReachesTheSavedFileAndUndoesInOneStep", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "north-toggle");
    try {
      await openPage(pane, "northLines");
      await expect(pane.getByTestId("course-north-line-box")).toBeVisible();
      await expect(pane.getByTestId("north-lines-shared")).toBeVisible();
      await expect(pane.getByTestId("omitted-north-lines")).toHaveCount(0);

      await omit(pane, true);
      expect(await omits(pane)).toBe(true);
      await expect(pane.getByTestId("omitted-north-lines")).toBeVisible();
      expect((await mapState(pane)).undo.name).toBe("磁北線を描かない");

      await pane.getByTestId("undo").click();
      await drawn(pane);
      expect(await omits(pane)).toBe(false);
      await expect(pane.getByTestId("omitted-north-lines")).toHaveCount(0);
    } finally {
      await window.close();
    }
  });

  test("TypingAnAngleThenPressingTheButtonStillUndoesTheToggleInOneStep", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "north-angle");
    try {
      await openPage(pane, "northLines");
      await pane.getByTestId("drawn-north-angle").fill("140");
      await omit(pane, true);
      expect(await drawnAngle(pane)).toBe(140);
      expect(await omits(pane)).toBe(true);
      await pane.getByTestId("undo").click();
      await drawn(pane);
      expect(await omits(pane)).toBe(false);
      expect(await drawnAngle(pane)).toBe(140);
    } finally {
      await window.close();
    }
  });

  test("TheNorthLinePageLinkGoesToStageThreeWithTheCourse", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "north-link", northLineSheetProject({ rotations: [135], omits: true }));
    try {
      await enterStage(pane, 4);
      await pane.getByTestId("course-picker").selectOption({ label: "RB" });
      await drawn(pane);
      await showNorthLineWindow(pane, 1);
      await expect(pane.getByTestId("window-omits-north-lines")).toBeVisible();
      await pane.getByTestId("open-north-line-page").click();
      await drawn(pane);
      const state = await mapState(pane);
      expect(state.stage).toBe(3);
      expect(state.page.name).toBe("northLines");
      expect(state.course).toBe("A");
      await expect(pane.getByTestId("course-north-line-box")).toBeVisible();
    } finally {
      await window.close();
    }
  });

  test("TheNorthLinePageSplitsThisCourseFromTheSharedSettings", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "north-split");
    try {
      await openPage(pane, "northLines");
      await expect(pane.getByTestId("course-north-line-box")).toBeVisible();
      await expect(pane.getByTestId("north-lines-shared")).toBeVisible();
      await expect(pane.getByTestId("info-course-north-lines")).toBeVisible();
      await expect(pane.getByTestId("omitted-north-lines")).toHaveCount(0);
      await pane.getByTestId("info-course-north-lines").click();
      await expect(pane.getByTestId("info-note")).toHaveText("描かないにすると、このコースの地図・PDF・シートの窓・OCAD への書き出しに磁北線を描きません。ほかのコースと下絵のファイルはそのままです。");

      await omit(pane, true);
      await expect(pane.getByTestId("omitted-north-lines")).toBeVisible();
      await expect(pane.getByTestId("drawing-hidden-notice")).toHaveCount(0);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-north-lines-page.png`) });
      await pane.getByTestId("hidden-symbols-badge").click();
      await drawn(pane);
      await expect(pane.getByTestId("drawing-hidden-notice")).toContainText("隠した記号も描いているので、磁北線も画面に出ています（書き出しには出ません）");
      await omit(pane, false);
      await expect(pane.getByTestId("drawing-hidden-notice")).toHaveCount(0);
    } finally {
      await window.close();
    }
  });

  test("TheNorthLinePageSaysAnImageUnderlayKeepsItsNorthLines", async ({ playwright, browserName }) => {
    const sample = JSON.parse(readFileSync(sampleProjectPath("format-v9"), "utf8")) as { event: { underlays: { id: string; relativePath: string }[] } };
    const photo = sample.event.underlays.find((underlay) => underlay.id === "underlay-photo")!;
    const project = lineEvent({ name: "画像の磁北線" });
    (project.event as Record<string, unknown>).underlays = [photo];
    (project.event as Record<string, unknown>).referenceUnderlayID = photo.id;
    const window = await launchProjects(playwright, browserName, "north-image");
    try {
      await importProject(window.page, "north-image", project, { "underlay-photo": readFileSync(samplePhoto) });
      const pane = await openInEditor(window.page, 0);
      await openPage(pane, "northLines");
      await expect(pane.getByTestId("north-lines-not-ocad")).toHaveCount(0);
      await omit(pane, true);
      const name = photo.relativePath.split("/").pop()!;
      await expect(pane.getByTestId("north-lines-not-ocad")).toHaveText(`${name}は PDF・画像なので、磁北線は消せません（あれば残ります）`);
      await expect(pane.getByTestId("omitted-north-lines")).toContainText("なし（OCAD の下絵がありません）");
    } finally {
      await window.close();
    }
  });

  test("TheOmittedRowsNameTheNorthLineSymbolsOfEachOcadUnderlay", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "north-rows");
    try {
      await openPage(pane, "northLines");
      await omit(pane, true);
      const row = (await pane.getByTestId("omitted-north-lines").locator(".page-value").allTextContents())[0];
      expect(row.startsWith("601.0 "), row).toBe(true);
      expect(row.includes("、601.1 "), row).toBe(true);
      expect(row.endsWith("（synthetic.ocd）"), row).toBe(true);
      await expect(pane.getByTestId("north-lines-undetermined")).toHaveCount(0);
    } finally {
      await window.close();
    }
    const unset = await launchOcad(playwright, browserName, "north-undetermined", ocadProject((event) => {
      event.underlays[0].northLineSymbols = { none: {} };
    }));
    try {
      await openPage(unset.pane, "northLines");
      await expect(unset.pane.getByTestId("north-lines-undetermined")).toHaveCount(0);
      await omit(unset.pane, true);
      await expect(unset.pane.getByTestId("north-lines-undetermined")).toHaveText(
        "synthetic.ocdは磁北線の記号が分からないので、磁北線は消せません（あれば残ります）。あるなら下の「全コース共通」で記号を選んでください（ほかのコースにも効きます）",
      );
      await expect(unset.pane.getByTestId("omitted-north-lines").locator(".page-value")).toHaveText(["なし（記号を「なし」にしています）"]);
    } finally {
      await unset.window.close();
    }
  });
});
