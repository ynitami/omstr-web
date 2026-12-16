import { resolve } from "node:path";
import { readFileSync } from "node:fs";
import { expect, test, type Page } from "@playwright/test";
import { committedProject, drawn, enterStage, importProject, mapState, openInEditor } from "./support/mapPage.ts";
import { launchProjects, samplePhoto, sampleProjectPath } from "./support/projects.ts";
import { lineEvent } from "./support/whitePage.ts";
import { chooseCourse, hiddenEverywhere, hiddenInWhite, launchOcad, OCAD_UNDERLAY, ocadProject, openPage, savedCourses, withoutMask, type OcadEvent } from "./support/mapSymbolsPage.ts";
import { screensDir } from "./support/environment.ts";
import { takeScreen } from "./support/screens.ts";

const VEGETATION = "植生 4xx";
const BELOW = `underlay-${OCAD_UNDERLAY}-below`;

function reducedWhite(event: OcadEvent): void {
  const course = event.courses.find((each) => each.name === "A")!;
  (course.mask as { whiteContent: string }).whiteContent = "mapWithoutHiddenSymbols";
}

async function belowLayer(pane: Page) {
  await drawn(pane);
  await pane.evaluate(() => window.omstrEditorTesting!.drawn());
  const layer = (await pane.evaluate(() => window.omstrEditorTesting!.layers())).find((each) => each.id === BELOW);
  if (!layer) throw new Error(`層 ${BELOW} が無い`);
  return layer;
}

async function undo(pane: Page): Promise<void> {
  await pane.getByTestId("undo").click();
  await drawn(pane);
}

async function treeCursor(pane: Page): Promise<string | null> {
  return pane.locator('[data-testid="symbol-tree-keys"] .cursor').first().getAttribute("data-testid");
}

async function treeKey(pane: Page, key: string): Promise<void> {
  await pane.keyboard.press(key);
  await drawn(pane);
}

test.describe("地図の記号のページ", () => {
  test("CheckingASymbolOnThePageReachesTheCanvasAndTheSavedFileAndUndoesInOneStep", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "symbols-check");
    try {
      await openPage(pane, "mapSymbols");
      const before = await belowLayer(pane);
      await expect(pane.getByTestId("symbol-tree")).toBeVisible();
      await expect(pane.getByTestId("hide-everywhere-406.0")).toHaveCount(0);
      await pane.getByTestId(`open-group-${VEGETATION}`).click();
      await pane.getByTestId("hide-everywhere-406.0").click();
      await drawn(pane);
      expect(await hiddenEverywhere(pane, "A")).toEqual(["406.0"]);
      expect((await mapState(pane)).undo.name).toBe("地図の記号を隠す");
      await expect.poll(async () => (await belowLayer(pane)).scene).not.toBe(before.scene);
      expect((await belowLayer(pane)).generation).not.toBe(before.generation);
      await expect(pane.getByTestId("symbol-hiding-footer")).toHaveText("この下絵: 全体で隠す 1 個・白で隠す 0 個");

      await undo(pane);
      expect(await hiddenEverywhere(pane, "A")).toEqual([]);
      await expect.poll(async () => (await belowLayer(pane)).scene).toBe(before.scene);
    } finally {
      await window.close();
    }
  });

  test("TheWhiteColumnIsPressableOnlyWhileTheWhiteShowsTheReducedMap", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "symbols-white-column");
    try {
      await openPage(pane, "mapSymbols");
      await pane.getByTestId(`open-group-${VEGETATION}`).click();
      await expect(pane.getByTestId("white-column-has-no-effect")).toHaveText("「白で隠す」は白で塗るので効きません");
      await expect(pane.getByTestId("hide-inWhite-403.0")).toBeDisabled();
      expect(await hiddenInWhite(pane, "A")).toEqual([]);

      await openPage(pane, "white");
      await pane.getByTestId("white-content-mapWithoutHiddenSymbols").click();
      await drawn(pane);
      await openPage(pane, "mapSymbols");
      await pane.getByTestId(`open-group-${VEGETATION}`).click();
      await expect(pane.getByTestId("white-column-has-no-effect")).toHaveCount(0);
      await pane.getByTestId("hide-inWhite-403.0").click();
      await drawn(pane);
      expect(await hiddenInWhite(pane, "A")).toEqual(["403.0"]);

      await undo(pane);
      await undo(pane);
      expect((await savedCourses(pane)).find((course) => course.name === "A")?.mask?.whiteContent).toBe("white");
    } finally {
      await window.close();
    }
  });

  test("TheWhiteBoxSwitchesWhatTheWhiteShowsAndExplainsIt", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "symbols-white-box");
    try {
      await openPage(pane, "white");
      await expect(pane.getByTestId("white-content")).toBeVisible();
      await expect(pane.getByTestId("info-white-opacity")).toBeVisible();
      await expect(pane.getByTestId("white-list-empty")).toHaveCount(0);

      await pane.getByTestId("white-content-mapWithoutHiddenSymbols").click();
      await drawn(pane);
      await expect(pane.getByTestId("white-list-empty")).toBeVisible();

      await pane.getByTestId("white-open-map-symbols").click();
      await drawn(pane);
      expect((await mapState(pane)).page.name).toBe("mapSymbols");
      await pane.getByTestId(`open-group-${VEGETATION}`).click();
      await pane.getByTestId("hide-inWhite-403.0").click();
      await drawn(pane);
      await pane.getByTestId("white-content-link").click();
      await drawn(pane);
      expect((await mapState(pane)).page.name).toBe("white");
      await expect(pane.getByTestId("white-list-empty")).toHaveCount(0);
    } finally {
      await window.close();
    }
  });

  test("ACourseWithoutMaskSectionsHasNoWhiteColumnAndNoWhiteSwitch", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "symbols-no-white");
    try {
      await chooseCourse(pane, "RA");
      await openPage(pane, "mapSymbols");
      await pane.getByTestId(`open-group-${VEGETATION}`).click();
      await expect(pane.getByTestId("hide-everywhere-406.0")).toBeVisible();
      await expect(pane.locator('[data-testid^="hide-inWhite-"]')).toHaveCount(0);
      await expect(pane.getByTestId("white-content-link")).toHaveCount(0);
      await openPage(pane, "white");
      await expect(pane.getByTestId("white-content")).toHaveCount(0);
    } finally {
      await window.close();
    }
  });

  test("AProjectWithOnlyAnImageUnderlaySaysOnlyOcadUnderlaysCanBeChosen", async ({ playwright, browserName }) => {
    const sample = JSON.parse(readFileSync(sampleProjectPath("format-v9"), "utf8")) as { event: { underlays: { id: string }[] } };
    const photo = sample.event.underlays.find((underlay) => underlay.id === "underlay-photo")!;
    const project = lineEvent({ name: "画像だけ" });
    (project.event as Record<string, unknown>).underlays = [photo];
    (project.event as Record<string, unknown>).referenceUnderlayID = photo.id;
    const window = await launchProjects(playwright, browserName, "symbols-image");
    try {
      await importProject(window.page, "image-only", project, { "underlay-photo": readFileSync(samplePhoto) });
      const pane = await openInEditor(window.page, 0);
      await openPage(pane, "mapSymbols");
      await expect(pane.getByTestId("ocad-only")).toHaveText("OCAD の下絵だけ選べます。OCAD の下絵がありません");
      await expect(pane.getByTestId("symbol-tree")).toHaveCount(0);
    } finally {
      await window.close();
    }
  });

  test("HidingASafetySymbolIsAWarningOnTheFirstLineAndTheWhiteSaysHowOcadPaintsIt", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "symbols-safety", ocadProject((event) => {
      reducedWhite(event);
      const course = event.courses.find((each) => each.name === "A")!;
      course.symbolHiding = [{ underlay: OCAD_UNDERLAY, hiddenEverywhere: ["520.0"], hiddenInWhite: [] }];
    }));
    try {
      await openPage(pane, "mapSymbols");
      const notices = pane.getByTestId("symbol-hiding-notices").getByTestId("symbol-hiding-notice");
      await expect(notices).toHaveCount(1);
      await expect(notices.first()).toHaveClass(/warning/);
      await expect(notices.first()).toContainText("520.0");
      await pane.getByTestId("open-group-技術記号 6xx").click();
      await expect(pane.getByTestId("symbol-row-601.0")).toBeVisible();
      await expect(pane.locator('[data-testid^="omitted-north-line-"]')).toHaveCount(0);

      await openPage(pane, "white");
      await expect(pane.getByTestId("white-ocad")).toBeVisible();

      await openPage(pane, "northLines");
      await pane.getByTestId("course-north-lines-omit").click();
      await openPage(pane, "mapSymbols");
      await pane.getByTestId("open-group-技術記号 6xx").click();
      const omitted = await pane.locator('[data-testid^="omitted-north-line-"]').evaluateAll((rows) => rows.map((row) => (row as HTMLElement).dataset.testid));
      expect(omitted).toEqual(["omitted-north-line-601.0", "omitted-north-line-601.1"]);
    } finally {
      await window.close();
    }
  });

  test("CopyingToAnotherCourseOverwritesItsHiddenSymbols", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "symbols-copy");
    try {
      await openPage(pane, "mapSymbols");
      await pane.getByTestId(`open-group-${VEGETATION}`).click();
      await pane.getByTestId("hide-everywhere-406.0").click();
      await drawn(pane);
      await pane.getByTestId("symbol-hiding-menu").click();
      await pane.getByTestId("symbol-hiding-copy").click();
      await expect(pane.getByTestId("copy-hiding-confirm")).toBeDisabled();
      await pane.getByTestId("copy-target-RB").check();
      await takeScreen(pane, `${browserName}-editor-map-symbols-copy`, pane.getByTestId("copy-hiding"));
      await pane.getByTestId("copy-hiding-confirm").click();
      await drawn(pane);
      expect(await hiddenEverywhere(pane, "RB")).toEqual(["406.0"]);
      expect(await hiddenEverywhere(pane, "RA")).toEqual([]);
      expect((await mapState(pane)).undo.name).toBe("ほかのコースへ写す");
      await expect(pane.getByTestId("copy-hiding")).toHaveCount(0);
    } finally {
      await window.close();
    }
  });

  test("DrawingHiddenSymbolsShowsANoticeOnBothBoxesWithoutChangingTheFile", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "symbols-draw-hidden", ocadProject(reducedWhite));
    try {
      await openPage(pane, "mapSymbols");
      const shown = await belowLayer(pane);
      await pane.getByTestId(`open-group-${VEGETATION}`).click();
      await pane.getByTestId("hide-everywhere-406.0").click();
      await drawn(pane);
      await expect.poll(async () => (await belowLayer(pane)).scene).not.toBe(shown.scene);
      const saved = await committedProject(pane);
      const undoName = (await mapState(pane)).undo.name;

      await pane.getByTestId("hidden-symbols-badge").click();
      await drawn(pane);
      await expect.poll(async () => (await belowLayer(pane)).scene).toBe(shown.scene);
      expect(await committedProject(pane)).toBe(saved);
      expect((await mapState(pane)).undo.name).toBe(undoName);
      const notice = "隠した記号も描いているので、隠した記号と記号を減らした地図は画面に出ていません";
      await expect(pane.getByTestId("drawing-hidden-notice")).toContainText(notice);
      await openPage(pane, "white");
      await expect(pane.getByTestId("drawing-hidden-notice")).toContainText(notice);
      await expect(pane.getByTestId("white-list-empty")).toHaveCount(0);

      await openPage(pane, "mapSymbols");
      await pane.getByTestId("hide-again").click();
      await drawn(pane);
      await expect(pane.getByTestId("drawing-hidden-notice")).toHaveCount(0);
      await expect.poll(async () => (await belowLayer(pane)).scene).not.toBe(shown.scene);
    } finally {
      await window.close();
    }
  });

  test("TheMapSymbolsPageNeedsAChosenCourse", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "symbols-no-course");
    try {
      await openPage(pane, "mapSymbols");
      expect((await mapState(pane)).page.panels).toEqual(["mapSymbols"]);
      await pane.getByTestId("course-picker").selectOption("");
      await drawn(pane);
      const page = (await mapState(pane)).page;
      expect(page.name).toBe("mapSymbols");
      expect(page.emptyCourse).toBe(true);
      expect(page.panels).toEqual([]);
      await expect(pane.getByTestId("empty-course-page")).toBeVisible();
      await expect(pane.getByTestId("symbol-tree")).toBeHidden();
    } finally {
      await window.close();
    }
  });

  test("TheBadgeCountsTheUsedSymbolsHiddenOnTheScreenAndSwitchesDrawingEverything", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "symbols-badge");
    try {
      const badge = pane.getByTestId("hidden-symbols-badge");
      await openPage(pane, "mapSymbols");
      await expect(badge).toBeHidden();
      await pane.getByTestId(`open-group-${VEGETATION}`).click();
      await pane.getByTestId("hide-everywhere-406.0").click();
      await expect(badge).toHaveText("記号を 1 個隠しています");
      await expect(badge).toHaveAttribute("title", "地図で使っている記号だけを数えます。押すと「隠した記号も描く」を切り替えます");

      await openPage(pane, "white");
      await pane.getByTestId("white-content-mapWithoutHiddenSymbols").click();
      await openPage(pane, "mapSymbols");
      await pane.getByTestId(`open-group-${VEGETATION}`).click();
      await pane.getByTestId("hide-inWhite-403.0").click();
      await expect(badge).toHaveText("記号を 2 個隠しています");
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-hidden-symbols-badge.png`) });
      await openPage(pane, "white");
      await pane.getByTestId("white-content-white").click();
      await expect(badge).toHaveText("記号を 1 個隠しています");

      await chooseCourse(pane, "RA");
      await expect(badge).toBeHidden();
      await chooseCourse(pane, "A");
      await expect(badge).toHaveText("記号を 1 個隠しています");

      await badge.click();
      await expect(badge).toHaveText("隠した記号も描いています");
      await badge.click();
      await expect(badge).toHaveText("記号を 1 個隠しています");
      await enterStage(pane, 1);
      await expect(badge).toBeHidden();
    } finally {
      await window.close();
    }
  });

  test("TheBadgeRisesAboveTheDockOnlyWhenItWouldOverlapIt", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "symbols-badge-rise", ocadProject((event) => {
      const course = event.courses.find((each) => each.name === "A")!;
      course.symbolHiding = [{ underlay: OCAD_UNDERLAY, hiddenEverywhere: ["406.0"], hiddenInWhite: [] }];
    }));
    try {
      const badge = pane.getByTestId("hidden-symbols-badge");
      await enterStage(pane, 3);
      await expect(badge).toHaveText("記号を 1 個隠しています");
      const overlaps = async () => {
        const badgeBox = (await badge.boundingBox())!;
        const dockBox = (await pane.getByTestId("dock").boundingBox())!;
        return { beside: badgeBox.x + badgeBox.width + 8 <= dockBox.x, above: badgeBox.y + badgeBox.height <= dockBox.y, bottom: badgeBox.y + badgeBox.height };
      };
      const wide = await overlaps();
      expect(wide.beside).toBe(true);
      const areaBox = (await pane.getByTestId("map-area").boundingBox())!;
      expect(areaBox.y + areaBox.height - wide.bottom).toBeCloseTo(12, 0);

      await pane.setViewportSize({ width: 820, height: 800 });
      await drawn(pane);
      await expect.poll(async () => (await overlaps()).above).toBe(true);
      expect((await overlaps()).beside).toBe(false);
    } finally {
      await window.close();
    }
  });

  test("TheTreeKeysMoveOpenCloseSwitchColumnsAndCheck", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "symbols-tree-keys", ocadProject(reducedWhite));
    try {
      await openPage(pane, "mapSymbols");
      await pane.getByTestId("symbol-tree-keys").focus();
      await treeKey(pane, "ArrowDown");
      expect(await treeCursor(pane)).toBe(`symbol-group-${VEGETATION}`);
      await treeKey(pane, "ArrowRight");
      await expect(pane.getByTestId("symbol-row-403.0")).toBeVisible();
      await treeKey(pane, "ArrowRight");
      expect(await treeCursor(pane)).toBe("symbol-row-403.0");
      await treeKey(pane, "ArrowDown");
      expect(await treeCursor(pane)).toBe("symbol-row-406.0");
      await treeKey(pane, "Tab");
      await expect(pane.getByTestId("hide-inWhite-406.0")).toHaveClass(/cursor/);
      await treeKey(pane, "Tab");
      await expect(pane.getByTestId("symbol-tree-keys")).not.toBeFocused();

      await pane.getByTestId("symbol-tree-keys").focus();
      await treeKey(pane, " ");
      expect(await hiddenInWhite(pane, "A")).toEqual(["406.0"]);
      await treeKey(pane, "Shift+Tab");
      await expect(pane.getByTestId("hide-everywhere-406.0")).toHaveClass(/cursor/);
      await treeKey(pane, " ");
      expect(await hiddenEverywhere(pane, "A")).toEqual(["406.0"]);
      await treeKey(pane, " ");
      expect(await hiddenEverywhere(pane, "A")).toEqual([]);
      await treeKey(pane, "ArrowLeft");
      expect(await treeCursor(pane)).toBe(`symbol-group-${VEGETATION}`);
      await treeKey(pane, "ArrowLeft");
      await expect(pane.getByTestId("symbol-row-403.0")).toHaveCount(0);
      await treeKey(pane, "ArrowUp");
      await treeKey(pane, "ArrowDown");
      expect(await treeCursor(pane)).not.toBe(`symbol-group-${VEGETATION}`);
    } finally {
      await window.close();
    }
  });

  test("SpaceDoesNothingWhereTheCheckCannotBePressed", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "symbols-space");
    try {
      await openPage(pane, "mapSymbols");
      await pane.getByTestId("symbol-tree-keys").focus();
      await treeKey(pane, "ArrowDown");
      await treeKey(pane, "Tab");
      await expect(pane.getByTestId(`hide-inWhite-group-${VEGETATION}`)).toHaveClass(/cursor/);
      await treeKey(pane, " ");
      expect(await hiddenEverywhere(pane, "A")).toEqual([]);
      expect(await hiddenInWhite(pane, "A")).toEqual([]);
      await treeKey(pane, "Shift+Tab");
      await treeKey(pane, " ");
      expect(await hiddenEverywhere(pane, "A")).toEqual(["403.0", "406.0"]);

      await chooseCourse(pane, "RA");
      await pane.getByTestId("symbol-tree-keys").focus();
      await treeKey(pane, "ArrowDown");
      await treeKey(pane, "Tab");
      await expect(pane.getByTestId("symbol-tree-keys")).not.toBeFocused();
    } finally {
      await window.close();
    }
  });

  test("RealKeysReachTheTreeAfterACheckIsPressed", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "symbols-real-keys", ocadProject(reducedWhite));
    try {
      await openPage(pane, "mapSymbols");
      await pane.getByTestId(`open-group-${VEGETATION}`).click();
      await pane.getByTestId(`hide-everywhere-group-${VEGETATION}`).click();
      await drawn(pane);
      expect(await hiddenEverywhere(pane, "A")).not.toEqual([]);
      await treeKey(pane, " ");
      expect(await hiddenEverywhere(pane, "A")).toEqual([]);
      await treeKey(pane, "Tab");
      await treeKey(pane, " ");
      expect(await hiddenInWhite(pane, "A")).not.toEqual([]);
    } finally {
      await window.close();
    }
  });

  test("FindInTheEditMenuMovesToTheSearchFieldOnlyOnTheMapSymbolsPage", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "symbols-find");
    try {
      const find = browserName === "webkit" ? "Meta+f" : "Control+f";
      await openPage(pane, "white");
      await pane.getByTestId("map-canvas").focus();
      await pane.keyboard.press(find);
      await expect(pane.getByTestId("map-canvas")).toBeFocused();

      await openPage(pane, "mapSymbols");
      await pane.getByTestId("map-canvas").focus();
      await expect(pane.getByTestId("symbol-search")).not.toBeFocused();
      await pane.keyboard.press(find);
      await expect(pane.getByTestId("symbol-search")).toBeFocused();
      await pane.keyboard.type("505");
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-map-symbols-search.png`) });
      await expect(pane.getByTestId("symbol-row-505.0")).toBeVisible();
      await expect(pane.getByTestId("symbol-row-406.0")).toHaveCount(0);
      await expect(pane.getByTestId("symbol-search")).toBeFocused();
    } finally {
      await window.close();
    }
  });

  test("TheHidingNoteIsTheMapSymbolsPageHeaderInfoAndNoOtherPageHasOne", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "symbols-header-info");
    try {
      const pages = (await mapState(pane)).page.outline.flatMap((stage) => stage.pages.map((page) => page.name));
      const withInfo: string[] = [];
      for (const page of pages) {
        await pane.getByTestId("page-menu").selectOption(page);
        await drawn(pane);
        if ((await pane.locator(".page-header [data-testid^=info-]").count()) > 0) withInfo.push(page);
      }
      expect(withInfo).toEqual(["mapSymbols"]);
      await pane.getByTestId("page-menu").selectOption("mapSymbols");
      await drawn(pane);
      await pane.locator(".page-header").getByTestId("info-symbol-hiding").click();
      await expect(pane.locator(".page-header").getByTestId("info-note")).toHaveText("ここで隠した記号は、このコースの地図からだけ消えます。ほかのコースと下絵のファイルはそのままです。");
    } finally {
      await window.close();
    }
  });

  test("TheSymbolHidingMenuCopiesAndClearsOnlyWhenSomethingIsHidden", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "symbols-menu", ocadProject(withoutMask));
    try {
      await openPage(pane, "mapSymbols");
      await pane.getByTestId("symbol-hiding-menu").click();
      const items = pane.getByTestId("symbol-hiding-menu").locator("..").getByRole("menuitem");
      await expect(items).toHaveText(["ほかのコースへ写す…", "隠すのをすべてやめる"]);
      await expect(pane.getByTestId("symbol-hiding-copy")).toBeEnabled();
      await expect(pane.getByTestId("symbol-hiding-clear")).toBeDisabled();
      await pane.getByTestId("symbol-hiding-copy").click();
      await expect(pane.getByTestId("copy-hiding")).toBeVisible();
      await pane.getByTestId("copy-hiding-cancel").click();

      await pane.getByTestId(`open-group-${VEGETATION}`).click();
      await pane.getByTestId("hide-everywhere-406.0").click();
      await drawn(pane);
      await pane.getByTestId("symbol-hiding-menu").click();
      await expect(pane.getByTestId("symbol-hiding-clear")).toBeEnabled();
      await pane.getByTestId("symbol-hiding-clear").click();
      await drawn(pane);
      expect(await hiddenEverywhere(pane, "A")).toEqual([]);
      expect((await mapState(pane)).undo.name).toBe("隠すのをすべてやめる");
    } finally {
      await window.close();
    }
  });
});
