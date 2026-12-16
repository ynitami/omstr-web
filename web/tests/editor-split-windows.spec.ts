import { expect, test, type Page } from "@playwright/test";
import { takeScreen } from "./support/screens.ts";
import { committedProject, drawn, enterStage, launchWithProject, mapState } from "./support/mapPage.ts";
import { openSheetsPage, sheetsOf, type WindowSpec } from "./support/sheetPage.ts";
import { chooseCourse, openSplitsPage, splitProject, undo, undoName, type SplitCourseSpec } from "./support/splits.ts";

const FLIP: SplitCourseSpec = { id: "flip", name: "フリップ練習", visits: ["s", "a", "b", "c", "f"], splits: ["flip-b"] };
const PLAIN: SplitCourseSpec = { id: "plain", name: "ふつう", visits: ["s", "a", "b", "c", "f"] };
const AFTER = { after: "flip-b" };
type Range = { after?: string } | undefined;
const WHOLE = "全体";

function project(ranges: Range[], options: { restart?: boolean; manual?: boolean } = {}) {
  const windows: WindowSpec[] = ranges.map((range, index) => ({
    id: `window-${index + 1}`,
    course: "flip",
    at: { x: 60 + index * 90, y: 100 },
    ...(range ? { range } : {}),
    ...(options.manual && index === 0 ? { shape: "rectangle" as const, manual: { width: 90, height: 90, mapCenter: { x: 35, y: -35 } } } : {}),
  }));
  return splitProject([{ ...FLIP, restarting: options.restart ? ["flip-b"] : [] }, PLAIN], [{ id: "sheet-flip", name: "フリップ 2 枚", drawsTitle: true, windows }]);
}

async function openSheet(pane: Page): Promise<void> {
  await enterStage(pane, 4);
  await chooseCourse(pane, "フリップ練習");
  await openSheetsPage(pane);
  await pane.getByTestId("sheet-row-フリップ 2 枚").click();
  await drawn(pane);
}

async function storedRanges(pane: Page, sheet = 0): Promise<({ after?: string } | typeof WHOLE)[]> {
  return sheetsOf(await committedProject(pane))[sheet].windows.map((window) => window.range ?? WHOLE);
}

async function optionTexts(pane: Page, testid: string): Promise<string[]> {
  return pane.getByTestId(testid).locator("option").allTextContents();
}

test.describe("分割範囲の窓", () => {
  test("ChoosingARangeInTheWindowFieldChangesItAndGoesBackToFitting", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "split-window-range", project([undefined], { manual: true }));
    try {
      await openSheet(pane);
      await pane.getByTestId("window-row-1").click();
      await drawn(pane);
      expect(sheetsOf(await committedProject(pane))[0].windows[0].manualFrame).toBeDefined();
      expect(await optionTexts(pane, "window-range")).toEqual(["全体（S〜F）", "1（S〜2）", "2（2〜F）"]);
      const before = (await mapState(pane)).undo.count;
      await pane.getByTestId("window-range").selectOption({ label: "2（2〜F）" });
      await drawn(pane);
      expect(await storedRanges(pane)).toEqual([AFTER]);
      expect(sheetsOf(await committedProject(pane))[0].windows[0].manualFrame).toBeUndefined();
      expect(await undoName(pane)).toBe("窓の分割範囲を変える");
      expect((await mapState(pane)).undo.count).toBe(before + 1);
      await expect(pane.getByTestId("page-message")).toContainText("窓を「記号に合わせる」に戻しました");
      await undo(pane);
      expect(await storedRanges(pane)).toEqual([WHOLE]);
    } finally {
      await projects.close();
    }
  });

  test("ACourseWithoutSplitsOffersOnlyTheWholeCourseAndTheFieldIsGrey", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "split-window-plain", project([undefined]));
    try {
      await openSheet(pane);
      await pane.getByTestId("window-row-1").click();
      await drawn(pane);
      await pane.getByTestId("window-course").selectOption({ label: "ふつう" });
      await drawn(pane);
      expect(await optionTexts(pane, "window-range")).toEqual(["全体（S〜F）"]);
      await expect(pane.getByTestId("window-range")).toBeDisabled();
      const stored = sheetsOf(await committedProject(pane))[0].windows[0];
      expect(stored.course).toBe("plain");
      expect(stored.range).toBeUndefined();
    } finally {
      await projects.close();
    }
  });

  test("TheWindowListTitleTagsAndCourseLineNameTheSplitRange", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "split-window-names", project([{}, AFTER, undefined], { restart: true }));
    try {
      await openSheet(pane);
      await expect(pane.locator("[data-testid^=window-row-] .window-row-name")).toHaveText(["フリップ練習・分割範囲 1", "フリップ練習・分割範囲 2", "フリップ練習"]);
      const details = await pane.locator("[data-testid^=window-row-] .window-row-text .muted").allTextContents();
      expect(details.map((detail) => detail.split("・").slice(0, 2).join("・"))).toEqual([expect.stringMatching(/^S〜2・直径 [\d.]+ mm$/), "2〜F・1 から振る"]);
      await expect(pane.getByTestId("window-row-3").locator(".window-row-text")).toHaveCount(0);
      expect(details[0]).toMatch(/・0°$/);
      await expect(pane.getByTestId("course-windows-line")).toHaveText("このコースの窓: 「フリップ 2 枚」の窓 1（0°・分割範囲 1）と窓 2（0°・分割範囲 2）と窓 3（0°）");
      await pane.getByTestId("window-row-2").click();
      await drawn(pane);
      await expect(pane.getByTestId("window-range")).toHaveCount(1);
      await takeScreen(pane, `${browserName}-split-range-window`, pane.getByTestId("map-area"), pane.getByTestId("window-range"));
      await pane.getByTestId("show-map").click();
      await drawn(pane);
      expect((await mapState(pane)).paper).toBe(false);
      const labels: string[] = [];
      for (const number of [1, 2, 3]) {
        await openSheetsPage(pane);
        await pane.getByTestId(`window-row-${number}`).click();
        await drawn(pane);
        await pane.getByTestId("show-map").click();
        await drawn(pane);
        const selected = (await pane.evaluate(() => window.omstrEditorProbe!.windowTags())).filter((tag) => tag.selected);
        labels.push(...selected.map((tag) => tag.text));
      }
      expect(labels).toEqual(["フリップ 2 枚・窓 1・分割範囲 1・0°・記号に合わせる", "フリップ 2 枚・窓 2・分割範囲 2・0°・記号に合わせる", "フリップ 2 枚・窓 3・0°・記号に合わせる"]);
    } finally {
      await projects.close();
    }
  });

  test("AddWindowNamesAndAddsTheYoungestUnplacedRangeThenTheWholeCourse", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "split-window-add", project([]));
    try {
      await openSheet(pane);
      await expect(pane.getByTestId("window-add-title")).toHaveText("＋ 窓（フリップ練習・分割範囲 1）");
      await pane.getByTestId("window-add").click();
      await drawn(pane);
      expect(await storedRanges(pane)).toEqual([{}]);
      await expect(pane.getByTestId("window-add")).toHaveAttribute("title", /^＋ 窓（フリップ練習・分割範囲 2）。/);
      await pane.getByTestId("window-add").click();
      await drawn(pane);
      expect(await storedRanges(pane)).toEqual([{}, AFTER]);
      await expect(pane.getByTestId("window-add")).toHaveAttribute("title", /^＋ 窓（フリップ練習）。/);
      await pane.getByTestId("window-add").click();
      await drawn(pane);
      expect(await storedRanges(pane)).toEqual([{}, AFTER, WHOLE]);
    } finally {
      await projects.close();
    }
  });

  test("TheNoticeGoesAwayWhenEveryRangeHasAWindow", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "split-window-notice", project([undefined]));
    try {
      await openSheet(pane);
      await expect(pane.getByTestId("top-findings")).toHaveText(/・注意 2$/);
      await pane.getByTestId("window-add").click();
      await drawn(pane);
      await pane.getByTestId("window-add").click();
      await drawn(pane);
      await expect(pane.getByTestId("top-findings")).toHaveText(/^検査 警告 \d+$/);
    } finally {
      await projects.close();
    }
  });

  test("ArrangingTheUnplacedRangesMakesOneSheetOpenInThePaperViewAndOneUndoRemovesIt", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "split-window-arrange", project([{}]));
    try {
      await openSplitsPage(pane);
      await expect(pane.getByTestId("splits-arrange")).toHaveText("残りを新しいシートに並べる");
      const before = (await mapState(pane)).undo.count;
      await pane.getByTestId("splits-arrange").click();
      await drawn(pane);
      const sheets = sheetsOf(await committedProject(pane));
      expect(sheets.map((sheet) => sheet.name)).toEqual(["フリップ 2 枚", "フリップ練習 分割範囲"]);
      expect(sheets[1].windows.map((window) => window.range ?? WHOLE)).toEqual([AFTER]);
      const state = await mapState(pane);
      expect(state.stage).toBe(4);
      expect(state.paper).toBe(true);
      expect(state.page.name).toBe("sheets");
      await expect(pane.getByTestId("sheet-name")).toHaveValue("フリップ練習 分割範囲");
      expect(await undoName(pane)).toBe("新しいシートに並べる");
      expect(state.undo.count).toBe(before + 1);
      await enterStage(pane, 2);
      await pane.getByTestId("page-menu").selectOption("splits");
      await drawn(pane);
      await expect(pane.getByTestId("splits-arrange")).toBeDisabled();
      await undo(pane);
      expect(sheetsOf(await committedProject(pane))).toHaveLength(1);
    } finally {
      await projects.close();
    }
  });
});
