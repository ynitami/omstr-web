import { expect, test, type Page } from "@playwright/test";
import { takeScreen } from "./support/screens.ts";
import { clickMap, committedProject, drawn, launchWithProject, mapState } from "./support/mapPage.ts";
import { clickPaper, dragPaper, openSheetOnPaper, paperProject, sheetsOf, type PaperPoint } from "./support/sheetPage.ts";

function byPoint(a: number[], b: number[]): number {
  return a[0] - b[0] || a[1] - b[1];
}

async function undo(pane: Page): Promise<void> {
  await pane.getByTestId("map-canvas").focus();
  await pane.keyboard.press("ControlOrMeta+z");
  await drawn(pane);
}

async function press(pane: Page, key: string): Promise<void> {
  await pane.getByTestId("map-canvas").focus();
  await pane.keyboard.press(key);
  await drawn(pane);
}

async function windowOf(pane: Page, id: string) {
  return sheetsOf(await committedProject(pane))[0].windows.find((window) => window.id === id);
}

async function dialCentre(pane: Page): Promise<PaperPoint> {
  const [anchor] = await pane.evaluate(() => window.omstrEditorTesting!.overlayAnchors("paper-north-dial"));
  return { x: anchor.x, y: 210 - anchor.y };
}

async function menuTitles(pane: Page): Promise<string[]> {
  return pane.locator("[data-testid=map-menu-item]").allTextContents();
}

async function openPaperMenu(pane: Page, point: PaperPoint): Promise<void> {
  await clickPaper(pane, point, { button: "right" });
  await expect(pane.getByTestId("map-menu")).toBeVisible();
}

async function chooseMenuItem(pane: Page, title: string): Promise<void> {
  await pane.locator("[data-testid=map-menu-item]", { hasText: title }).click();
  await drawn(pane);
}

test.describe("紙で見る画面", () => {
  test("TheDockOnPaperHoldsSelectAndWindowAndTheMapDockDoesNot", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "paper-dock", paperProject());
    try {
      await openSheetOnPaper(pane, "シート 1");
      expect((await mapState(pane)).dock.map((slot: { name: string }) => slot.name)).toEqual(["select", "window"]);
      await press(pane, "o");
      expect((await mapState(pane)).tool.slot).toBe("window");
      await pane.getByTestId("show-map").click();
      await drawn(pane);
      const state = await mapState(pane);
      expect(state.dock.map((slot) => slot.name)).not.toContain("window");
      expect(state.tool.slot).toBe("select");
    } finally {
      await projects.close();
    }
  });

  test("DraggingAWindowSelectsItMovesItAndUndoesAsOneStep", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "paper-drag", paperProject());
    try {
      await openSheetOnPaper(pane, "シート 1");
      await dragPaper(pane, { x: 200, y: 100 }, { x: 210, y: 120 });
      const state = await mapState(pane);
      expect(state.selectedWindow).toBe("window-b");
      expect(state.course).toBe("b");
      await takeScreen(pane, `${browserName}-paper-window-selected`, pane.getByTestId("map-area"), pane.getByTestId("window-row-2"));
      const moved = (await windowOf(pane, "window-b"))!.paperCenter;
      expect(moved.x).toBeCloseTo(210, 0);
      expect(moved.y).toBeCloseTo(120, 0);
      expect(state.undo.name).toBe("窓を動かす");
      await undo(pane);
      expect((await windowOf(pane, "window-b"))!.paperCenter).toEqual({ x: 200, y: 100 });
    } finally {
      await projects.close();
    }
  });

  test("DraggingTheNorthDialTurnsTheSelectedWindowAndShiftSnapsTo15Degrees", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "paper-dial", paperProject());
    try {
      await openSheetOnPaper(pane, "シート 1");
      await pane.getByTestId("window-row-1").click();
      await drawn(pane);
      const dial = await dialCentre(pane);
      await dragPaper(pane, dial, { x: 70 + 40, y: 100 - 12 }, { shift: true });
      const turned = (await windowOf(pane, "window-a"))!;
      expect(turned.rotationDegrees).toBe(75);
      expect(turned.paperCenter).toEqual({ x: 70, y: 100 });
      expect((await mapState(pane)).undo.name).toBe("窓を回す");
      await expect(pane.getByTestId("window-rotation")).toHaveValue("75");
      await takeScreen(pane, `${browserName}-paper-window-turned`, pane.getByTestId("map-area"));
    } finally {
      await projects.close();
    }
  });

  test("DraggingTheEmptyPaperPansAndDropsTheSelection", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "paper-pan", paperProject());
    try {
      await openSheetOnPaper(pane, "シート 1");
      await pane.getByTestId("window-row-1").click();
      await drawn(pane);
      const before = await pane.evaluate(() => window.omstrEditorTesting!.view());
      const project = await committedProject(pane);
      await dragPaper(pane, { x: 140, y: 195 }, { x: 160, y: 185 });
      const after = await pane.evaluate(() => window.omstrEditorTesting!.view());
      expect(after.centre.x).toBeCloseTo(before.centre.x - 20, 0);
      expect(after.centre.y).toBeCloseTo(before.centre.y - 10, 0);
      expect((await mapState(pane)).selectedWindow).toBeNull();
      expect(await committedProject(pane)).toBe(project);
    } finally {
      await projects.close();
    }
  });

  test("TheWindowToolAddsAWindowOfTheTopCourseWhereThePaperIsClicked", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "paper-add", paperProject());
    try {
      await openSheetOnPaper(pane, "シート 1");
      await press(pane, "o");
      await clickPaper(pane, { x: 140, y: 190 });
      const windows = sheetsOf(await committedProject(pane))[0].windows;
      expect(windows).toHaveLength(3);
      expect(windows[2].course).toBe("a");
      const state = await mapState(pane);
      expect(state.selectedWindow).toBe(windows[2].id);
      expect(state.undo.name).toBe("窓を足す");
    } finally {
      await projects.close();
    }
  });

  test("ArrowsNudgeDeleteRemovesAndEscapeDropsTheSelectionThenTheTool", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "paper-keys", paperProject());
    try {
      await openSheetOnPaper(pane, "シート 1");
      await pane.getByTestId("window-row-1").click();
      await drawn(pane);
      await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 80, y: 110 }, 4));
      await drawn(pane);
      const topOnScreen = async () => {
        const points = await pane.evaluate(() => window.omstrEditorTesting!.overlayPoints("paper-window-outline"));
        const view = await pane.evaluate(() => window.omstrEditorTesting!.view());
        return Math.min(...points.map((point) => view.cssHeight / 2 - (point.y - view.centre.y) * view.pointsPerMm));
      };
      const before = await topOnScreen();
      await press(pane, "Shift+ArrowRight");
      await press(pane, "ArrowUp");
      expect((await windowOf(pane, "window-a"))!.paperCenter).toEqual({ x: 80, y: 99 });
      expect(Math.abs(before - 4 - (await topOnScreen()))).toBeLessThanOrEqual(1);
      await press(pane, "o");
      await pane.getByTestId("window-row-1").click();
      await drawn(pane);
      await press(pane, "Escape");
      let state = await mapState(pane);
      expect(state.selectedWindow).toBeNull();
      expect(state.tool.slot).toBe("window");
      await press(pane, "Escape");
      state = await mapState(pane);
      expect(state.tool.slot).toBe("select");
      expect(state.paper).toBe(true);
      await pane.getByTestId("window-row-1").click();
      await drawn(pane);
      await press(pane, "Delete");
      expect(sheetsOf(await committedProject(pane))[0].windows.map((window) => window.id)).toEqual(["window-b"]);
      expect((await mapState(pane)).selectedWindow).toBeNull();
    } finally {
      await projects.close();
    }
  });

  test("NudgingDoesNothingOnTheMapView", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "paper-map-nudge", paperProject());
    try {
      await openSheetOnPaper(pane, "シート 1");
      await pane.getByTestId("window-row-1").click();
      await drawn(pane);
      await pane.getByTestId("show-map").click();
      await drawn(pane);
      const before = await committedProject(pane);
      await press(pane, "ArrowRight");
      await press(pane, "Delete");
      expect(await committedProject(pane)).toBe(before);
    } finally {
      await projects.close();
    }
  });

  test("TheHintAndLegendFollowThePaperView", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "paper-hint", paperProject());
    try {
      await openSheetOnPaper(pane, "シート 1");
      expect((await mapState(pane)).status.lines.join("")).toContain("N の丸を回すと向きが変わります");
      expect((await mapState(pane)).legend.map((item) => item.gesture)).toEqual(["窓を引く", "N の丸を回す", "矢印", "空いた所を引く"]);
      await press(pane, "o");
      const state = await mapState(pane);
      expect(state.status.lines.join("")).toContain("「紙 A」の窓を足します");
      expect(state.legend).toEqual([{ gesture: "紙を押す", effect: "窓を足す" }, { gesture: "窓を押す", effect: "選ぶ" }]);
      await takeScreen(pane, `${browserName}-paper-window-tool`, pane.getByTestId("dock-area"));
      await press(pane, "Escape");
      expect((await mapState(pane)).legend).toEqual([
        { gesture: "窓を引く", effect: "動かす" },
        { gesture: "N の丸を回す", effect: "向き（⇧ 15°）" },
        { gesture: "矢印", effect: "1 mm 動かす（⇧ 10 mm）" },
        { gesture: "空いた所を引く", effect: "紙を動かす" },
      ]);
      await takeScreen(pane, `${browserName}-paper-legend`, pane.getByTestId("dock-legend"));
      await pane.getByTestId("show-map").click();
      await drawn(pane);
      expect((await mapState(pane)).legend).toEqual([
        { gesture: "空いた所からドラッグ・2 本指", effect: "地図を動かす" },
        { gesture: "⇧ ドラッグ", effect: "囲んで選ぶ" },
        { gesture: "右クリック", effect: "ほかの操作" },
        { gesture: "窓の線か札を押す", effect: "選ぶ" },
      ]);
      await pane.getByTestId("show-paper").click();
      await drawn(pane);
      for (const _ of [0, 1]) {
        await pane.getByTestId("window-row-1").click();
        await drawn(pane);
        await press(pane, "Delete");
      }
      expect((await mapState(pane)).legend).toEqual([
        { gesture: "空いた所からドラッグ・2 本指", effect: "地図を動かす" },
        { gesture: "⇧ ドラッグ", effect: "囲んで選ぶ" },
        { gesture: "右クリック", effect: "ほかの操作" },
      ]);
    } finally {
      await projects.close();
    }
  });

  test("OtherToolKeysDoNothingOnPaper", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "paper-other-keys", paperProject());
    try {
      await openSheetOnPaper(pane, "シート 1");
      for (const key of ["a", "d", "c"]) await press(pane, key);
      expect((await mapState(pane)).tool.slot).toBe("select");
    } finally {
      await projects.close();
    }
  });

  test("AWindowPushedOffThePaperCanBeSelectedAndDraggedBack", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "paper-off", paperProject());
    try {
      await openSheetOnPaper(pane, "シート 1");
      await pane.getByTestId("window-row-2").click();
      await drawn(pane);
      const field = pane.getByTestId("window-x");
      await field.fill("330");
      await field.press("Enter");
      await drawn(pane);
      await pane.getByTestId("map-canvas").focus();
      await press(pane, "Escape");
      await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 200, y: 105 }, 2));
      await drawn(pane);
      await dragPaper(pane, { x: 330, y: 100 }, { x: 220, y: 100 });
      expect((await mapState(pane)).selectedWindow).toBe("window-b");
      const back = (await windowOf(pane, "window-b"))!.paperCenter;
      expect(back.x).toBeCloseTo(220, 0);
      expect(back.y).toBeCloseTo(100, 0);
    } finally {
      await projects.close();
    }
  });

  test("TheRightClickMenuOnPaperDeletesTurnsNorthUpAndSwitchesSizing", async ({ playwright, browserName }) => {
    const project = paperProject([{ id: "sheet-1", name: "シート 1", drawsTitle: false, windows: [{ id: "window-a", course: "a", at: { x: 70, y: 100 }, rotation: 30 }] }]);
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "paper-menu", project);
    try {
      await openSheetOnPaper(pane, "シート 1");
      await openPaperMenu(pane, { x: 70, y: 100 });
      expect(await menuTitles(pane)).toEqual(["窓を消す", "北を上に", "手で決める", "このコースの磁北線を描かない"]);
      await expect(pane.getByTestId("map-menu-title")).toBeHidden();
      expect((await mapState(pane)).selectedWindow).toBe("window-a");
      await chooseMenuItem(pane, "北を上に");
      expect((await windowOf(pane, "window-a"))!.rotationDegrees).toBe(0);
      await openPaperMenu(pane, { x: 70, y: 100 });
      await chooseMenuItem(pane, "手で決める");
      expect((await windowOf(pane, "window-a"))!.manualFrame).toBeDefined();
      await openPaperMenu(pane, { x: 70, y: 100 });
      await chooseMenuItem(pane, "このコースの磁北線を描かない");
      const omits = () => committedProject(pane).then((json) => (JSON.parse(json) as { event: { courses: { id: string; omitsNorthLines: boolean }[] } }).event.courses.find((course) => course.id === "a")!.omitsNorthLines);
      expect(await omits()).toBe(true);
      await openPaperMenu(pane, { x: 70, y: 100 });
      expect((await menuTitles(pane)).at(-1)).toBe("このコースの磁北線を描く");
      await press(pane, "Escape");
      await undo(pane);
      expect(await omits()).toBe(false);
      await openPaperMenu(pane, { x: 70, y: 100 });
      await chooseMenuItem(pane, "窓を消す");
      expect(sheetsOf(await committedProject(pane))[0].windows).toHaveLength(0);
      await clickPaper(pane, { x: 5, y: 5 }, { button: "right" });
      await expect(pane.getByTestId("map-menu")).toBeHidden();
    } finally {
      await projects.close();
    }
  });

  test("ThePaperFramesSitOnTheirCentresAndTheMapCornersFollowTheTurn", async ({ playwright, browserName }) => {
    const project = paperProject([{ id: "sheet-1", name: "シート 1", drawsTitle: false, windows: [{ id: "window-a", course: "a", at: { x: 100, y: 90 }, rotation: 90, shape: "rectangle", manual: { width: 80, height: 40, mapCenter: { x: 28, y: -30 } } }] }]);
    (project.event as { courses: { id: string; printScale: number }[] }).courses.find((course) => course.id === "a")!.printScale = 15000;
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "paper-frames", project);
    try {
      await openSheetOnPaper(pane, "シート 1");
      await pane.getByTestId("window-row-1").click();
      await drawn(pane);
      const outline = await pane.evaluate(() => window.omstrEditorTesting!.overlayPoints("paper-window-outline"));
      const xs = outline.map((point) => point.x);
      const ys = outline.map((point) => 210 - point.y);
      expect(Math.min(...xs)).toBeCloseTo(60, 0);
      expect(Math.max(...xs)).toBeCloseTo(140, 0);
      expect(Math.min(...ys)).toBeCloseTo(70, 0);
      expect(Math.max(...ys)).toBeCloseTo(110, 0);
      const handles = await pane.evaluate(() => window.omstrEditorTesting!.overlayAnchors("paper-size-handle"));
      expect(handles.map((point) => [Math.round(point.x), Math.round(210 - point.y)]).sort(byPoint)).toEqual([[100, 110], [100, 70], [140, 90], [60, 90]].sort(byPoint));
      const dial = await dialCentre(pane);
      expect(dial.x).toBeGreaterThan(140);
      expect(dial.y).toBeCloseTo(90, 0);
      await expect(pane.getByTestId("window-size-text")).toHaveCount(0);
      expect((await pane.evaluate(() => window.omstrEditorTesting!.overlayKinds())).filter((kind) => kind === "paper-angle-tag" || kind === "paper-size-tag")).toEqual(["paper-angle-tag", "paper-size-tag"]);

      await pane.getByTestId("show-map").click();
      await drawn(pane);
      expect((await mapState(pane)).paper).toBe(false);
      const mapPerPaper = 15000 / 10000;
      const turned = (paper: { x: number; y: number }) => {
        const offset = { x: paper.x - 100, y: 90 - paper.y };
        return { x: 28 - offset.y * mapPerPaper, y: -30 + offset.x * mapPerPaper };
      };
      const corners = [turned({ x: 60, y: 70 }), turned({ x: 140, y: 70 }), turned({ x: 140, y: 110 }), turned({ x: 60, y: 110 })];
      const onTheMap = await pane.evaluate(() => window.omstrEditorTesting!.overlayPoints("window-outline"));
      for (const corner of corners) expect(onTheMap.some((point) => Math.hypot(point.x - corner.x, point.y - corner.y) < 1e-6), JSON.stringify(corner)).toBe(true);
      const reach = (0.8 + 6.8 / 2) * Math.SQRT1_2;
      const badge = await pane.evaluate(() => window.omstrEditorTesting!.overlayAnchors("window-badge"));
      const expectedBadge = turned({ x: 60 - reach, y: 70 - reach });
      expect(badge).toHaveLength(1);
      expect(badge[0].x).toBeCloseTo(expectedBadge.x, 6);
      expect(badge[0].y).toBeCloseTo(expectedBadge.y, 6);
    } finally {
      await projects.close();
    }
  });

  test("AFittedWindowIsTheCourseBoxAtThePrintScalePlusTheMargin", async ({ playwright, browserName }) => {
    const project = paperProject([{ id: "sheet-1", name: "シート 1", drawsTitle: false, windows: [{ id: "window-fit", course: "a", at: { x: 150, y: 105 }, shape: "rectangle" }] }]);
    (project.event as { courses: { id: string; printScale: number }[] }).courses.find((course) => course.id === "a")!.printScale = 15000;
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "paper-fitted", project);
    try {
      await pane.getByTestId("page-menu").selectOption("courseSettings");
      await pane.getByTestId("course-picker").selectOption("a");
      await drawn(pane);
      const [minX, minY, maxX, maxY] = await pane.evaluate(() => window.omstrEditorTesting!.fitRect());
      const scale = 10000 / 15000;
      const width = (maxX - minX) * scale + 2 * 3;
      const height = (maxY - minY) * scale + 2 * 3;
      await openSheetOnPaper(pane, "シート 1");
      await pane.getByTestId("window-row-1").click();
      await drawn(pane);
      const outline = await pane.evaluate(() => window.omstrEditorTesting!.overlayPoints("paper-window-outline"));
      const xs = outline.map((point) => point.x);
      const ys = outline.map((point) => 210 - point.y);
      expect(Math.min(...xs)).toBeCloseTo(150 - width / 2, 1);
      expect(Math.max(...xs)).toBeCloseTo(150 + width / 2, 1);
      expect(Math.min(...ys)).toBeCloseTo(105 - height / 2, 1);
      expect(Math.max(...ys)).toBeCloseTo(105 + height / 2, 1);
      const dial = await dialCentre(pane);
      expect(dial.x).toBeCloseTo(150, 1);
      expect(dial.y).toBeLessThan(105 - height / 2);
    } finally {
      await projects.close();
    }
  });

  test("EscapeInACardFieldWithAWindowSelectedClosesOnlyTheField", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "paper-card-escape", paperProject());
    try {
      await openSheetOnPaper(pane, "シート 1");
      await pane.getByTestId("show-map").click();
      await drawn(pane);
      await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 30, y: -30 }, 6));
      await drawn(pane);
      await clickMap(pane, { x: 31, y: -9 });
      expect((await mapState(pane)).card?.kind).toBe("otherStage");
      await pane.getByTestId("show-paper").click();
      await drawn(pane);
      await pane.getByTestId("window-row-1").click();
      await drawn(pane);
      await pane.getByTestId("window-x").focus();
      await pane.keyboard.press("Escape");
      await drawn(pane);
      let state = await mapState(pane);
      expect(state.selectedWindow).toBe("window-a");
      expect(state.card?.kind).toBe("otherStage");
      expect(state.paper).toBe(true);
      await press(pane, "Escape");
      state = await mapState(pane);
      expect(state.selectedWindow).toBeNull();
      expect(state.paper).toBe(true);
    } finally {
      await projects.close();
    }
  });

  test("ThePressedTitleIsFramedOnPaper", async ({ playwright, browserName }) => {
    const project = paperProject([{ id: "sheet-1", name: "シート 1", drawsTitle: true, titlePosition: { x: 200, y: 20 }, windows: [{ id: "window-a", course: "a", at: { x: 70, y: 100 } }] }]);
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "paper-title", project);
    try {
      await openSheetOnPaper(pane, "シート 1");
      expect(await pane.evaluate(() => window.omstrEditorTesting!.overlayKinds())).not.toContain("paper-title-frame");
      await clickPaper(pane, { x: 203, y: 23 });
      expect(await pane.evaluate(() => window.omstrEditorTesting!.overlayKinds())).toContain("paper-title-frame");
      expect((await mapState(pane)).selectedWindow).toBeNull();
      await press(pane, "Escape");
      expect(await pane.evaluate(() => window.omstrEditorTesting!.overlayKinds())).not.toContain("paper-title-frame");
    } finally {
      await projects.close();
    }
  });
});
