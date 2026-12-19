import { expect, test, type Page } from "@playwright/test";
import { launchProjects } from "./support/projects.ts";
import { chooseSlot, drawn, enterStage, forkedRelayEvent, importProject, launchWithProject, mapState, openInEditor, pageOf, type Point } from "./support/mapPage.ts";

const CONTROL_31 = { x: 40, y: -10 };
const EMPTY = { x: 20, y: -60 };

async function hover(page: Page, point: Point): Promise<void> {
  const at = await pageOf(page, point);
  await page.mouse.move(at.x, at.y);
  await drawn(page);
}

async function overlayKinds(page: Page): Promise<string[]> {
  return page.evaluate(() => window.omstrEditorTesting!.overlayKinds());
}

async function statusLines(page: Page): Promise<string[]> {
  return page.getByTestId("canvas-status").locator("li").allTextContents();
}

async function cursor(page: Page): Promise<string> {
  return page.getByTestId("map-canvas").evaluate((canvas) => getComputedStyle(canvas).cursor);
}

test.describe("光らせる物と状態の文", () => {
  test("HoverLightsWhatRustSaysAndLeavingTheCanvasClearsIt", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "hover-lights");
    try {
      await enterStage(pane, 2);
      await hover(pane, CONTROL_31);
      expect(await overlayKinds(pane)).toContain("hover");
      expect((await statusLines(pane)).at(-1)).toBe("コントロール 31: クリックでカードを開き、ドラッグで動かします");
      expect(await cursor(pane)).toBe("pointer");
      await hover(pane, EMPTY);
      expect(await overlayKinds(pane)).not.toContain("hover");
      expect((await statusLines(pane)).some((line) => line.startsWith("コントロール 31") || line.startsWith("レッグ"))).toBe(false);
      expect(await cursor(pane)).toBe("default");
      await hover(pane, CONTROL_31);
      expect(await overlayKinds(pane)).toContain("hover");
      const outline = (await pane.getByTestId("outline").boundingBox())!;
      await pane.mouse.move(outline.x + outline.width / 2, outline.y + outline.height - 10);
      await drawn(pane);
      expect(await overlayKinds(pane)).not.toContain("hover");
      expect(await pane.evaluate(() => window.omstrEditorTesting!.hoverAt())).toBeNull();
      expect((await statusLines(pane)).some((line) => line.startsWith("コントロール 31"))).toBe(false);
    } finally {
      await projects.close();
    }
  });

  test("TheOverviewIsReadOnly", async ({ playwright, browserName }) => {
    const projects = await launchProjects(playwright, browserName, "hover-overview");
    try {
      await importProject(projects.page, "hover-overview", forkedRelayEvent());
      const pane = await openInEditor(projects.page, 0);
      await enterStage(pane, 2);
      await pane.evaluate(() => window.omstrEditorTesting!.show("R", true));
      await drawn(pane);
      expect((await mapState(pane)).overview).toBe(true);
      await hover(pane, { x: 20, y: -10 });
      expect(await overlayKinds(pane)).not.toContain("hover");
      expect(await cursor(pane)).toBe("default");
      await pane.evaluate(() => window.omstrEditorTesting!.show("R", false));
      await drawn(pane);
      await hover(pane, { x: 20.2, y: -10 });
      expect(await overlayKinds(pane)).toContain("hover");
      expect(await cursor(pane)).toBe("pointer");
    } finally {
      await projects.close();
    }
  });

  test("TheStatusNamesTheModeAndTheCrosshairOnlyPlaces", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "status-mode");
    try {
      await enterStage(pane, 2);
      await hover(pane, EMPTY);
      expect((await statusLines(pane))[0]).toBe("モード: 選ぶ");
      expect(await cursor(pane)).toBe("default");
      await chooseSlot(pane, "start");
      expect((await statusLines(pane))[0]).toBe("モード: スタートを置く");
      expect((await statusLines(pane))[1]).toContain("Esc で「選ぶ」に戻ります");
      expect(await cursor(pane)).toBe("crosshair");
      await chooseSlot(pane, "control");
      expect(await cursor(pane)).toBe("crosshair");
      for (const slot of ["curve", "gap", "markedRoute"]) {
        await chooseSlot(pane, slot);
        await hover(pane, EMPTY);
        expect(await cursor(pane), slot).toBe("default");
      }
      await chooseSlot(pane, "gap");
      expect((await statusLines(pane))[0]).toBe("モード: 線を切る");
      await enterStage(pane, 4);
      await chooseSlot(pane, "printArea");
      expect((await statusLines(pane))[0]).toBe("モード: 印刷範囲を動かす");
      expect(await cursor(pane)).toBe("crosshair");
      await enterStage(pane, 1);
      await chooseSlot(pane, "latLong");
      expect(await cursor(pane)).toBe("crosshair");
    } finally {
      await projects.close();
    }
  });

  test("TheBoxBeingDraggedIsDrawnLastAndGoesOnRelease", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "dragged-box");
    try {
      const drags: { stage: number; slot: string; modifier: string | null; kind: string }[] = [{ stage: 2, slot: "select", modifier: "Shift", kind: "marquee-draft" }];
      for (const drag of drags) {
        await enterStage(pane, drag.stage);
        await chooseSlot(pane, drag.slot);
        await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 50, y: -30 }, 6));
        await drawn(pane);
        const start = await pageOf(pane, EMPTY);
        const end = await pageOf(pane, { x: EMPTY.x + 30, y: EMPTY.y + 25 });
        await pane.mouse.move(start.x, start.y);
        if (drag.modifier) await pane.keyboard.down(drag.modifier);
        await pane.mouse.down();
        await pane.mouse.move(end.x, end.y, { steps: 8 });
        await drawn(pane);
        expect((await overlayKinds(pane)).at(-1), drag.kind).toBe(drag.kind);
        await pane.mouse.up();
        if (drag.modifier) await pane.keyboard.up(drag.modifier);
        await drawn(pane);
        expect(await overlayKinds(pane), drag.kind).not.toContain(drag.kind);
      }
      await enterStage(pane, 4);
      await chooseSlot(pane, "printArea");
      const start = await pageOf(pane, EMPTY);
      const end = await pageOf(pane, { x: EMPTY.x + 30, y: EMPTY.y + 25 });
      await pane.mouse.move(start.x, start.y);
      await pane.mouse.down();
      await pane.mouse.move(end.x, end.y, { steps: 8 });
      await drawn(pane);
      expect(await overlayKinds(pane)).not.toContain("print-area-draft");
      await pane.mouse.up();
      await drawn(pane);
    } finally {
      await projects.close();
    }
  });

  test("SpaceShowsTheHandWhileHeld", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "status-space");
    try {
      await enterStage(pane, 2);
      await chooseSlot(pane, "control");
      await hover(pane, EMPTY);
      expect(await cursor(pane)).toBe("crosshair");
      await pane.getByTestId("map-canvas").focus();
      await pane.keyboard.down(" ");
      expect(await cursor(pane)).toBe("grab");
      await pane.keyboard.up(" ");
      expect(await cursor(pane)).toBe("crosshair");
    } finally {
      await projects.close();
    }
  });

  test("ForkBranchStatusReadsAsSwift", async ({ playwright, browserName }) => {
    const projects = await launchProjects(playwright, browserName, "status-fork");
    try {
      await importProject(projects.page, "status-fork", forkedRelayEvent());
      const pane = await openInEditor(projects.page, 0);
      await enterStage(pane, 2);
      await hover(pane, { x: 20, y: -10 });
      expect((await statusLines(pane)).at(-1)).toBe("コントロール 31: クリックでカードを開き、ドラッグで動かします");
      await pane.getByTestId("add-course").click();
      await drawn(pane);
      await chooseSlot(pane, "control");
      await hover(pane, { x: 20, y: -10 });
      expect((await statusLines(pane)).at(-1)?.endsWith("クリックでこのコースに入れます")).toBe(true);
    } finally {
      await projects.close();
    }
  });
});
