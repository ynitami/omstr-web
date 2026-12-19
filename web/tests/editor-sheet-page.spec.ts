import { expect, test, type Page } from "@playwright/test";
import { takeScreen } from "./support/screens.ts";
import { committedProject, drawn, launchWithProject, mapState, syntheticEvent } from "./support/mapPage.ts";
import { openSheetOnPaper, openSheetsPage, PAPER_CONTROLS, PAPER_COURSES, paperProject, sheetsOf } from "./support/sheetPage.ts";

async function undo(pane: Page): Promise<void> {
  await pane.getByTestId("map-canvas").focus();
  await pane.keyboard.press("ControlOrMeta+z");
  await drawn(pane);
}

async function chooseMenu(pane: Page, menu: string, item: string): Promise<void> {
  await pane.getByTestId(menu).click();
  await pane.getByTestId(item).click();
  await drawn(pane);
}

async function commitField(pane: Page, testid: string, text: string): Promise<void> {
  const field = pane.getByTestId(testid);
  await field.fill(text);
  await field.press("Enter");
  await drawn(pane);
}

test.describe("シートのページ", () => {
  test("TheSheetPlusAddsAnOpenSheetAndOnlyTheOpenRowShowsItsSettings", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "sheet-plus", paperProject([]));
    try {
      await openSheetsPage(pane);
      await expect(pane.getByTestId("sheets-empty")).toHaveText("シートは 1 枚の紙に地図の窓を並べて刷ります");
      await pane.getByTestId("sheet-add").click();
      await drawn(pane);
      await pane.getByTestId("sheet-add").click();
      await drawn(pane);
      const sheets = sheetsOf(await committedProject(pane));
      expect(sheets.map((sheet) => sheet.name)).toEqual(["シート 1", "シート 2"]);
      expect((await mapState(pane)).paper).toBe(true);
      await expect(pane.getByTestId("sheet-name")).toHaveCount(1);
      await expect(pane.getByTestId("sheet-name")).toHaveValue("シート 2");
      await expect(pane.locator("[data-testid^=sheet-menu-]")).toHaveCount(2);

      await pane.getByTestId("sheet-row-シート 1").click();
      await drawn(pane);
      await expect(pane.getByTestId("sheet-name")).toHaveCount(1);
      await expect(pane.getByTestId("sheet-name")).toHaveValue("シート 1");

      await pane.getByTestId("sheet-menu-シート 1").click();
      await expect(pane.locator("[data-testid=sheet-delete]:visible")).toHaveText(["シートを消す"]);
      await pane.locator("[data-testid=sheet-delete]:visible").click();
      await drawn(pane);
      expect(sheetsOf(await committedProject(pane)).map((sheet) => sheet.id)).toEqual([sheets[1].id]);
    } finally {
      await projects.close();
    }
  });

  test("TheWindowMenuMovesAndRemovesWithTheEndsDisabledAndTheSelectedWindowIsAForm", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "sheet-window-menu", paperProject([]));
    try {
      await openSheetsPage(pane);
      await pane.getByTestId("sheet-add").click();
      await drawn(pane);
      await pane.getByTestId("window-add").click();
      await drawn(pane);
      await pane.getByTestId("window-add").click();
      await drawn(pane);
      const [first, second] = sheetsOf(await committedProject(pane))[0].windows.map((window) => window.id);
      await pane.getByTestId("window-row-1").click();
      await drawn(pane);
      await pane.getByTestId("window-menu").click();
      await expect(pane.locator(".row-menu[open] [role=menuitem]")).toHaveText(["上へ", "下へ", "窓を消す"]);
      await takeScreen(pane, `${browserName}-sheet-window-menu`, pane.locator(".row-menu[open] .row-menu-items"));
      expect(await pane.locator(".row-menu[open] [role=menuitem]").evaluateAll((items) => items.map((item) => !(item as HTMLButtonElement).disabled))).toEqual([false, true, true]);
      await pane.getByTestId("window-menu").click();
      await pane.getByTestId("window-row-2").click();
      await drawn(pane);
      await pane.getByTestId("window-menu").click();
      expect(await pane.locator(".row-menu[open] [role=menuitem]").evaluateAll((items) => items.map((item) => !(item as HTMLButtonElement).disabled))).toEqual([true, false, true]);
      await pane.getByTestId("window-menu").click();
      for (const id of ["window-add", "window-menu", "window-course", "window-shape", "window-sizing", "window-position", "info-window-position"]) await expect(pane.getByTestId(id)).toBeVisible();

      await pane.getByTestId("window-row-1").click();
      await drawn(pane);
      await chooseMenu(pane, "window-menu", "window-down");
      expect(sheetsOf(await committedProject(pane))[0].windows.map((window) => window.id)).toEqual([second, first]);
      await pane.getByTestId("window-row-1").click();
      await drawn(pane);
      await chooseMenu(pane, "window-menu", "window-delete");
      expect(sheetsOf(await committedProject(pane))[0].windows.map((window) => window.id)).toEqual([first]);
    } finally {
      await projects.close();
    }
  });

  test("TheOpenSheetRowAndTheSelectedWindowShowTheirFieldsAndButtons", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "sheet-fields", paperProject());
    try {
      await openSheetOnPaper(pane, "シート 1");
      for (const id of ["sheet-name", "sheet-paper-size", "sheet-paper-orientation", "sheet-draws-title", "sheet-draws-cut-lines"]) await expect(pane.getByTestId(id)).toBeVisible();
      await expect(pane.getByTestId("window-list")).toBeVisible();
      await expect(pane.getByTestId("selected-window")).toHaveCount(0);
      await pane.getByTestId("window-row-2").click();
      await drawn(pane);
      for (const id of ["window-course", "window-range", "window-shape", "window-sizing", "window-size", "window-rotation", "window-north-up", "window-position"]) await expect(pane.getByTestId(id)).toBeVisible();
      await expect(pane.getByTestId("selected-window")).toContainText("窓 2");
      await expect(pane.getByTestId("selected-window")).toContainText("1:10000（コースと同じ）");
      await expect(pane.getByTestId("window-size-text")).toHaveText(/^直径 \d+ mm（余白 3 mm）$/);
      await expect(pane.getByTestId("window-range")).toBeDisabled();
      await expect(pane.getByTestId("window-range")).toHaveAttribute("title", "コントロールのカードの「ここでコースを分ける」で分けると選べます");
      await expect(pane.getByTestId("window-north-up")).toBeDisabled();
      await takeScreen(pane, `${browserName}-sheet-window-fields`, pane.getByTestId("window-list"), pane.getByTestId("map-area"));

      await pane.getByTestId("sheet-paper-size-a3").click();
      await drawn(pane);
      expect(sheetsOf(await committedProject(pane))[0].paper).toEqual({ size: "a3", orientation: "landscape" });
      await pane.getByTestId("sheet-draws-cut-lines").check();
      await drawn(pane);
      expect(sheetsOf(await committedProject(pane))[0].drawsCutLines).toBe(true);
      await pane.getByTestId("window-row-2").click();
      await drawn(pane);
      await pane.getByTestId("window-sizing").selectOption("manual");
      await drawn(pane);
      await expect(pane.getByTestId("window-diameter")).toBeVisible();
      await pane.getByTestId("window-shape-rectangle").click();
      await drawn(pane);
      await pane.getByTestId("window-sizing").selectOption("manual");
      await drawn(pane);
      await expect(pane.getByTestId("window-width")).toBeVisible();
      await expect(pane.getByTestId("window-height")).toBeVisible();
    } finally {
      await projects.close();
    }
  });

  test("ARowOpensTheSheetOnPaperAndLeavingThePageClosesItAndDropsTheWindow", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "sheet-leave", paperProject());
    try {
      await openSheetOnPaper(pane, "シート 1");
      await pane.getByTestId("window-row-1").click();
      await drawn(pane);
      expect((await mapState(pane)).selectedWindow).toBe("window-a");
      await pane.getByTestId("page-menu").selectOption("printArea");
      await drawn(pane);
      const left = await mapState(pane);
      expect(left.paper).toBe(false);
      expect(left.selectedWindow).toBeNull();
      await pane.getByTestId("page-menu").selectOption("sheets");
      await drawn(pane);
      await expect(pane.getByTestId("sheet-name")).toHaveCount(0);
      await expect(pane.getByTestId("window-list")).toHaveCount(0);
    } finally {
      await projects.close();
    }
  });

  test("TheSheetsPageShowsTheSheetsEvenWithoutACourse", async ({ playwright, browserName }) => {
    const project = paperProject([{ id: "sheet-1", name: "シート 1", windows: [] }], PAPER_CONTROLS, []);
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "sheet-no-course", project);
    try {
      await openSheetsPage(pane);
      await expect(pane.getByTestId("sheet-row-シート 1")).toBeVisible();
      await expect(pane.getByTestId("empty-course-page")).toBeHidden();
      await pane.getByTestId("sheet-row-シート 1").click();
      await drawn(pane);
      await expect(pane.getByTestId("window-add")).toBeDisabled();
      await expect(pane.getByTestId("window-add")).toHaveAttribute("title", "画面の上のコースの欄でコースを選んでください");
    } finally {
      await projects.close();
    }
  });

  test("EscapeOnTheSheetPageDropsTheWindowButKeepsTheSheetRow", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "sheet-escape", paperProject());
    try {
      await openSheetOnPaper(pane, "シート 1");
      await pane.getByTestId("window-row-1").click();
      await drawn(pane);
      await pane.getByTestId("map-canvas").focus();
      await pane.keyboard.press("Escape");
      await drawn(pane);
      const state = await mapState(pane);
      expect(state.selectedWindow).toBeNull();
      expect(state.paper).toBe(true);
      await expect(pane.getByTestId("sheet-name")).toHaveValue("シート 1");
      await pane.keyboard.press("Escape");
      await drawn(pane);
      await expect(pane.getByTestId("sheet-name")).toHaveValue("シート 1");
    } finally {
      await projects.close();
    }
  });

  test("RowsCarryTheNoticeCountOfTheirSheet", async ({ playwright, browserName }) => {
    const project = paperProject([
      { id: "sheet-1", name: "シート 1", drawsTitle: false, windows: [{ id: "window-a", course: "a", at: { x: 70, y: 100 } }, { id: "window-off", course: "b", at: { x: 330, y: 100 } }] },
      { id: "sheet-2", name: "シート 2", drawsTitle: false, windows: [{ id: "window-c", course: "a", at: { x: 100, y: 100 } }] },
    ]);
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "sheet-notices", project);
    try {
      await openSheetsPage(pane);
      await expect(pane.getByTestId("sheet-row-シート 1")).toContainText("注意 1");
      await expect(pane.getByTestId("sheet-row-シート 2")).not.toContainText("注意");
      await pane.getByTestId("sheet-row-シート 1").click();
      await drawn(pane);
      await expect(pane.getByTestId("sheet-notices")).toContainText("このシートの注意");
      await takeScreen(pane, `${browserName}-sheet-notices`, pane.getByTestId("sheet-notices"));
      await pane.getByTestId("sheet-notice-0").click();
      await drawn(pane);
      expect((await mapState(pane)).selectedWindow).toBe("window-off");
      await expect(pane.getByTestId("window-row-2")).toContainText("注意");
    } finally {
      await projects.close();
    }
  });

  test("AddingAWindowSaysWhyItCannotAndChangingTheCourseGoesBackToFitting", async ({ playwright, browserName }) => {
    const forked = syntheticEvent("分岐", PAPER_CONTROLS, PAPER_COURSES, {
      forks: [{ id: "fork", branches: [{ id: "left", elements: [{ control: { circleGaps: [], controlID: "41", id: "f-left" } }] }, { id: "right", elements: [{ control: { circleGaps: [], controlID: "42", id: "f-right" } }] }] }],
      sheets: (paperProject().event as { sheets: unknown[] }).sheets,
    });
    const event = forked.event as { courses: { id: string; name: string; elements: unknown[] }[] };
    event.courses.push({ ...event.courses[0], id: "c", name: "分岐 C", elements: [{ control: { circleGaps: [], controlID: "s", id: "c-s" } }, { fork: "fork" }, { control: { circleGaps: [], controlID: "f", id: "c-f" } }] });
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "sheet-refusal", forked);
    try {
      await openSheetOnPaper(pane, "シート 1");
      await pane.getByTestId("course-picker").selectOption("c");
      await drawn(pane);
      await expect(pane.getByTestId("window-add")).toBeDisabled();
      await expect(pane.getByTestId("window-add")).toHaveAttribute("title", /分岐/);
      await pane.getByTestId("map-canvas").focus();
      await pane.keyboard.press("o");
      await drawn(pane);
      const before = await committedProject(pane);
      await pane.getByTestId("map-canvas").click({ position: { x: 20, y: 80 } });
      await drawn(pane);
      expect(await committedProject(pane)).toBe(before);
      await expect(pane.getByTestId("page-message")).toContainText("分岐");

      await pane.keyboard.press("Escape");
      await pane.getByTestId("window-row-2").click();
      await drawn(pane);
      await pane.getByTestId("window-sizing").selectOption("manual");
      await drawn(pane);
      await pane.getByTestId("window-shape-rectangle").click();
      await drawn(pane);
      await pane.getByTestId("window-course").selectOption("a");
      await drawn(pane);
      await expect(pane.getByTestId("page-message")).toContainText("窓を「記号に合わせる」に戻しました");
      expect(sheetsOf(await committedProject(pane))[0].windows[1].manualFrame).toBeUndefined();
      expect(await pane.getByTestId("window-course").locator("option").evaluateAll((options) => options.map((option) => [option.textContent, (option as HTMLOptionElement).disabled]))).toEqual([["紙 A", false], ["紙 B", false], ["分岐 C（分岐あり）", true]]);
    } finally {
      await projects.close();
    }
  });

  test("ASheetNameThatMakesTheSameFileIsRefusedAndNewSheetsAreNumbered", async ({ playwright, browserName }) => {
    const project = paperProject([
      { id: "sheet-1", name: "a/b", windows: [] },
      { id: "sheet-2", name: "が", windows: [] },
      { id: "sheet-3", name: "シート 2", windows: [] },
    ]);
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "sheet-names", project);
    try {
      await openSheetOnPaper(pane, "シート 2");
      const before = await committedProject(pane);
      const undoCount = (await mapState(pane)).undo.count;
      for (const [name, existing] of [["A/B", "a/b"], ["a:b", "a/b"], ["A:B", "a/b"], ["か\u3099", "が"]]) {
        await commitField(pane, "sheet-name", name);
        expect(await committedProject(pane), name).toBe(before);
        expect((await mapState(pane)).undo.count, name).toBe(undoCount);
        await expect(pane.getByTestId("page-message")).toContainText(`「${existing}」と同じ名前のファイルになるシートがあります`);
      }
      await commitField(pane, "sheet-name", "練習");
      expect(sheetsOf(await committedProject(pane)).map((sheet) => sheet.name)).toEqual(["a/b", "が", "練習"]);
      expect((await mapState(pane)).undo.count).toBe(undoCount + 1);
      await pane.getByTestId("sheet-add").click();
      await drawn(pane);
      await pane.getByTestId("sheet-add").click();
      await drawn(pane);
      expect(sheetsOf(await committedProject(pane)).map((sheet) => sheet.name)).toEqual(["a/b", "が", "練習", "シート 1", "シート 2"]);
    } finally {
      await projects.close();
    }
  });

  test("TheWindowFieldsTakeOnlyPositiveNumbersAndShowWholeDegrees", async ({ playwright, browserName }) => {
    const project = paperProject([{ id: "sheet-1", name: "シート 1", drawsTitle: false, windows: [{ id: "window-a", course: "a", at: { x: 70, y: 100 }, rotation: 44.6, shape: "rectangle", manual: { width: 60, height: 40, mapCenter: { x: 25, y: -25 } } }] }]);
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "sheet-numbers", project);
    try {
      await openSheetOnPaper(pane, "シート 1");
      await pane.getByTestId("window-row-1").click();
      await drawn(pane);
      await expect(pane.getByTestId("window-rotation")).toHaveValue("45");
      await expect(pane.getByTestId("window-row-1")).toContainText("45°");
      await expect(pane.getByTestId("window-x")).toHaveValue("70");
      const before = await committedProject(pane);
      const undoCount = (await mapState(pane)).undo.count;
      for (const text of ["0", "-5", "abc", "", "12abc"]) {
        await commitField(pane, "window-x", text);
        await commitField(pane, "window-width", text);
      }
      expect(await committedProject(pane)).toBe(before);
      expect((await mapState(pane)).undo.count).toBe(undoCount);
      await expect(pane.getByTestId("window-x")).toHaveValue("70");
      await expect(pane.getByTestId("window-width")).toHaveValue("60");
      await commitField(pane, "window-x", "82.5");
      await commitField(pane, "window-height", "90");
      await commitField(pane, "window-rotation", "-30");
      const window = sheetsOf(await committedProject(pane))[0].windows[0];
      expect(window.paperCenter).toEqual({ x: 82.5, y: 100 });
      expect(window.manualFrame?.height).toBe(90);
      expect(window.rotationDegrees).toBe(330);
      await expect(pane.getByTestId("window-rotation")).toHaveValue("330");
      await commitField(pane, "window-y", "1e3");
      expect(sheetsOf(await committedProject(pane))[0].windows[0].paperCenter.y).toBe(1000);
      await commitField(pane, "window-y", "100");
      await commitField(pane, "window-rotation", "12.6");
      expect(sheetsOf(await committedProject(pane))[0].windows[0].rotationDegrees).toBe(12.6);
      await expect(pane.getByTestId("window-rotation")).toHaveValue("13");
      await commitField(pane, "window-rotation", "330");
      await expect(pane.getByTestId("window-north-up")).toBeEnabled();
      await pane.getByTestId("window-north-up").click();
      await drawn(pane);
      expect(sheetsOf(await committedProject(pane))[0].windows[0].rotationDegrees).toBe(0);
      await undo(pane);
      expect(sheetsOf(await committedProject(pane))[0].windows[0].rotationDegrees).toBe(330);
    } finally {
      await projects.close();
    }
  });

  test("SelectingAWindowSwitchesTheCourseAndChangingTheCourseDropsTheWindow", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "sheet-course", paperProject());
    try {
      await openSheetOnPaper(pane, "シート 1");
      expect((await mapState(pane)).course).toBe("a");
      await pane.getByTestId("window-row-2").click();
      await drawn(pane);
      let state = await mapState(pane);
      expect(state.course).toBe("b");
      expect(state.selectedWindow).toBe("window-b");
      await expect(pane.getByTestId("sheet-summary-シート 1")).toHaveText("A4 横・窓 2・このコース");
      await pane.getByTestId("course-picker").selectOption("a");
      await drawn(pane);
      state = await mapState(pane);
      expect(state.selectedWindow).toBeNull();
      await expect(pane.getByTestId("selected-window")).toHaveCount(0);
      await expect(pane.getByTestId("window-row-2")).toHaveAttribute("aria-selected", "false");
    } finally {
      await projects.close();
    }
  });

  test("ReturningToOutputBringsBackTheSheetViewAndWindowUnlessTheCourseChanged", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "sheet-return", paperProject());
    try {
      await openSheetOnPaper(pane, "シート 1");
      await pane.getByTestId("window-row-1").click();
      await drawn(pane);
      await pane.getByTestId("stage-row-2").click();
      await drawn(pane);
      await pane.getByTestId("stage-row-4").click();
      await drawn(pane);
      let state = await mapState(pane);
      expect(state.paper).toBe(true);
      expect(state.selectedWindow).toBe("window-a");
      await expect(pane.getByTestId("sheet-name")).toHaveValue("シート 1");

      await pane.getByTestId("stage-row-2").click();
      await drawn(pane);
      await pane.getByTestId("course-picker").selectOption("b");
      await drawn(pane);
      await pane.getByTestId("stage-row-4").click();
      await drawn(pane);
      state = await mapState(pane);
      expect(state.paper).toBe(true);
      expect(state.selectedWindow).toBeNull();
    } finally {
      await projects.close();
    }
  });
});
