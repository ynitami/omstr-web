import { expect, test, type Page } from "@playwright/test";
import { takeScreen } from "./support/screens.ts";
import { clickMap, closeCard, committedProject, drawn, enterStage, launchWithProject, mapState, moveCardOffTheMap } from "./support/mapPage.ts";
import { sheetsOf } from "./support/sheetPage.ts";
import { chooseCourse, EXCHANGE, FLIP, openSplitsPage, spot, splitProject, storedSplit, storedSplits, undo, undoName, type SplitCourseSpec } from "./support/splits.ts";

const FLIP_SPLIT_AT_32: SplitCourseSpec = { ...FLIP, splits: ["flip-b"] };
const ONE_SHEET = (range: { after?: string } | undefined, more: ({ after?: string } | undefined)[] = []) => [
  { id: "sheet-flip", name: "フリップ 2 枚", drawsTitle: false, windows: [range, ...more].map((each, index) => ({ id: `window-${index + 1}`, course: "flip", at: { x: 70 + index * 100, y: 100 }, ...(each ? { range: each } : {}) })) },
];

async function openControlsPage(pane: Page, course = "フリップ練習"): Promise<void> {
  await enterStage(pane, 2);
  await chooseCourse(pane, course);
  await pane.getByTestId("page-menu").selectOption("controls");
  await drawn(pane);
}

async function cardOf(pane: Page, id: string, course = "フリップ練習"): Promise<void> {
  await openControlsPage(pane, course);
  await pane.getByTestId(`control-row-${id}`).click();
  await drawn(pane);
  await expect(pane.getByTestId("map-card")).toBeVisible();
}

async function cardOnTheMap(pane: Page, at: { x: number; y: number }): Promise<void> {
  await closeCard(pane);
  await clickMap(pane, at);
  await expect(pane.getByTestId("map-card")).toBeVisible();
}

test.describe("分割範囲", () => {
  test("TheCardCheckboxSplitsTheCourseReachesTheSavedFileAndOneUndoRemovesIt", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "split-card", splitProject([FLIP, EXCHANGE]));
    try {
      await cardOf(pane, "flip-b");
      await expect(pane.getByTestId("card-split")).toHaveCount(1);
      const before = (await mapState(pane)).undo.count;
      await pane.getByTestId("card-split").click();
      await drawn(pane);
      expect(await storedSplits(pane)).toEqual(["flip-b"]);
      expect(await undoName(pane)).toBe("分け目を入れる");
      expect((await mapState(pane)).undo.count).toBe(before + 1);
      expect(await storedSplit(pane, "flip-b")).toEqual({ numbering: "continuing", startMark: "start" });
      await expect(pane.getByTestId("card-split-explanation")).toHaveText("このコースだけの設定です。この後は分割範囲 2 で、印と番号は「分割範囲」で決めます");
      await takeScreen(pane, `${browserName}-split-card`, pane.getByTestId("card-split"), pane.getByTestId("card-split-explanation"));
      await pane.getByTestId("card-split-detail").click();
      await drawn(pane);
      expect((await mapState(pane)).page.name).toBe("splits");
      await undo(pane);
      expect(await storedSplits(pane)).toEqual([]);
      expect(await committedProject(pane)).not.toContain('"split"');
    } finally {
      await projects.close();
    }
  });

  test("TheCheckboxIsMissingOnTheStartTheFinishAndAllControlsAndGreyAtTheOpenEndsOfACourse", async ({ playwright, browserName }) => {
    const courses: SplitCourseSpec[] = [
      { id: "flip", name: "フリップ練習", visits: ["s", "a", "b", "f"] },
      { id: "open-end", name: "ゴール無し", visits: ["s", "a", "b"] },
      { id: "open-start", name: "スタート無し", visits: ["a", "b", "f"] },
    ];
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "split-ends", splitProject(courses));
    try {
      await cardOf(pane, "flip-s");
      await expect(pane.getByTestId("card-split")).toHaveCount(0);
      await cardOf(pane, "flip-f");
      await expect(pane.getByTestId("card-split")).toHaveCount(0);
      await cardOf(pane, "flip-a");
      await expect(pane.getByTestId("card-split")).toBeEnabled();
      await expect(pane.getByTestId("card-split")).not.toBeChecked();

      await openControlsPage(pane, "スタート無し");
      await cardOnTheMap(pane, spot("s"));
      await expect(pane.getByTestId("card-title")).toHaveText("スタート S1（このコースに無い）");
      await expect(pane.getByTestId("card-split")).toHaveCount(0);

      await cardOf(pane, "open-end-b", "ゴール無し");
      await expect(pane.getByTestId("card-split")).toBeDisabled();
      await expect(pane.getByTestId("card-split-section").locator("label")).toHaveAttribute("title", "後ろにコントロールかゴールを足すと、ここで分けられます");

      await cardOf(pane, "open-start-a", "スタート無し");
      await expect(pane.getByTestId("card-split")).toBeDisabled();
      await expect(pane.getByTestId("card-split-section").locator("label")).toHaveAttribute("title", "前にスタートかコントロールを足すと、ここで分けられます");
      const before = await committedProject(pane);
      await pane.getByTestId("card-split").click({ force: true });
      await drawn(pane);
      expect(await committedProject(pane)).toBe(before);
    } finally {
      await projects.close();
    }
  });

  test("ARepeatedControlNamesItsOrderAndARepeatedMapExchangeNamesItsSecondVisitInTheCardTitle", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "split-titles", splitProject([FLIP, EXCHANGE]));
    try {
      const titles: [string, string, string][] = [
        ["flip-a", "フリップ練習", "コントロール 31（順 1）"],
        ["flip-a-2", "フリップ練習", "コントロール 31（順 4）"],
        ["flip-b", "フリップ練習", "コントロール 32"],
        ["exchange-m", "交換", "地図交換 M1"],
        ["exchange-m-2", "交換", "地図交換 M1（2 回目）"],
      ];
      for (const [id, course, title] of titles) {
        await cardOf(pane, id, course);
        await expect(pane.getByTestId("card-title"), id).toHaveText(title);
      }
    } finally {
      await projects.close();
    }
  });

  test("AMapExchangeThatIsNotSplitTellsTheSetterItPrintsOnOneSheet", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "split-exchange-note", splitProject([FLIP, EXCHANGE]));
    try {
      await cardOf(pane, "flip-m");
      await expect(pane.getByTestId("card-split-note")).toHaveText("地図交換を置いても、ここで分けないと 1 枚で刷られます");
      await cardOf(pane, "flip-b");
      await expect(pane.getByTestId("card-split-note")).toHaveCount(0);
      await cardOf(pane, "flip-m");
      await pane.getByTestId("card-split").click();
      await drawn(pane);
      await expect(pane.getByTestId("card-split-note")).toHaveCount(0);
      expect((await storedSplit(pane, "flip-m"))?.startMark).toBe("mapExchange");
    } finally {
      await projects.close();
    }
  });

  test("ForksAndSplitsGreyEachOtherOutWithTheirReasons", async ({ playwright, browserName }) => {
    const courses: SplitCourseSpec[] = [
      { id: "flip", name: "フリップ練習", visits: ["s", "a", "b", "c", "f"], splits: ["flip-b"] },
      { id: "forked", name: "分岐", visits: ["s", "a", "c", "f"], forkAt: 2 },
    ];
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "split-forks", splitProject(courses));
    try {
      await openControlsPage(pane);
      await closeCard(pane);
      await moveCardOffTheMap(pane);
      await clickMap(pane, spot("a"), { button: "right" });
      const fork = pane.getByTestId("map-menu-item").filter({ has: pane.locator(".label", { hasText: /^後に新しい分岐/ }) });
      await expect(fork).toBeDisabled();
      await expect(fork).toHaveAttribute("title", "分割範囲のあるコースには分岐を入れられません");
      await pane.keyboard.press("Escape");
      await drawn(pane);
      await openSplitsPage(pane);
      await expect(pane.getByTestId("splits-summary")).toHaveText(/^フリップ練習・2 つ・コース全体 /);

      await cardOf(pane, "forked-a", "分岐");
      await expect(pane.getByTestId("card-split")).toBeDisabled();
      await expect(pane.getByTestId("card-split-section").locator("label")).toHaveAttribute("title", "分岐のあるコースは分けられません");
      await openSplitsPage(pane, "分岐");
      await expect(pane.getByTestId("splits-forked")).toHaveText("分岐のあるコースは分けられません");
    } finally {
      await projects.close();
    }
  });

  test("TheOutlineRowOpensTheSplitsPageAndAForkedCourseOnlyPointsToTheForksPage", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "split-outline", splitProject([FLIP, EXCHANGE]));
    try {
      await enterStage(pane, 2);
      await chooseCourse(pane, "フリップ練習");
      await pane.getByTestId("outline-page-splits").click();
      await drawn(pane);
      expect((await mapState(pane)).page.name).toBe("splits");
      await expect(pane.getByTestId("splits-forked")).toHaveCount(0);
      await expect(pane.getByTestId("splits-empty")).toHaveText("コントロールのカードの「ここでコースを分ける」で、コースをいくつかの分割範囲に分けます。分割範囲は段階 4 のシートの窓に入れて刷ります。");
    } finally {
      await projects.close();
    }
  });

  test("AForkedCourseShowsOnlyTheReasonAndTheWayToTheForksPageOnTheSplitsPage", async ({ playwright, browserName }) => {
    const courses: SplitCourseSpec[] = [
      { id: "flip", name: "フリップ練習", visits: ["s", "a", "b", "c", "f"] },
      { id: "forked", name: "分岐", visits: ["s", "a", "c", "f"], forkAt: 2 },
    ];
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "split-forked-page", splitProject(courses));
    try {
      await openSplitsPage(pane, "分岐");
      const shown = await pane.locator("[data-testid^=splits-]").evaluateAll((items) => items.map((item) => (item as HTMLElement).dataset.testid));
      expect(shown).toEqual(["splits-forked", "splits-open-forks"]);
      await pane.getByTestId("splits-open-forks").click();
      await drawn(pane);
      const state = await mapState(pane);
      expect(state.page.name).toBe("forks");
      expect(state.stage).toBe(2);
    } finally {
      await projects.close();
    }
  });

  test("ThePageChangesTheStartMarkAndNumberingIntoTheSavedFile", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "split-page-marks", splitProject([FLIP_SPLIT_AT_32, EXCHANGE]));
    try {
      await openSplitsPage(pane);
      await expect(pane.locator("[data-testid^=splits-range-] .ends")).toHaveText(["S〜2", "2〜F"]);
      await expect(pane.getByTestId("splits-point-2").locator(".section-caption, h3, h4").first()).toContainText("分け目 2（32）");
      await expect(pane.getByTestId("splits-summary")).toHaveText(/^フリップ練習・2 つ・コース全体 \d+\.\d\d km$/);
      await pane.getByTestId("splits-mark-2-1").click();
      await drawn(pane);
      expect(await undoName(pane)).toBe("始まりの印を変える");
      await pane.getByTestId("splits-numbering-2-1").click();
      await drawn(pane);
      expect(await undoName(pane)).toBe("番号の振り方を変える");
      expect(await storedSplit(pane, "flip-b")).toEqual({ numbering: "restarting", startMark: "mapExchange" });
      await expect(pane.getByTestId("splits-end-note-2")).toHaveText("分割範囲 1 の終わりの 2 は、どちらでも番号つきの円で描きます");
      await expect(pane.getByTestId("splits-numbering-note-2")).toHaveText("1 から振るのは窓の中だけです。定義表とコースの PDF は 3 からのままです");
      await expect(pane.getByTestId("splits-numbering-2-0")).toHaveText("続けて振る（3 から）");
    } finally {
      await projects.close();
    }
  });

  test("StoppingASplitOnThePageMovesItsWindowsToTheWholeCourse", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "split-stop", splitProject([FLIP_SPLIT_AT_32, EXCHANGE], ONE_SHEET({})));
    try {
      await openSplitsPage(pane);
      await expect(pane.locator("[data-testid^=splits-point-menu-]")).toHaveCount(1);
      await pane.getByTestId("splits-point-menu-2").click();
      await pane.getByTestId("splits-point-stop-2").click();
      await drawn(pane);
      expect(await undoName(pane)).toBe("分け目をやめる");
      expect(sheetsOf(await committedProject(pane))[0].windows.map((window) => window.range ?? "全体")).toEqual(["全体"]);
    } finally {
      await projects.close();
    }
  });

  test("PrintTargetsNameTheSheetAndWindowOrSayTheRangeIsOnNoSheet", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "split-targets", splitProject([FLIP_SPLIT_AT_32, EXCHANGE], ONE_SHEET(undefined, [{}])));
    try {
      await openSplitsPage(pane);
      await expect(pane.locator("[data-testid^=splits-target-1-]")).toHaveText(["フリップ 2 枚・窓 2 ›"]);
      await expect(pane.locator("[data-testid^=splits-target-2-]")).toHaveCount(0);
      await expect(pane.locator("[data-testid^=splits-unplaced-]")).toHaveCount(1);
      await expect(pane.getByTestId("splits-unplaced-2")).toHaveText("どのシートにも無い");
      await expect(pane.getByTestId("splits-arrange")).toHaveText("残りを新しいシートに並べる");
      await expect(pane.getByTestId("splits-stage-four")).toHaveCount(0);
      await takeScreen(pane, `${browserName}-splits-page`, pane.getByTestId("splits-ranges"));
      await pane.getByTestId("splits-target-1-フリップ 2 枚・窓 2").click();
      await drawn(pane);
      const state = await mapState(pane);
      expect(state.stage).toBe(4);
      expect(state.paper).toBe(true);
      expect(state.selectedWindow).toBe("window-2");
    } finally {
      await projects.close();
    }
  });

  test("ARangeOnNoSheetIsANoticeInTheFindingsAndTheTopBarAndLeadsToThePage", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "split-notice", splitProject([FLIP_SPLIT_AT_32, EXCHANGE]));
    try {
      await enterStage(pane, 4);
      await chooseCourse(pane, "交換");
      await expect(pane.getByTestId("top-findings")).toHaveText(/・注意 2$/);
      await pane.getByTestId("outline-findings").click();
      await drawn(pane);
      const notices = pane.getByTestId("finding-row").filter({ has: pane.getByTestId("finding-heading").getByText(/^注意・/) });
      await expect(notices.getByTestId("finding-heading")).toHaveText(["注意・フリップ練習の分割範囲 1 がどのシートにも入っていません", "注意・フリップ練習の分割範囲 2 がどのシートにも入っていません"]);
      await expect(notices.getByTestId("finding-courses")).toHaveText(["コース フリップ練習 で", "コース フリップ練習 で"]);
      await expect(notices.getByTestId("finding-destination")).toHaveText(["分割範囲を見る →", "分割範囲を見る →"]);
      await notices.nth(1).getByTestId("finding-destination").click();
      await drawn(pane);
      const state = await mapState(pane);
      expect(state.stage).toBe(2);
      expect(state.page.name).toBe("splits");
      expect(state.course).toBe("flip");
    } finally {
      await projects.close();
    }
  });

  test("TheMoveButtonMovesTheSplitAndItsWindowFollows", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "split-move", splitProject([FLIP_SPLIT_AT_32, EXCHANGE], ONE_SHEET({ after: "flip-b" })));
    try {
      await openSplitsPage(pane);
      await expect(pane.getByTestId("splits-move-2-back")).toHaveText("← 1（31） へ");
      await expect(pane.getByTestId("splits-move-2-forward")).toHaveText("M1（地図交換） へ →");
      await pane.getByTestId("splits-move-2-forward").click();
      await drawn(pane);
      expect(await storedSplits(pane)).toEqual(["flip-m"]);
      expect(await undoName(pane)).toBe("分け目を移す");
      expect(sheetsOf(await committedProject(pane))[0].windows.map((window) => window.range)).toEqual([{ after: "flip-m" }]);
    } finally {
      await projects.close();
    }
  });

  test("TheMapMenuItemChecksAndSplitsTheCourse", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "split-menu", splitProject([FLIP, EXCHANGE]));
    try {
      await openControlsPage(pane);
      const item = pane.getByTestId("map-menu-item").filter({ has: pane.locator(".label", { hasText: /^ここでコースを分ける$/ }) });
      await clickMap(pane, spot("c"), { button: "right" });
      await expect(item).not.toHaveAttribute("aria-checked", "true");
      await item.click();
      await drawn(pane);
      expect(await storedSplits(pane)).toEqual(["flip-c"]);
      await closeCard(pane);
      await clickMap(pane, spot("c"), { button: "right" });
      await expect(item).toHaveAttribute("aria-checked", "true");
    } finally {
      await projects.close();
    }
  });

  test("TheControlListShowsTheDividerUnderTheSplitRowAndTheInsertionMarkBelowIt", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "split-divider", splitProject([FLIP_SPLIT_AT_32, EXCHANGE]));
    try {
      await cardOf(pane, "flip-b");
      const marks = await pane.locator("[data-testid=control-list] > [data-testid^=control-list-]").evaluateAll((items) => items.map((item) => (item as HTMLElement).dataset.testid));
      expect(marks).toEqual(["control-list-split-2", "control-list-insertion"]);
      await expect(pane.getByTestId("control-list-split-2")).toHaveText("分割範囲 2");
      await takeScreen(pane, `${browserName}-split-tags-and-control-list`, pane.getByTestId("map-area"), pane.getByTestId("control-list-split-2"));
      await expect(pane.getByTestId("control-list-insertion")).toHaveAttribute("title", "次に足す位置: 32 の後（分割範囲 2 の始め）");
      await pane.getByTestId("control-row-flip-c").click();
      await drawn(pane);
      await expect(pane.getByTestId("control-list-insertion")).toHaveAttribute("title", "次に足す位置: 33 の後");
    } finally {
      await projects.close();
    }
  });

  test("TheRangesEndAtTheSplitControlsAndTheirTitlesFollowTheSwiftText", async ({ playwright, browserName }) => {
    const course: SplitCourseSpec = { ...FLIP, splits: ["flip-m", "flip-a-2"] };
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "split-ranges", splitProject([course, EXCHANGE], ONE_SHEET({ after: "flip-m" })));
    try {
      await openSplitsPage(pane);
      await expect(pane.locator("[data-testid^=splits-range-]")).toHaveCount(3);
      await expect(pane.locator("[data-testid^=splits-range-] .split-range-tag")).toHaveText(["分割範囲 1", "分割範囲 2", "分割範囲 3"]);
      await expect(pane.locator("[data-testid^=splits-range-] .ends")).toHaveText(["S〜M1", "M1〜4", "4〜F"]);
      await expect(pane.getByTestId("splits-unplaced-1")).toHaveText("どのシートにも無い");
      await expect(pane.locator("[data-testid^=splits-target-2-]")).toHaveText(["フリップ 2 枚・窓 1 ›"]);
      await expect(pane.getByTestId("splits-unplaced-3")).toHaveText("どのシートにも無い");
      await expect(pane.locator("[data-testid^=splits-point-]:not([data-testid^=splits-point-menu-]):not([data-testid^=splits-point-stop-])")).toHaveCount(2);
      await expect(pane.getByTestId("splits-end-note-2")).toHaveText("分割範囲 1 の終わりの M1 は、どちらでも番号の無い円で描きます");
      await expect(pane.getByTestId("splits-end-note-3")).toHaveText("分割範囲 2 の終わりの 4 は、どちらでも番号つきの円で描きます");
      await cardOf(pane, "flip-a-2");
      await expect(pane.getByTestId("card-title")).toHaveText("コントロール 31（順 4）");
      await expect(pane.getByTestId("card-split-explanation")).toHaveText("このコースだけの設定です。この後は分割範囲 3 で、印と番号は「分割範囲」で決めます");
    } finally {
      await projects.close();
    }
  });
});
