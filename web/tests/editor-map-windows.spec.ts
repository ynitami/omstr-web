import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { screensDir } from "./support/environment.ts";
import { decodePng } from "./support/png.ts";
import { canvasBox, chooseSlot, clickMap, committedProject, controlPosition, drawn, dragMap, enterStage, launchWithProject, mapState, mapView, pageOfIn } from "./support/mapPage.ts";
import { paperProject, sheetsOf } from "./support/sheetPage.ts";

const CENTRE = { x: 33, y: -36 };
const ON_THE_LINE = { x: 33, y: -86 };

function manualWindowProject() {
  return paperProject([
    { id: "sheet-1", name: "シート 1", drawsTitle: false, windows: [{ id: "window-a", course: "a", at: { x: 100, y: 100 }, shape: "rectangle", manual: { width: 100, height: 100, mapCenter: CENTRE } }] },
  ]);
}

async function openStageFour(pane: Page): Promise<void> {
  await enterStage(pane, 4);
  await pane.evaluate((centre) => window.omstrEditorTesting!.setViewport(centre, 4), CENTRE);
  await drawn(pane);
  await pane.getByTestId("course-picker").selectOption({ label: "紙 A" });
  await drawn(pane);
  await pane.getByTestId("page-menu").selectOption("printArea");
  await drawn(pane);
}

async function selectWindowOnTheMap(pane: Page): Promise<void> {
  await clickMap(pane, ON_THE_LINE);
  await drawn(pane);
  const state = await mapState(pane);
  expect(state.selectedWindow).toBe("window-a");
  expect(state.page.name).toBe("sheets");
  expect(state.paper).toBe(false);
}

async function frameOf(pane: Page) {
  return sheetsOf(await committedProject(pane))[0].windows[0].manualFrame!;
}

test.describe("地図の上の窓", () => {
  test("PressingTheWindowLineOpensTheSheetAndSelectsTheWindowOnTheMap", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-window-press", manualWindowProject());
    try {
      await enterStage(pane, 2);
      await pane.getByTestId("course-picker").selectOption({ label: "紙 A" });
      await drawn(pane);
      const pageOfStageTwo = (await mapState(pane)).page.name;
      await clickMap(pane, ON_THE_LINE);
      await drawn(pane);
      expect((await mapState(pane)).page.name).toBe(pageOfStageTwo);
      expect((await mapState(pane)).selectedWindow).toBeNull();

      await openStageFour(pane);
      await selectWindowOnTheMap(pane);
      await expect(pane.getByTestId("sheet-settings")).toBeVisible();
      await expect(pane.getByTestId("window-row-1")).toHaveAttribute("aria-selected", "true");
    } finally {
      await projects.close();
    }
  });

  test("TheCentreOfASelectedManualWindowWinsOverTheCourseAndMovesWhatTheWindowShows", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-window-centre", manualWindowProject());
    try {
      await openStageFour(pane);
      await selectWindowOnTheMap(pane);
      const before = await committedProject(pane);
      const count = (await mapState(pane)).undo.count;
      await dragMap(pane, CENTRE, { x: CENTRE.x + 3, y: CENTRE.y + 2 });
      const frame = await frameOf(pane);
      expect(frame.mapCenter.x).toBeCloseTo(CENTRE.x + 3, 0);
      expect(frame.mapCenter.y).toBeCloseTo(CENTRE.y + 2, 0);
      expect([frame.width, frame.height]).toEqual([100, 100]);
      expect(controlPosition(await committedProject(pane), "41")).toEqual(controlPosition(before, "41"));
      expect((await mapState(pane)).undo.count).toBe(count + 1);
    } finally {
      await projects.close();
    }
  });

  test("DraggingTheEdgeOfASelectedManualWindowOnTheMapResizesIt", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-window-edge", manualWindowProject());
    try {
      await openStageFour(pane);
      await selectWindowOnTheMap(pane);
      await dragMap(pane, { x: CENTRE.x + 50, y: CENTRE.y }, { x: CENTRE.x + 60, y: CENTRE.y });
      const frame = await frameOf(pane);
      expect(frame.width).toBeCloseTo(120, 0);
      expect(frame.height).toBe(100);
      expect(frame.mapCenter).toEqual(CENTRE);
    } finally {
      await projects.close();
    }
  });

  test("WindowMarksOnTheMapAnswerOnlyTheSelectToolAndHandlesAreDrawnLast", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-window-tools", manualWindowProject());
    try {
      await openStageFour(pane);
      await chooseSlot(pane, "descriptionTable");
      await clickMap(pane, ON_THE_LINE);
      await drawn(pane);
      expect((await mapState(pane)).selectedWindow).toBeNull();
      expect((await mapState(pane)).page.name).toBe("printArea");

      await chooseSlot(pane, "select");
      await selectWindowOnTheMap(pane);
      const kinds = await pane.evaluate(() => window.omstrEditorTesting!.overlayKinds());
      expect(kinds.slice(-3)).toEqual(["window-edge-handle", "window-center-handle", "window-center-cross"]);
      expect(kinds).toContain("window-symbol-outline");

      const view = await mapView(pane);
      const box = await canvasBox(pane);
      const centre = pageOfIn(view, box, CENTRE);
      const picture = await pane.screenshot({ clip: { x: centre.x - 10, y: centre.y - 10, width: 20, height: 20 } });
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-map-window-handles.png`) });
      const shot = decodePng(picture);
      const scale = shot.width / 20;
      const at = (dx: number, dy: number) => {
        const index = (Math.round((10 + dy) * scale) * shot.width + Math.round((10 + dx) * scale)) * 4;
        return Array.from(shot.data.slice(index, index + 3));
      };
      for (const pixel of [at(-4, -4), at(4, -4), at(-4, 4), at(4, 4)]) expect(pixel, JSON.stringify(pixel)).toEqual([255, 255, 255]);
    } finally {
      await projects.close();
    }
  });
});
