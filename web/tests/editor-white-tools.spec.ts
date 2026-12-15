import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { chooseCourse, checkedState, openFindingsPage, reopenEditor } from "./support/findingsScenes.ts";
import { chooseSlot, clickMap, dragMap, drawn, enterStage, launchWithProject, mapState } from "./support/mapPage.ts";
import { cc, clickRow, lineEvent, maskJson, openWhitePage, pressKey, savedMask, whitePage, type SavedEdit } from "./support/whitePage.ts";
import { screensDir } from "./support/environment.ts";

type Point = { x: number; y: number };

const WHOLE_COURSE = [{ id: "whole", first: 0, last: 4 }];

function plainEvent(sections = WHOLE_COURSE) {
  return lineEvent({ name: "白の道具", mask: maskJson(sections) });
}

async function edits(pane: Page): Promise<SavedEdit[]> {
  return (await savedMask(pane))?.edits ?? [];
}

async function drawTool(pane: Page, operation: string, shape: string): Promise<void> {
  await pane.getByTestId("mask-draw").click();
  await pane.getByTestId(`mask-draw-${operation}-${shape}`).click();
  await drawn(pane);
}

function insideTriangles(triangles: number[], point: Point): boolean {
  for (let index = 0; index + 5 < triangles.length; index += 6) {
    const [ax, ay, bx, by, cx, cy] = triangles.slice(index, index + 6);
    const side = (x1: number, y1: number, x2: number, y2: number) => (point.x - x2) * (y1 - y2) - (x1 - x2) * (point.y - y2);
    const [d1, d2, d3] = [side(ax, ay, bx, by), side(bx, by, cx, cy), side(cx, cy, ax, ay)];
    const negative = d1 < 0 || d2 < 0 || d3 < 0;
    const positive = d1 > 0 || d2 > 0 || d3 > 0;
    if (!(negative && positive)) return true;
  }
  return false;
}

async function white(pane: Page) {
  return pane.evaluate(() => window.omstrEditorTesting!.white());
}

test.describe("白の道具", () => {
  test("TheFourHandEditsAreDrawnOnTheMapWithTheMouse", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-tools-draw", plainEvent());
    try {
      await openWhitePage(pane);
      await drawTool(pane, "addToWhiteRange", "rectangle");
      await dragMap(pane, { x: 60, y: -55 }, { x: 90, y: -45 });
      await drawTool(pane, "removeFromWhiteRange", "circle");
      await dragMap(pane, { x: 20, y: -10 }, { x: 24, y: -10 });
      await drawTool(pane, "addWhite", "polygon");
      await clickMap(pane, { x: 40, y: -55 });
      await clickMap(pane, { x: 60, y: -55 });
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-white-drawing.png`) });
      await clickMap(pane, { x: 50, y: -42 }, { clickCount: 2 });
      await drawTool(pane, "removeWhite", "circle");
      await dragMap(pane, { x: 80, y: -5 }, { x: 80, y: -8 });

      const drawnEdits = await edits(pane);
      expect(drawnEdits.map((edit) => edit.operation)).toEqual(["addToWhiteRange", "removeFromWhiteRange", "addWhite", "removeWhite"]);
      expect(drawnEdits[0].shape.rectangle!._0.minX).toBeCloseTo(60, 0);
      expect(drawnEdits[0].shape.rectangle!._0.maxY).toBeCloseTo(-45, 0);
      expect(drawnEdits[1].shape.circle!.center.x).toBeCloseTo(20, 0);
      expect(drawnEdits[1].shape.circle!.radius).toBeCloseTo(4, 0);
      expect(drawnEdits[2].shape.polygon!._0).toHaveLength(3);
      expect((await whitePage(pane)).edits.find((edit) => edit.selected)?.id).toBe(drawnEdits[3].id);
      expect((await mapState(pane)).pendingPoints).toBe(0);

      await drawTool(pane, "addWhite", "rectangle");
      await dragMap(pane, { x: 45, y: -35 }, { x: 55, y: -25 });
      const noticed = (await edits(pane)).at(-1)!.id;
      await checkedState(pane);
      await expect.poll(async () => [...new Set((await whitePage(pane)).notices.map((notice) => notice.edit))]).toEqual([noticed]);

      await pane.getByTestId(`mask-edit-enabled-5`).click();
      await drawn(pane);
      await checkedState(pane);
      await expect.poll(async () => (await whitePage(pane)).notices).toEqual([]);
      await pane.getByTestId("mask-edit-menu-2").click();
      await pane.getByTestId("mask-edit-remove-2").click();
      await drawn(pane);
      for (const row of [4, 3, 2]) {
        await pane.getByTestId(`mask-edit-menu-${row}`).click();
        await pane.getByTestId(`mask-edit-up-${row}`).click();
        await drawn(pane);
      }
      await pane.getByTestId("mask-edit-menu-1").click();
      await expect(pane.getByTestId("mask-edit-up-1")).toBeDisabled();
      await pressKey(pane, "Escape");
      const reordered = await edits(pane);
      expect(reordered.map((edit) => edit.operation)).toEqual(["addWhite", "addToWhiteRange", "addWhite", "removeWhite"]);
      expect([reordered[0].id, reordered[0].isEnabled]).toEqual([noticed, false]);

      for (let step = 0; step < 4; step += 1) await pressKey(pane, "ControlOrMeta+z");
      expect((await edits(pane)).map((edit) => edit.operation)).toEqual(["addToWhiteRange", "removeFromWhiteRange", "addWhite", "removeWhite", "addWhite"]);
      for (let step = 0; step < 4; step += 1) await pressKey(pane, "ControlOrMeta+Shift+z");
      expect(await edits(pane)).toHaveLength(4);

      await drawTool(pane, "addWhite", "polygon");
      await clickMap(pane, { x: 10, y: -50 });
      await clickMap(pane, { x: 20, y: -50 });
      await pressKey(pane, "Escape");
      expect((await mapState(pane)).pendingPoints).toBe(0);
      expect(await edits(pane)).toHaveLength(4);
    } finally {
      await projects.close();
    }
  });

  test("MovingAControlRegeneratesTheWhiteAndKeepsTheEditsAndTheyAreSavedAndReopened", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-tools-move", plainEvent());
    try {
      await openWhitePage(pane);
      await drawTool(pane, "removeWhite", "rectangle");
      await dragMap(pane, { x: 5, y: -58 }, { x: 25, y: -48 });
      const kept = await edits(pane);
      const before = await white(pane);

      await enterStage(pane, 2);
      await chooseSlot(pane, "select");
      await dragMap(pane, { x: 50, y: -30 }, { x: 50, y: -38 });
      await enterStage(pane, 3);
      const moved = await white(pane);
      expect(moved.white!.generation).toBeGreaterThan(before.white!.generation);
      expect(moved.triangles).not.toEqual(before.triangles);
      expect(await edits(pane)).toEqual(kept);
      expect(insideTriangles(moved.triangles, { x: 50, y: -38 })).toBe(false);
      expect(insideTriangles(moved.triangles, { x: 15, y: -53 })).toBe(false);
      expect(insideTriangles(moved.triangles, { x: 50, y: -55 })).toBe(true);

      await reopenEditor(pane, "白の道具");
      await chooseCourse(pane, "plain");
      await enterStage(pane, 3);
      expect(await edits(pane)).toEqual(kept);
      expect((await white(pane)).triangles).toEqual(moved.triangles);
    } finally {
      await projects.close();
    }
  });

  test("TheEditPlusMenuOffersEveryOperationAndShapeAndPicksTheDrawingTool", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-tools-plus", plainEvent());
    try {
      await openWhitePage(pane);
      const tools = (await whitePage(pane)).editTools;
      expect(tools).toHaveLength(4 * 3);
      expect(tools[0].title).toBe("白の範囲を足す・多角形");
      await pane.getByTestId("mask-draw").click();
      await pane.getByTestId(`mask-draw-${tools[0].operation}-${tools[0].shape}`).click();
      await drawn(pane);
      expect((await mapState(pane)).tool.slot).toBe("addWhite");
      expect((await mapState(pane)).dockWhite?.shapes.find((shape) => shape.on)?.value).toBe("polygon");
      expect((await mapState(pane)).dockWhite?.targets.find((target) => target.on)?.value, "＋ の道具は台の選びを替えない").toBe("white");
    } finally {
      await projects.close();
    }
  });

  test("TheWhiteListRemembersItsShapeAndTarget", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-tools-dock", plainEvent());
    try {
      await openWhitePage(pane);
      await expect(pane.getByTestId("dock-white")).toBeHidden();
      await chooseSlot(pane, "addWhite");
      await expect(pane.getByTestId("dock-white")).toBeVisible();
      await pane.getByTestId("dock-white-shape-circle").click();
      await pane.getByTestId("dock-white-target-range").click();
      await drawn(pane);
      const chosen = (await mapState(pane)).dockWhite!;
      expect([chosen.adding, chosen.shapes.find((shape) => shape.on)?.value, chosen.targets.find((target) => target.on)?.value]).toEqual([true, "circle", "range"]);
      await expect(pane.getByTestId("dock-white-shape-circle")).toHaveAttribute("aria-pressed", "true");

      await chooseSlot(pane, "select");
      await expect(pane.getByTestId("dock-white")).toBeHidden();
      await pane.getByTestId("map-canvas").focus();
      await pane.keyboard.press("e");
      await drawn(pane);
      const removing = (await mapState(pane)).dockWhite!;
      expect([removing.adding, removing.title, removing.shapes.find((shape) => shape.on)?.value, removing.targets.find((target) => target.on)?.value]).toEqual([false, "白を消す", "circle", "range"]);
      expect((await mapState(pane)).tool.slot).toBe("removeWhite");
    } finally {
      await projects.close();
    }
  });

  test("TheSectionCardOpensTheWhitePageFromAnotherPage", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-tools-open", plainEvent([]));
    try {
      await openWhitePage(pane);
      await pane.getByTestId("page-menu").selectOption("mapSymbols");
      await drawn(pane);
      await clickMap(pane, { x: 40, y: -30 });
      await pane.getByTestId("card-section").click();
      await drawn(pane);
      expect((await mapState(pane)).page.name).toBe("white");
      expect((await savedMask(pane))!.sections.map((section) => [section.first, section.last])).toEqual([[cc(1), cc(2)]]);

      await clickRow(pane, 4);
      await clickMap(pane, { x: 60, y: -30 });
      await pane.getByTestId("card-section").click();
      await drawn(pane);
      expect((await mapState(pane)).page.name).toBe("white");
    } finally {
      await projects.close();
    }
  });

  test("AWhiteFindingOpensTheWhitePageWithTheHandEditRowSelected", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-tools-finding", plainEvent());
    try {
      await openWhitePage(pane);
      await drawTool(pane, "addWhite", "rectangle");
      await dragMap(pane, { x: 45, y: -35 }, { x: 55, y: -25 });
      const noticed = (await edits(pane)).at(-1)!.id;
      await pressKey(pane, "Escape");
      await enterStage(pane, 2);
      await checkedState(pane);
      await openFindingsPage(pane);
      await pane.getByTestId("finding-row").filter({ has: pane.getByTestId("finding-heading").getByText("注意・白の手修正 1", { exact: true }) }).first().click();
      await drawn(pane);
      const state = await mapState(pane);
      expect(state.stage).toBe(3);
      expect(state.page.name).toBe("white");
      expect(state.white!.edits.find((edit) => edit.selected)?.id).toBe(noticed);
      await expect(pane.getByTestId("mask-edit-1")).toBeInViewport();
      await expect(pane.getByTestId("mask-edit-1")).toHaveClass(/selected/);
    } finally {
      await projects.close();
    }
  });
});
