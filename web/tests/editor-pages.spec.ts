import { readFileSync } from "node:fs";
import { expect, test, type Page } from "@playwright/test";
import { samplePhoto } from "./support/projects.ts";
import { chooseSlot, COURSE_CONTROLS, drawn, enterStage, importProject, launchWithProject, mapState, openInEditor, photoUnderlay, syntheticEvent, TWO_COURSES } from "./support/mapPage.ts";

const SWIFT_PANELS_WITH_A_COURSE: Record<string, string[]> = {
  underlays: ["underlays"],
  georeference: ["georeference"],
  controls: ["controlList", "poolControls"],
  courseSettings: ["courseSettings"],
  forks: ["structure"],
  splits: ["splits"],
  white: ["mask"],
  mapSymbols: ["mapSymbols"],
  northLines: ["northLines"],
  custom: ["custom"],
  printArea: ["printArea", "descriptionTable"],
  sheets: ["sheets"],
  classes: ["classes", "assignments"],
  findings: ["findings"],
};

const PAGES_NEEDING_A_COURSE = ["courseSettings", "forks", "splits", "white", "mapSymbols", "printArea"];

function underlaidProject() {
  return syntheticEvent("下絵あり", COURSE_CONTROLS, TWO_COURSES, { underlays: [photoUnderlay("underlay-photo")] });
}

async function indexOf(page: Page, label: string): Promise<number> {
  const names = await page.getByTestId("project-list").locator("li").evaluateAll((items) => items.map((item) => item.textContent ?? ""));
  return names.findIndex((name) => name.includes(label));
}

async function currentPage(pane: Page): Promise<string> {
  return (await mapState(pane)).page.name;
}

async function showPage(pane: Page, name: string): Promise<void> {
  await pane.getByTestId("page-menu").selectOption(name);
  await drawn(pane);
}

async function chooseCourse(pane: Page, id: string): Promise<void> {
  await pane.getByTestId("course-picker").selectOption(id);
  await drawn(pane);
}

async function panels(pane: Page): Promise<string[]> {
  const value = (await pane.getByTestId("sidebar").getAttribute("data-panels")) ?? "";
  return value === "" ? [] : value.split(" ");
}

test.describe("ページの行き先", () => {
  test("EachStageReopensTheLastPageItShowed", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "pages-last");
    try {
      await enterStage(pane, 2);
      expect(await currentPage(pane)).toBe("controls");
      await showPage(pane, "splits");
      await enterStage(pane, 3);
      expect(await currentPage(pane)).toBe("white");
      await showPage(pane, "northLines");
      await enterStage(pane, 2);
      expect(await currentPage(pane)).toBe("splits");
      await enterStage(pane, 3);
      expect(await currentPage(pane)).toBe("northLines");
      await pane.getByTestId("top-findings").click();
      await drawn(pane);
      expect(await currentPage(pane)).toBe("findings");
      expect((await mapState(pane)).stage).toBe(3);
      await enterStage(pane, 3);
      expect(await currentPage(pane)).toBe("northLines");
    } finally {
      await projects.close();
    }
  });

  test("OpeningShowsTheEntryPageOfTheOpenedStage", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "pages-entry");
    try {
      expect((await mapState(pane)).stage).toBe(1);
      expect(await currentPage(pane)).toBe("underlays");
      await showPage(pane, "georeference");
      await pane.getByTestId("back-to-list").click();
      await projects.page.waitForURL(/\/projects/);
      await importProject(projects.page, "with", underlaidProject(), { "underlay-photo": readFileSync(samplePhoto) });
      await openInEditor(projects.page, await indexOf(projects.page, "下絵あり"));
      expect((await mapState(projects.page)).stage).toBe(2);
      expect(await currentPage(projects.page)).toBe("controls");
      await projects.page.getByTestId("back-to-list").click();
      await projects.page.waitForURL(/\/projects/);
      await openInEditor(projects.page, await indexOf(projects.page, "pages-entry"));
      expect(await currentPage(projects.page)).toBe("underlays");
    } finally {
      await projects.close();
    }
  });

  test("EveryPageShowsThePanelsRustLists", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "pages-panels");
    try {
      await chooseCourse(pane, "");
      await showPage(pane, "controls");
      expect(await panels(pane)).toEqual(["controlList"]);
      await chooseCourse(pane, "course-a");
      for (const [name, expected] of Object.entries(SWIFT_PANELS_WITH_A_COURSE)) {
        await showPage(pane, name);
        expect(await panels(pane), name).toEqual(expected);
        await expect(pane.getByTestId("empty-course-page")).toBeHidden();
      }
    } finally {
      await projects.close();
    }
  });

  test("PagesThatNeedACourseShowTheEmptyPageUntilOneIsChosen", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "pages-empty", syntheticEvent("コースなし", COURSE_CONTROLS, []));
    try {
      for (const name of PAGES_NEEDING_A_COURSE) {
        await showPage(pane, name);
        await expect(pane.getByTestId("empty-course-page")).toBeVisible();
        await expect(pane.getByTestId("empty-course-page")).toContainText("コースがありません");
        expect(await panels(pane)).toEqual([]);
      }
      await pane.getByTestId("no-course-add").click();
      await drawn(pane);
      expect((await mapState(pane)).courses).toHaveLength(1);
      await chooseCourse(pane, "");
      await expect(pane.getByTestId("empty-course-page")).toContainText("コースを選んでいません");
      const course = (await mapState(pane)).courses[0].id;
      await pane.getByTestId("no-course-choose").selectOption(course);
      await drawn(pane);
      await expect(pane.getByTestId("empty-course-page")).toBeHidden();
      expect(await panels(pane)).toEqual(["printArea", "descriptionTable"]);
      for (const name of ["underlays", "controls", "custom", "sheets", "classes"]) {
        await chooseCourse(pane, "");
        await showPage(pane, name);
        await expect(pane.getByTestId("empty-course-page")).toBeHidden();
      }
    } finally {
      await projects.close();
    }
  });

  test("ChoosingAToolOpensItsPage", async ({ playwright, browserName }) => {
    const { window: projects } = await launchWithProject(playwright, browserName, "pages-tools");
    await projects.page.getByTestId("back-to-list").click();
    await projects.page.waitForURL(/\/projects/);
    await importProject(projects.page, "with", underlaidProject(), { "underlay-photo": readFileSync(samplePhoto) });
    const pane = await openInEditor(projects.page, await indexOf(projects.page, "下絵あり"));
    try {
      await chooseCourse(pane, "course-a");
      await enterStage(pane, 1);
      await chooseSlot(pane, "latLong");
      expect(await currentPage(pane)).toBe("georeference");
      await chooseSlot(pane, "select");
      expect(await currentPage(pane)).toBe("georeference");
      await enterStage(pane, 2);
      await showPage(pane, "courseSettings");
      await chooseSlot(pane, "control");
      expect(await currentPage(pane)).toBe("courseSettings");
      await enterStage(pane, 4);
      await showPage(pane, "classes");
      await chooseSlot(pane, "printArea");
      expect(await currentPage(pane)).toBe("classes");
    } finally {
      await projects.close();
    }
  });

  test("ToolsThatNeedSomethingFirstSayWhatIsMissing", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "pages-missing");
    try {
      await chooseSlot(pane, "register");
      expect((await mapState(pane)).tool.slot).toBe("select");
      await expect(pane.getByTestId("map-hint")).toContainText("位置を合わせる下絵がありません");
      expect(await currentPage(pane)).toBe("underlays");
      await enterStage(pane, 3);
      await chooseSlot(pane, "custom");
      const state = await mapState(pane);
      expect(state.tool.slot).toBe("select");
      expect({ stage: state.stage, page: state.page.name }).toEqual({ stage: 3, page: "custom" });
      await expect(pane.getByTestId("map-hint")).toContainText("カスタムの記号がまだありません");
    } finally {
      await projects.close();
    }
  });

  test("ThePageNamesTheModeAndHowToLeaveIt", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "pages-mode");
    try {
      await expect(pane.getByTestId("canvas-status").locator("li").first()).toHaveText("モード: 選ぶ");
      await enterStage(pane, 2);
      await chooseCourse(pane, "course-a");
      await chooseSlot(pane, "start");
      await expect(pane.getByTestId("canvas-status").locator("li").first()).toHaveText("モード: スタートを置く");
      await expect(pane.getByTestId("canvas-status")).toContainText("Esc で「選ぶ」に戻ります");
      await enterStage(pane, 4);
      await chooseSlot(pane, "printArea");
      await expect(pane.getByTestId("canvas-status").locator("li").first()).toHaveText("モード: 印刷範囲を動かす");
    } finally {
      await projects.close();
    }
  });

  test("TheSidebarHasNoCourseList", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "pages-no-course-list");
    try {
      await chooseCourse(pane, "course-a");
      const names = (await mapState(pane)).courses.map((course) => course.name);
      for (const name of ["controls", "courseSettings", "classes", "sheets"]) {
        await showPage(pane, name);
        const choices = await pane.getByTestId("sidebar").locator("select option").allTextContents();
        expect(choices.filter((choice) => names.includes(choice)), name).toEqual([]);
        const text = (await pane.getByTestId("sidebar").textContent()) ?? "";
        expect(names.every((course) => text.includes(course))).toBe(false);
      }
      await expect(pane.getByTestId("course-picker").locator("option")).toHaveCount(names.length + 1);
    } finally {
      await projects.close();
    }
  });

  test("ThePageRulesComeFromRust", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "pages-rules");
    try {
      await chooseCourse(pane, "course-a");
      const steps: [string, () => Promise<void>, string, number][] = [
        ["段階 2 の行", () => enterStage(pane, 2), "controls", 2],
        ["分岐と周回", () => showPage(pane, "forks"), "forks", 2],
        ["段階 4 の行", () => enterStage(pane, 4), "printArea", 4],
        ["シート", () => showPage(pane, "sheets"), "sheets", 4],
        ["段階 2 の行に戻る", () => enterStage(pane, 2), "forks", 2],
        ["緯度経度は段階 1", () => showPage(pane, "georeference"), "georeference", 1],
        ["検査は段階を変えない", () => showPage(pane, "findings"), "findings", 1],
        ["検査から同じ段階の行", () => enterStage(pane, 1), "georeference", 1],
        ["段階 4 は最後のページ", () => enterStage(pane, 4), "sheets", 4],
      ];
      for (const [label, act, page, stage] of steps) {
        await act();
        const state = await mapState(pane);
        expect({ label, page: state.page.name, stage: state.stage }).toEqual({ label, page, stage });
      }
    } finally {
      await projects.close();
    }
  });
});
