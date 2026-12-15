import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { screensDir } from "./support/environment.ts";
import { dragMap, drawn, enterStage, forkedRelayEvent, launchWithProject, mapState, type Point } from "./support/mapPage.ts";
import {
  cc,
  chosenRows,
  clickRow,
  lineEvent,
  maskJson,
  maskList,
  note,
  openWhitePage,
  rowMenuTitles,
  runRowMenu,
  savedMask,
  sectionBounds,
  selectedSection,
  undoName,
  whitePage,
  pressKey,
} from "./support/whitePage.ts";

const SECTIONS_INFO = "マスク区間のところだけ地図を見せ、ほかを白にします。並びで行を選び、⇧ クリックで間も選んでから、ウィンドウかコリドーで見せます。区間を選んで行を ⇧ クリックすると、近い方の端が動きます。地図でレッグを押すと出るカードからも足せます";
const GUIDE_WITHOUT_SECTIONS = "行をクリックして選び、⇧ を押して別の行をクリックすると、間も続けて選べます。選んだ範囲だけ地図を見せ、ほかを白にできます";
const GUIDE_WITH_SECTIONS = "区間の行を押すと、その区間の形と大きさがここに出ます";

function wordingEvent(sections: Parameters<typeof maskJson>[0]) {
  return lineEvent({ count: 9, spacing: 15, name: "言い回し", mask: maskJson(sections) });
}

test.describe("白のページ", () => {
  test("TheWhiteAndSpecialStageListsTheWhiteMapSymbolsNorthLinesAndCustomPages", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-pages", lineEvent());
    try {
      await enterStage(pane, 3);
      const options = await pane.getByTestId("page-menu").locator("option").evaluateAll((list) => list.map((option) => (option as HTMLOptionElement).value));
      for (const name of ["white", "mapSymbols", "northLines", "custom"]) expect(options, name).toContain(name);
      await pane.getByTestId("page-menu").selectOption("white");
      await drawn(pane);
      const state = await mapState(pane);
      expect(state.page.name).toBe("white");
      expect(state.white?.list?.rows.map((row) => row.order)).toEqual(["1", "2", "3", "4", "5"]);
      await expect(pane.getByTestId("mask-sections").getByRole("heading")).toHaveText("マスク区間");
      await expect(pane.getByTestId("mask-edits").getByRole("heading")).toHaveText("手修正");
      await expect(pane.getByTestId("mask-edits-empty")).toHaveText("まだありません");
      for (const name of ["mapSymbols", "northLines", "custom"]) {
        await pane.getByTestId("page-menu").selectOption(name);
        await drawn(pane);
        expect((await mapState(pane)).page.name).toBe(name);
      }
    } finally {
      await projects.close();
    }
  });

  test("TheWhitePageSaysTheOverviewHasNoWhiteOnItsFirstLine", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-overview", forkedRelayEvent());
    try {
      await openWhitePage(pane);
      await expect(pane.getByTestId("white-overview")).toHaveCount(0);
      await expect(pane.locator("[data-testid^=mask-row-]").first()).toBeVisible();
      await pane.evaluate(() => window.omstrEditorTesting!.show("R", true));
      await drawn(pane);
      const overview = pane.getByTestId("white-overview");
      await expect(overview).toHaveText("全体図には白を出しません。代表のバリエーションに戻すと、白を確かめて編集できます");
      const first = await pane.locator("[data-testid=page-body] > *").first().getAttribute("data-testid");
      expect(first, "全体図の断りは先頭の 1 行").toBe("white-overview");
      await expect(pane.locator("[data-testid^=mask-row-]")).toHaveCount(0);
      expect((await whitePage(pane)).list).toBeNull();
    } finally {
      await projects.close();
    }
  });

  test("RowsChosenWithClickAndShiftClickBecomeASectionThatOneUndoRemoves", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-rows", lineEvent());
    try {
      await openWhitePage(pane);
      const list = await maskList(pane);
      expect(list.rows.map((row) => row.order)).toEqual(["1", "2", "3", "4", "5"]);
      expect(list.rows.map((row) => row.code)).toEqual(["31", "32", "33", "34", "35"]);
      expect((await mapState(pane)).lightensWhite).toBe(false);

      await clickRow(pane, 3);
      expect(await chosenRows(pane)).toEqual([3]);
      await clickRow(pane, 1, { shift: true });
      expect(await chosenRows(pane)).toEqual([1, 2, 3]);
      await expect(pane.getByTestId("mask-rows-chosen")).toHaveText("2→4 を選んでいます");
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-white-rows-chosen.png`) });
      await clickRow(pane, 4, { shift: true });
      await expect(pane.getByTestId("mask-rows-chosen")).toHaveText("4→5 を選んでいます");
      await clickRow(pane, 1, { shift: true });
      await expect(pane.getByTestId("mask-rows-clash")).toHaveCount(0);

      await pane.getByTestId("mask-show-window").click();
      await drawn(pane);
      expect(await sectionBounds(pane)).toEqual([[cc(1), cc(3)]]);
      const [section] = (await savedMask(pane))!.sections;
      expect(section.style).toBe("window");
      expect(section.radius).toEqual({ value: 75, unit: "groundMetres" });
      expect(await selectedSection(pane)).toBe(section.id);
      expect(await chosenRows(pane)).toEqual([]);
      expect(await note(pane)).toBe("2→4 をマスク区間にしました（⌘Z で戻ります）");
      expect((await mapState(pane)).message).toBeNull();
      expect(await undoName(pane)).toBe("マスク区間を足す");
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-white-section-added.png`) });

      await pressKey(pane, "ControlOrMeta+z");
      expect((await savedMask(pane))?.sections ?? []).toEqual([]);

      await clickRow(pane, 0);
      await clickRow(pane, 1, { shift: true });
      await pane.getByTestId("mask-show-corridor").click();
      await drawn(pane);
      expect(await sectionBounds(pane)).toEqual([[cc(0), cc(1)]]);
      const [corridor] = (await savedMask(pane))!.sections;
      expect(corridor.style).toBe("corridor");
      expect(corridor.width).toEqual({ value: 100, unit: "groundMetres" });
      expect(await note(pane)).toBe("1→2 をマスク区間にしました（⌘Z で戻ります）");
      await pressKey(pane, "ControlOrMeta+z");
      expect((await savedMask(pane))?.sections ?? []).toEqual([]);
    } finally {
      await projects.close();
    }
  });

  test("AnyRowOfASectionSelectsItAndAClashingRangeCannotBeShown", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-clash", lineEvent());
    try {
      await openWhitePage(pane);
      await clickRow(pane, 1);
      await clickRow(pane, 3, { shift: true });
      await pane.getByTestId("mask-show-window").click();
      await drawn(pane);
      const section = (await savedMask(pane))!.sections[0].id;

      for (const row of [1, 2, 3]) {
        await clickRow(pane, 0);
        await clickRow(pane, row);
        expect(await selectedSection(pane), `行 ${row}`).toBe(section);
        expect(await chosenRows(pane)).toEqual([]);
        expect(await note(pane)).toBeNull();
      }

      await clickRow(pane, 0);
      expect(await selectedSection(pane)).toBeNull();
      await expect(pane.getByTestId("mask-rows-chosen")).toHaveText("1 を選んでいます");
      await clickRow(pane, 1, { shift: true });
      await expect(pane.getByTestId("mask-rows-clash")).toHaveCount(0);
      await clickRow(pane, 2, { shift: true });
      await expect(pane.getByTestId("mask-rows-clash")).toHaveText("2→4 と重なるので見せられません。広げるときは、その区間の行を押してから ⇧ クリックします");
      await expect(pane.getByTestId("mask-show-window")).toBeDisabled();
      await expect(pane.getByTestId("mask-show-corridor")).toBeDisabled();
      expect((await savedMask(pane))!.sections).toHaveLength(1);

      await clickRow(pane, 4);
      await clickRow(pane, 3, { shift: true });
      await pane.getByTestId("mask-show-corridor").click();
      await drawn(pane);
      expect(await sectionBounds(pane)).toEqual([
        [cc(1), cc(3)],
        [cc(3), cc(4)],
      ]);
    } finally {
      await projects.close();
    }
  });

  test("ThePanelChangesTheRangeShapeAndSizeAndNamesTheSectionWhenRefusing", async ({ playwright, browserName }) => {
    const project = lineEvent({ mask: maskJson([{ id: "first", first: 0, last: 1 }, { id: "second", first: 2, last: 3 }]) });
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-panel", project);
    try {
      await openWhitePage(pane);
      await clickRow(pane, 2);
      expect(await selectedSection(pane)).toBe("second");
      await expect(pane.getByTestId("mask-section-title")).toHaveText("3→4");

      await pane.getByTestId("mask-section-終わり").selectOption(cc(4));
      await drawn(pane);
      expect(await sectionBounds(pane)).toEqual([
        [cc(0), cc(1)],
        [cc(2), cc(4)],
      ]);
      expect(await undoName(pane)).toBe("マスク区間の範囲を変える");
      expect(await note(pane)).toBe("3→4 を 3→5 に広げました（⌘Z で戻ります）");
      await pressKey(pane, "ControlOrMeta+z");
      expect(await sectionBounds(pane)).toEqual([
        [cc(0), cc(1)],
        [cc(2), cc(3)],
      ]);

      await clickRow(pane, 2);
      await pane.getByTestId("mask-section-始め").selectOption(cc(0));
      await drawn(pane);
      expect(await sectionBounds(pane)).toEqual([
        [cc(0), cc(1)],
        [cc(1), cc(3)],
      ]);
      expect(await note(pane)).toBe("1→2 に当たるので 2 で止め、3→4 を 2→4 にしました。越えて移すときは「区間」の一覧で選び、つなぐときは片方を消してから広げます");
      expect((await mapState(pane)).message).toBeNull();

      await pane.getByTestId("mask-section-style-corridor").click();
      await drawn(pane);
      await expect(pane.getByTestId("mask-section-size")).toHaveValue("100");
      await pane.getByTestId("length-unit-幅").selectOption("mapMillimetres");
      await drawn(pane);
      expect((await savedMask(pane))!.sections[1].width).toEqual({ value: 10, unit: "mapMillimetres" });
      await pane.getByTestId("mask-section-size").fill("8");
      await pane.getByTestId("mask-section-size").press("Enter");
      await drawn(pane);
      expect(await undoName(pane)).toBe("マスク区間を変える");
      expect((await savedMask(pane))!.sections[1].width).toEqual({ value: 8, unit: "mapMillimetres" });
      await pane.getByTestId("length-unit-幅").selectOption("groundMetres");
      await drawn(pane);
      expect((await savedMask(pane))!.sections[1].width).toEqual({ value: 80, unit: "groundMetres" });

      await pane.getByTestId("mask-section-style-window").click();
      await drawn(pane);
      await expect(pane.getByTestId("mask-section-size")).toHaveValue("75");
      await expect(pane.getByTestId("mask-panel").locator(".form-label").filter({ hasText: "半径" })).toHaveCount(1);

      await pane.getByTestId("white-opacity").fill("60");
      await pane.getByTestId("white-opacity").dispatchEvent("change");
      await drawn(pane);
      expect((await savedMask(pane))!.whiteOpacityPercent).toBe(60);
      await expect(pane.getByTestId("white-opacity-value")).toHaveText("60 %");

      await pane.getByTestId("mask-section-menu").click();
      await pane.getByTestId("mask-section-remove").click();
      await drawn(pane);
      expect((await savedMask(pane))!.sections).toHaveLength(1);
      expect(await note(pane)).toBe("2→4 を消しました（⌘Z で戻ります）");
      expect(await selectedSection(pane)).toBeNull();
      await pressKey(pane, "ControlOrMeta+z");
      expect((await savedMask(pane))!.sections).toHaveLength(2);
      await pressKey(pane, "ControlOrMeta+Shift+z");
      expect((await savedMask(pane))!.sections).toHaveLength(1);
    } finally {
      await projects.close();
    }
  });

  test("TheInfoAndTheGuidesSayWhatTheDesignSays", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-guides", wordingEvent([]));
    try {
      await openWhitePage(pane);
      await expect(pane.getByTestId("mask-guide")).toHaveText(GUIDE_WITHOUT_SECTIONS);
      await pane.getByTestId("info-mask-sections").click();
      await expect(pane.getByTestId("info-note")).toHaveText(SECTIONS_INFO);
    } finally {
      await projects.close();
    }
    const withSection = await launchWithProject(playwright, browserName, "white-guides-section", wordingEvent([{ id: "a", first: 3, last: 5 }]));
    try {
      await openWhitePage(withSection.pane);
      await expect(withSection.pane.getByTestId("mask-guide")).toHaveText(GUIDE_WITH_SECTIONS);
    } finally {
      await withSection.window.close();
    }
  });

  test("ATroubledCourseNamesTheSectionsAboveTheListWithoutAskingToRemoveThemByHand", async ({ playwright, browserName }) => {
    test.slow();
    const cases: [Parameters<typeof maskJson>[0], string][] = [
      [[{ id: "a", first: 2, last: 2 }, { id: "b", first: 2, last: 2 }], "3 の区間が 2 つあるので、このコースは白を出せません。片方を消してください"],
      [[{ id: "a", first: 3, last: 5 }, { id: "b", first: 4, last: 7 }], "4→6 と 5→8 が重なるので、このコースは白を出せません。片方を消すか、範囲を直します"],
      [[{ id: "a", first: 5, last: 3 }], "6→4 の終わりが始めより前にあるので、このコースは白を出せません。範囲を直します"],
      [[{ id: "a", first: 1, last: 2 }, { id: "b", first: "nowhere", last: 6 }], "マスク区間 2 番目の始めか終わりがコースに無いので、このコースは白を出せません"],
      [[{ id: "a", first: 1, last: 2 }], ""],
    ];
    for (const [index, [sections, notice]] of cases.entries()) {
      const { window: projects, pane } = await launchWithProject(playwright, browserName, `white-trouble-${index}`, wordingEvent(sections));
      try {
        await openWhitePage(pane);
        expect((await maskList(pane)).troubles).toEqual(notice === "" ? [] : [notice]);
        const shown = pane.getByTestId("mask-trouble");
        if (notice === "") await expect(shown).toHaveCount(0);
        else {
          await expect(shown).toHaveText(notice);
          const order = await pane.getByTestId("mask-sections").evaluate((box) => [...box.children].map((child) => (child as HTMLElement).dataset.testid ?? child.className));
          expect(order.indexOf("mask-trouble"), "知らせは並びの上").toBeLessThan(order.indexOf("mask-list"));
        }
      } finally {
        await projects.close();
      }
    }
  });

  test("ShiftClickOnAReversedSectionAndACarriedClashSayHowToGoOn", async ({ playwright, browserName }) => {
    const reversed = await launchWithProject(playwright, browserName, "white-reversed", wordingEvent([{ id: "a", first: 5, last: 3 }]));
    try {
      await openWhitePage(reversed.pane);
      await reversed.pane.getByTestId("mask-shape-a").click();
      await drawn(reversed.pane);
      expect(await selectedSection(reversed.pane)).toBe("a");
      await clickRow(reversed.pane, 1, { shift: true });
      expect(await note(reversed.pane)).toBe("6→4 は始めと終わりが逆です。「区間」の一覧で直します");
    } finally {
      await reversed.window.close();
    }
    const carried = await launchWithProject(playwright, browserName, "white-carried", wordingEvent([{ id: "a", first: 0, last: 2 }, { id: "b", first: 4, last: 5 }]));
    try {
      await openWhitePage(carried.pane);
      await clickRow(carried.pane, 4);
      const before = await savedMask(carried.pane);
      await carried.pane.getByTestId("mask-section-終わり").selectOption(cc(1));
      await drawn(carried.pane);
      expect(await note(carried.pane)).toBe("1→3 と重なるので、5→6 を移せません");
      expect(await savedMask(carried.pane)).toEqual(before);
    } finally {
      await carried.window.close();
    }
  });

  test("TheRowMenuSelectsOrRemovesEachSectionOfTheRowAndShowsTheChosenRows", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-row-menu", wordingEvent([{ id: "a", first: 1, last: 3 }, { id: "b", first: 3, last: 5 }]));
    try {
      await openWhitePage(pane);
      expect(await rowMenuTitles(pane, 3)).toEqual(["2→4 を選ぶ", "2→4 を消す", "4→6 を選ぶ", "4→6 を消す"]);
      expect(await rowMenuTitles(pane, 7)).toEqual([]);
      await clickRow(pane, 6);
      await clickRow(pane, 7, { shift: true });
      expect(await rowMenuTitles(pane, 7)).toEqual(["ウィンドウで見せる", "コリドーで見せる"]);
      await runRowMenu(pane, 3, "4→6 を消す");
      expect((await savedMask(pane))!.sections.map((section) => section.id)).toEqual(["a"]);
      expect(await note(pane)).toBe("4→6 を消しました（⌘Z で戻ります）");
      await runRowMenu(pane, 2, "2→4 を選ぶ");
      expect(await selectedSection(pane)).toBe("a");
    } finally {
      await projects.close();
    }
  });

  test("TheModelListsNoticesForAddWhiteEditsOverTheSections", async ({ playwright, browserName }) => {
    const project = lineEvent({ mask: maskJson([{ id: "w", first: 0, last: 1 }, { id: "k", first: 3, last: 4, style: "corridor" }]) });
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-notices", project);
    try {
      await openWhitePage(pane);
      await expect(pane.getByTestId("mask-notice")).toHaveCount(0);
      await pane.getByTestId("mask-draw").click();
      await pane.getByTestId("mask-draw-addWhite-circle").click();
      await drawn(pane);
      await dragCircle(pane, { x: 30, y: -30 }, 10);
      await expect(pane.getByTestId("mask-notice")).toHaveText([
        "Plain: 白を足す手修正が、マスク区間のコントロールの位置を白くしています",
        "Plain: 白を足す手修正が、マスク区間の見える領域（window は R、コリドーは W/2 の内側）を白くしています",
        "Plain: 白を足す手修正が、マスク区間の外のレッグとコントロールを守る距離の内側を白くしています",
      ]);
      await pane.getByTestId("mask-notice").first().click();
      await drawn(pane);
      expect((await whitePage(pane)).edits.at(-1)?.selected).toBe(true);
      await pressKey(pane, "ControlOrMeta+z");
      await expect(pane.getByTestId("mask-notice")).toHaveCount(0);
    } finally {
      await projects.close();
    }
    const bare = await launchWithProject(playwright, browserName, "white-no-sections", lineEvent());
    try {
      await openWhitePage(bare.pane);
      await bare.pane.getByTestId("mask-draw").click();
      await bare.pane.getByTestId("mask-draw-addWhite-circle").click();
      await drawn(bare.pane);
      await dragCircle(bare.pane, { x: 30, y: -30 }, 10);
      expect((await mapState(bare.pane)).message?.text).toBe("このコースにはマスク区間がありません。手修正は残りますが、マスク区間を足すまで白は出ません");
      expect((await savedMask(bare.pane))?.edits).toHaveLength(1);
    } finally {
      await bare.window.close();
    }
  });

  test("TheCourseRowsBecomeASectionFromThePanelButtonsAndThePanelMenuRemovesIt", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-panel-buttons", lineEvent());
    try {
      await openWhitePage(pane);
      expect((await savedMask(pane))?.sections ?? []).toEqual([]);
      await expect(pane.locator("[data-testid^=mask-section-add]")).toHaveCount(0);
      await expect(pane.getByTestId("mask-guide")).toBeVisible();
      await expect(pane.getByTestId("mask-row-0")).toBeVisible();
      await clickRow(pane, 0);
      expect(await chosenRows(pane)).toEqual([0]);
      await expect(pane.locator("[data-testid^=mask-show-]")).toHaveText(["ウィンドウで見せる", "コリドーで見せる"]);
      await pane.getByTestId("mask-show-window").click();
      await drawn(pane);
      const sections = (await savedMask(pane))!.sections;
      expect(sections).toHaveLength(1);
      expect(await selectedSection(pane)).toBe(sections[0].id);
      await expect(pane.getByTestId("mask-section-menu")).toBeVisible();
      await expect(pane.locator("[data-testid^=mask-section-add]")).toHaveCount(0);
      await pane.getByTestId("mask-section-menu").click();
      await pane.getByTestId("mask-section-remove").click();
      await drawn(pane);
      expect((await savedMask(pane))!.sections).toHaveLength(0);
    } finally {
      await projects.close();
    }
  });

  test("TheEditRowMenuMovesUpAndDownAndRemovesWithTheEndsDisabled", async ({ playwright, browserName }) => {
    const edits = [
      { id: "edit-a", operation: "removeWhite", shape: { circle: { center: { x: 20, y: -10 }, radius: 4 } } },
      { id: "edit-b", operation: "removeWhite", shape: { circle: { center: { x: 40, y: -10 }, radius: 4 } } },
    ];
    const project = lineEvent({ mask: maskJson([{ id: "w", first: 0, last: 1 }], edits) });
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-edit-menu", project);
    try {
      await openWhitePage(pane);
      await expect(pane.locator("[data-testid^=mask-edit-menu-]")).toHaveCount(2);
      await pane.getByTestId("mask-edit-menu-1").click();
      await expect(pane.locator("[data-testid=mask-edit-menu-1] ~ .row-menu-items button")).toHaveText(["上へ", "下へ", "消す"]);
      await expect(pane.getByTestId("mask-edit-up-1")).toBeDisabled();
      await expect(pane.getByTestId("mask-edit-down-1")).toBeEnabled();
      await pane.getByTestId("mask-edit-menu-1").click();
      await pane.getByTestId("mask-edit-menu-2").click();
      await expect(pane.getByTestId("mask-edit-up-2")).toBeEnabled();
      await expect(pane.getByTestId("mask-edit-down-2")).toBeDisabled();
      await pane.getByTestId("mask-edit-menu-2").click();

      await pane.getByTestId("mask-edit-menu-1").click();
      await pane.getByTestId("mask-edit-down-1").click();
      await drawn(pane);
      expect((await savedMask(pane))!.edits.map((edit) => edit.id)).toEqual(["edit-b", "edit-a"]);
      await pane.getByTestId("mask-edit-menu-1").click();
      await pane.getByTestId("mask-edit-remove-1").click();
      await drawn(pane);
      expect((await savedMask(pane))!.edits.map((edit) => edit.id)).toEqual(["edit-a"]);

      await pane.getByTestId("mask-edit-select-1").click();
      await drawn(pane);
      expect((await whitePage(pane)).edits[0].selected).toBe(true);
      await expect(pane.getByTestId("mask-edit-1")).toHaveClass(/selected/);
    } finally {
      await projects.close();
    }
  });

  test("TheWhiteOpacityAndKeepClearExplanationsOpenFromTheirInfoButtons", async ({ playwright, browserName }) => {
    const project = lineEvent({ mask: maskJson([{ id: "w", first: 0, last: 1 }]) });
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-info", project);
    try {
      await openWhitePage(pane);
      await pane.getByTestId("info-white-opacity").click();
      expect((await mapState(pane)).page.openInfo).toBe("white-opacity");
      await expect(pane.getByTestId("info-note")).toHaveText("白の不透明さです");
      await pane.getByTestId("info-keep-clear").click();
      expect((await mapState(pane)).page.openInfo).toBe("keep-clear");
      await expect(pane.getByTestId("info-note")).toHaveText("マスク区間の外のレッグを、この距離まで白から守ります。");
      await pane.getByTestId("white-content-mapWithoutHiddenSymbols").click();
      await drawn(pane);
      await pane.getByTestId("info-white-opacity-reduced").click();
      await expect(pane.getByTestId("info-note")).toHaveText("白で隠した記号をどれだけ消すかです");

      const unit = pane.getByTestId("length-unit-守る距離");
      const unitBox = (await unit.boundingBox())!;
      const settingsBox = (await pane.getByTestId("white-settings").boundingBox())!;
      expect(unitBox.x + unitBox.width, "守る距離の単位が箱の中に収まる").toBeLessThanOrEqual(settingsBox.x + settingsBox.width + 0.5);
      expect(await unit.evaluate((select) => (select as HTMLSelectElement).scrollWidth <= (select as HTMLSelectElement).clientWidth + 1)).toBe(true);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-white-settings.png`) });
    } finally {
      await projects.close();
    }
  });

  test("TheWhitePageLinksToTheMapSymbolsPage", async ({ playwright, browserName }) => {
    const project = lineEvent({ mask: maskJson([{ id: "w", first: 0, last: 1 }], [], { whiteContent: "mapWithoutHiddenSymbols" }) });
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-link", project);
    try {
      await openWhitePage(pane);
      await expect(pane.getByTestId("white-ocad")).toHaveText("OCAD の書き出しでは、白の部分を白で塗ります");
      await expect(pane.getByTestId("white-list-empty-text")).toHaveText("白で隠す記号がまだ無いので、白の部分は元の地図と同じに見えます");
      await pane.getByTestId("white-open-map-symbols").click();
      await drawn(pane);
      expect((await mapState(pane)).page.name).toBe("mapSymbols");
    } finally {
      await projects.close();
    }
  });

  test("TheSizeOfASectionInSymbolMillimetresFollowsTheCourseSymbolSize", async ({ playwright, browserName }) => {
    const radius = { value: 6, unit: "printMillimetresScaledLikeCourseSymbols" };
    const project = lineEvent({ mask: maskJson([{ id: "w", first: 0, last: 1, radius }]), course: { printScale: 4000, symbolSizePercent: 80 } });
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-symbol-size", project);
    try {
      await openWhitePage(pane);
      await clickRow(pane, 0);
      await expect(pane.getByTestId("mask-section-size")).toHaveValue("6");
      await pane.getByTestId("length-unit-半径").selectOption("groundMetres");
      await drawn(pane);
      const factorAtFourThousand = 1.2;
      const printedMillimetres = 6 * factorAtFourThousand * 0.8;
      const groundMetres = (printedMillimetres * 4000) / 1000;
      const converted = (await savedMask(pane))!.sections[0].radius;
      expect(converted.unit).toBe("groundMetres");
      expect(converted.value).toBeCloseTo(groundMetres, 6);
      await expect(pane.getByTestId("mask-section-size")).toHaveValue("23.04");
    } finally {
      await projects.close();
    }
  });
});

async function dragCircle(pane: Page, centre: Point, radius: number): Promise<void> {
  await dragMap(pane, centre, { x: centre.x + radius, y: centre.y });
  await drawn(pane);
}
