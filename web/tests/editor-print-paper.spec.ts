import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { screensDir } from "./support/environment.ts";
import { drawn, dragMap, enterStage, launchWithProject, mapState, pageOf } from "./support/mapPage.ts";
import { openFindingsPage } from "./support/findingsScenes.ts";
import { PAPER_COURSES } from "./support/sheetPage.ts";
import { areaAround, centreOf, choosePaper, drawnFrame, openPrintAreaPage, PAPERS, printAreaProject, sizeOf, storedArea, titleAnchor, undoCount, useFrameTool, type Area } from "./support/printArea.ts";

const CENTRE = { x: 30, y: -30 };

function expectArea(actual: Area | undefined, expected: Area): void {
  expect(actual).toBeDefined();
  for (const side of ["minX", "minY", "maxX", "maxY"] as const) expect(actual![side], side).toBeCloseTo(expected[side], 6);
}

async function titleText(pane: Page): Promise<unknown> {
  return pane.evaluate(() => window.omstrEditorTesting!.overlayMarks("print-title-text").map((mark) => [mark.from, mark.to]));
}

async function title(pane: Page): Promise<string> {
  return (await pane.getByTestId("print-area-title").textContent()) ?? "";
}

test.describe("印刷範囲の用紙", () => {
  test("TheFrameIsThePaperAtThePrintScaleAndAPaperSizedAreaKeepsItsPaper", async ({ playwright, browserName }) => {
    const atFifteen = areaAround(CENTRE, 445.5, 315);
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "print-paper-scale", printAreaProject({ a: { printScale: 15000, printArea: atFifteen } }));
    try {
      await openPrintAreaPage(pane);
      expect(await title(pane)).toBe("A4 横・1:15000");
      const onTheMap: Record<string, [number, number]> = {
        "A5 縦": [222, 315],
        "A5 横": [315, 222],
        "A4 縦": [315, 445.5],
        "A4 横": [445.5, 315],
        "A3 縦": [445.5, 630],
        "A3 横": [630, 445.5],
      };
      for (const paper of PAPERS) {
        await choosePaper(pane, paper.size, paper.orientation);
        const [width, height] = onTheMap[paper.title];
        expectArea(await storedArea(pane), areaAround(CENTRE, width, height));
        expect(await title(pane)).toBe(`${paper.title}・1:15000`);
        expectArea(await drawnFrame(pane), areaAround(CENTRE, width, height));
      }

      await pane.getByTestId("page-menu").selectOption("courseSettings");
      await drawn(pane);
      await pane.getByTestId("course-print-scale").selectOption("10000");
      await drawn(pane);
      expectArea(await storedArea(pane), areaAround(CENTRE, 420, 297));
    } finally {
      await projects.close();
    }
  });

  test("ThePaperNameFollowsTheFrameWhileItIsDragged", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "print-paper-name", printAreaProject({ a: { printArea: areaAround(CENTRE, 297, 210) } }));
    try {
      await openPrintAreaPage(pane);
      await useFrameTool(pane);
      const before = await titleAnchor(pane);
      expect(before.x).toBeCloseTo(CENTRE.x - 148.5, 6);
      expect(before.y).toBeCloseTo(CENTRE.y + 105, 6);
      const start = await pageOf(pane, { x: 40, y: -40 });
      const end = await pageOf(pane, { x: 60, y: -60 });
      await pane.mouse.move(start.x, start.y);
      await pane.mouse.down();
      await pane.mouse.move(end.x, end.y, { steps: 8 });
      await drawn(pane);
      expect((await mapState(pane)).previewing).toBe(true);
      expect(await undoCount(pane)).toBe(0);
      const frame = await drawnFrame(pane);
      const during = await titleAnchor(pane);
      expect(during.x).toBeCloseTo(frame.minX, 6);
      expect(during.y).toBeCloseTo(frame.maxY, 6);
      expect(during.x - before.x).toBeCloseTo(20, 0);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-print-paper-dragging.png`) });
      await pane.mouse.up();
      await drawn(pane);
      expect(await undoCount(pane)).toBe(1);
    } finally {
      await projects.close();
    }
  });

  test("ThePanelOffersTheSixPapersAndWarnsWhenTheFrameDoesNotHoldTheCourse", async ({ playwright, browserName }) => {
    const away = areaAround({ x: 600, y: -600 }, 148, 210);
    const tight = areaAround({ x: 26.5, y: -33.5 }, 37, 52.5);
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "print-paper-warning", printAreaProject({ a: { printArea: away }, b: { printScale: 2500, printArea: tight } }));
    try {
      await openPrintAreaPage(pane);
      await expect(pane.getByTestId("print-paper-size").locator("button")).toHaveText(["A5", "A4", "A3"]);
      await expect(pane.getByTestId("print-paper-orientation").locator("button")).toHaveText(["縦", "横"]);
      await expect(pane.getByTestId("print-area-warning")).toHaveText("コースが印刷範囲（A5 縦）に入りません。入らない所は印刷しません");
      await choosePaper(pane, "a3", "landscape");
      await expect(pane.getByTestId("print-area-warning")).toHaveText("コースが印刷範囲（A3 横）に入りません。入らない所は印刷しません");
      await pane.getByTestId("print-area-reset").click();
      await drawn(pane);
      await expect(pane.getByTestId("print-area-warning")).toHaveCount(0);

      await pane.getByTestId("course-picker").selectOption({ label: "紙 B" });
      await drawn(pane);
      await expect(pane.getByTestId("print-area-title")).toHaveText("A5 縦・1:2500");
      await expect(pane.getByTestId("print-area-warning")).toHaveText("コースが印刷範囲（A5 縦）に入りません。入らない所は印刷しません");
      await choosePaper(pane, "a3", "landscape");
      await expect(pane.getByTestId("print-area-warning")).toHaveCount(0);
    } finally {
      await projects.close();
    }
  });

  test("TheScreenShowsTheAreaThePrintedPaperHolds", async ({ playwright, browserName }) => {
    const area = areaAround(CENTRE, 210, 297);
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "print-paper-screen", printAreaProject({ a: { printArea: area } }));
    try {
      await openPrintAreaPage(pane);
      expectArea(await drawnFrame(pane), area);
      const shade = await pane.evaluate(() => window.omstrEditorTesting!.overlayPoints("print-shade"));
      for (const corner of [{ x: area.minX, y: area.minY }, { x: area.maxX, y: area.minY }, { x: area.maxX, y: area.maxY }, { x: area.minX, y: area.maxY }]) {
        expect(shade.some((point) => Math.abs(point.x - corner.x) < 1e-6 && Math.abs(point.y - corner.y) < 1e-6), JSON.stringify(corner)).toBe(true);
      }
    } finally {
      await projects.close();
    }
  });

  test("ACourseThatDoesNotFitItsPaperIsANoticeThatOpensThePrintAreaPage", async ({ playwright, browserName }) => {
    const away = areaAround({ x: 600, y: -600 }, 148, 210);
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "print-paper-notice", printAreaProject({ a: { printArea: away } }));
    try {
      await openFindingsPage(pane);
      const row = pane.getByTestId("finding-row").filter({ hasText: "印刷範囲（A5 縦）に入りません" });
      await expect(row.getByTestId("finding-heading")).toHaveText("注意・コースが印刷範囲（A5 縦）に入りません（1:10000）");
      await expect(row.getByTestId("finding-destination")).toHaveText("印刷範囲を見る →");
      await row.getByTestId("finding-destination").click();
      await drawn(pane);
      const state = await mapState(pane);
      expect(state.page.name).toBe("printArea");
      expect(state.course).toBe("a");
      expect(state.selection).toBeNull();
      await expect(pane.getByTestId("print-area-warning")).toBeVisible();
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-print-paper-notice.png`) });
      await pane.getByTestId("print-area-reset").click();
      await drawn(pane);
      await openFindingsPage(pane);
      await expect(pane.getByTestId("finding-row").filter({ hasText: "印刷範囲" })).toHaveCount(0);
    } finally {
      await projects.close();
    }
  });

  test("AnUnmatchedAreaIsShownInTheFrameOfThePaperThatHoldsItAndTheFileStaysUntilMoved", async ({ playwright, browserName }) => {
    const courses = [...PAPER_COURSES, { id: "c", name: "紙 C", controls: ["s", "41", "42", "f"] }, { id: "d", name: "紙 D", controls: ["s", "41", "42", "f"] }];
    const cases = {
      a: { area: areaAround(CENTRE, 148, 200), shown: "A5 縦", size: [148, 210] },
      b: { area: areaAround(CENTRE, 148.02, 200), shown: "A4 縦", size: [210, 297] },
      c: { area: areaAround(CENTRE, 500, 200), shown: "A3 横", size: [420, 297] },
      d: { area: areaAround(CENTRE, 200, 500), shown: "A3 縦", size: [297, 420] },
    } as const;
    const frames = Object.fromEntries(Object.entries(cases).map(([id, each]) => [id, { printArea: each.area }]));
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "print-paper-unmatched", printAreaProject(frames, courses));
    try {
      for (const [id, each] of Object.entries(cases)) {
        await openPrintAreaPage(pane, courses.find((course) => course.id === id)!.name);
        expect(await title(pane), id).toBe(`${each.shown}・1:10000`);
        expectArea(await drawnFrame(pane), areaAround(CENTRE, each.size[0], each.size[1]));
        await expect(pane.getByTestId("print-area-note")).toHaveText("ファイルの印刷範囲は用紙の大きさに合わないので、入る用紙の枠で見せています。枠を動かすか用紙を選ぶと書き直します");
        expect(await storedArea(pane, id)).toEqual(each.area);
      }
      expect(await undoCount(pane)).toBe(0);
      await openPrintAreaPage(pane, "紙 A");
      await useFrameTool(pane);
      await dragMap(pane, { x: 40, y: -40 }, { x: 50, y: -45 });
      const moved = await storedArea(pane, "a");
      expect(sizeOf(moved!)[0]).toBeCloseTo(148, 6);
      expect(sizeOf(moved!)[1]).toBeCloseTo(210, 6);
      expect(centreOf(moved!).x).toBeCloseTo(CENTRE.x + 10, 0);
      await expect(pane.getByTestId("print-area-note")).toHaveCount(0);
    } finally {
      await projects.close();
    }
  });
  test("DraggingAControlKeepsTheFirstFrameUntilItIsReleased", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "print-paper-first-drag", printAreaProject());
    try {
      await openPrintAreaPage(pane);
      expect(await title(pane)).toBe("A4 縦・1:10000");
      await enterStage(pane, 2);
      await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 130, y: -30 }, 2));
      await drawn(pane);
      const before = await drawnFrame(pane);
      expect(sizeOf(before)[0]).toBeCloseTo(210, 6);
      const nameBefore = await titleText(pane);
      expect(nameBefore).not.toEqual([]);
      const start = await pageOf(pane, { x: 47, y: -26 });
      const end = await pageOf(pane, { x: 260, y: -26 });
      await pane.mouse.move(start.x, start.y);
      await pane.mouse.down();
      await pane.mouse.move(end.x, end.y, { steps: 8 });
      await drawn(pane);
      expect((await mapState(pane)).previewing).toBe(true);
      expectArea(await drawnFrame(pane), before);
      expect(await titleText(pane)).toEqual(nameBefore);

      await pane.mouse.up();
      await drawn(pane);
      const after = await drawnFrame(pane);
      expect(sizeOf(after)[0]).toBeCloseTo(297, 6);
      expect(sizeOf(after)[1]).toBeCloseTo(210, 6);
      expect(await titleText(pane)).not.toEqual(nameBefore);
      expect(await storedArea(pane)).toBeUndefined();
      await openPrintAreaPage(pane);
      expect(await title(pane)).toBe("A4 横・1:10000");
    } finally {
      await projects.close();
    }
  });
});
