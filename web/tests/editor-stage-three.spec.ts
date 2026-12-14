import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { screensDir } from "./support/environment.ts";
import { clickMap, drawn, enterStage, launchWithProject, mapState, pageOf, syntheticEvent, type Point } from "./support/mapPage.ts";
import { anchors, apartFromTheLastClick, distanceToPath, dragFrom, expectSelection, legendPairs, legOf, legPath, lengthOf, pointAlong, STAGE_THREE_SELECT_LEGEND_FROM_SWIFT, storedProject } from "./support/legGrips.ts";

const COURSE = "plain";
const LEG = { from: "cc1", to: "cc2" };
const BEND: Point = { x: 40, y: -36 };
const ON_THE_LINE: Point = { x: 45, y: -33 };
const CORRIDOR_WIDTH_MM = 8;
const KEEPS_LEG_NOTE = "段階 3 ではレッグをまっすぐにしません。段階 2 で消せます";

function stageThreeProject(corridor = true) {
  const positions = [10, 30, 50, 70, 90];
  const controls = positions.map((x, index) => ({ id: `c${index}`, code: String(31 + index), at: { x, y: -30 } }));
  const project = syntheticEvent("段階 3 の計画", controls, [{ id: COURSE, name: "Plain", controls: controls.map((control) => control.id) }]);
  const course = (project.event as { courses: Record<string, unknown>[] }).courses[0];
  course.elements = controls.map((control, index) => ({ control: { circleGaps: [], controlID: control.id, id: `cc${index}` } }));
  course.legs = [{ id: "leg-1-2", from: "c1", to: "c2", gaps: [{ start: 4, length: 1 }], lengthMeasure: "straight", shape: [{ bend: BEND }, {}] }];
  course.printArea = { minX: 0, minY: -60, maxX: 100, maxY: 0 };
  course.mask = {
    edits: [],
    keepClear: { unit: "printMillimetres", value: 4 },
    sections: corridor ? [{ id: "section-corridor", first: "cc0", last: "cc3", style: "corridor", radius: { unit: "groundMetres", value: 75 }, width: { unit: "mapMillimetres", value: CORRIDOR_WIDTH_MM } }] : [],
    whiteContent: "mapWithoutHiddenSymbols",
    whiteOpacityPercent: 80,
  };
  return project;
}

async function openStageThree(pane: Page): Promise<void> {
  await enterStage(pane, 3);
  await pane.getByTestId("course-picker").selectOption(COURSE);
  await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 50, y: -30 }, 6));
  await drawn(pane);
  expect((await mapState(pane)).tool.slot).toBe("select");
}

async function selectLeg(pane: Page): Promise<void> {
  await clickMap(pane, ON_THE_LINE);
  await expectSelection(pane, { kind: "leg", ...LEG });
}

async function bends(pane: Page): Promise<Point[]> {
  return ((await legOf(pane, "c1", "c2", COURSE))?.shape ?? []).flatMap((segment) => (segment.bend ? [segment.bend] : []));
}

async function cardKind(pane: Page): Promise<string | undefined> {
  return (await mapState(pane)).card?.kind;
}

async function mask(pane: Page): Promise<{ whiteOpacityPercent: number }> {
  return ((await storedProject(pane)).event.courses[0] as unknown as { mask: { whiteOpacityPercent: number } }).mask;
}

async function menuTitles(pane: Page, at: Point): Promise<string[]> {
  await clickMap(pane, at, { button: "right" });
  await expect(pane.getByTestId("map-menu")).toBeVisible();
  const titles = await pane.getByTestId("map-menu").locator("[role=menuitem], [data-testid=map-menu-title]").allTextContents();
  await pane.keyboard.press("Escape");
  await drawn(pane);
  return titles.map((title) => title.trim()).filter((title) => title.length > 0);
}

test.describe("段階 3 の取っ手", () => {
  test("SelectingALegInStageThreeShowsItsBendsPlusesAndLegend", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "stage-three-select", stageThreeProject());
    try {
      await openStageThree(pane);
      expect(await legendPairs(pane)).toEqual(STAGE_THREE_SELECT_LEGEND_FROM_SWIFT);
      await selectLeg(pane);
      expect(await cardKind(pane)).toBe("section");
      expect(await anchors(pane, "bend")).toEqual(await bends(pane));
      expect(await anchors(pane, "plus")).toHaveLength(2);
      expect(await legendPairs(pane)).toEqual(STAGE_THREE_SELECT_LEGEND_FROM_SWIFT);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-stage-three-handles.png`) });
    } finally {
      await projects.close();
    }
  });

  test("DraggingABendInStageThreeLightensTheWhiteAndUndoesInOneStep", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "stage-three-drag-bend", stageThreeProject());
    try {
      await openStageThree(pane);
      const saved = (await mask(pane)).whiteOpacityPercent;
      await selectLeg(pane);
      const original = await storedProject(pane);
      const undoCount = (await mapState(pane)).undo.count;
      const start = await pageOf(pane, BEND);
      await apartFromTheLastClick(pane);
      await pane.mouse.move(start.x, start.y);
      await pane.mouse.down();
      for (let y = -37; y >= -44; y -= 1) {
        const at = await pageOf(pane, { x: 40, y });
        await pane.mouse.move(at.x, at.y);
      }
      await drawn(pane);
      expect((await mapState(pane)).lightensWhite).toBe(true);
      await pane.mouse.up();
      await drawn(pane);
      expect((await mapState(pane)).lightensWhite).toBe(false);
      expect((await mask(pane)).whiteOpacityPercent).toBe(saved);
      expect((await bends(pane))[0].y).toBeCloseTo(-44, 2);
      expect(await cardKind(pane)).toBe("section");
      expect(await anchors(pane, "plus")).toHaveLength(2);
      expect((await mapState(pane)).undo.count).toBe(undoCount + 1);
      await pane.keyboard.press("ControlOrMeta+z");
      await drawn(pane);
      expect(await storedProject(pane)).toEqual(original);
    } finally {
      await projects.close();
    }
  });

  test("ClickingABendInStageThreeSelectsItAndTheCardStays", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "stage-three-click-bend", stageThreeProject());
    try {
      await openStageThree(pane);
      expect(await anchors(pane, "bend")).toEqual([]);
      await clickMap(pane, BEND);
      await expectSelection(pane, { kind: "leg", ...LEG });
      expect(await cardKind(pane)).toBe("section");
      await apartFromTheLastClick(pane);
      await clickMap(pane, BEND);
      await expectSelection(pane, { kind: "bend", ...LEG, index: 0 });
      expect(await cardKind(pane)).toBe("section");
    } finally {
      await projects.close();
    }
  });

  test("DraggingAPlusInStageThreeAddsABendAndKeepsTheCard", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "stage-three-plus", stageThreeProject());
    try {
      await openStageThree(pane);
      await selectLeg(pane);
      const [plus] = await anchors(pane, "plus");
      await apartFromTheLastClick(pane);
      await dragFrom(pane, plus, { x: plus.x, y: plus.y - 4 });
      expect(await bends(pane)).toHaveLength(2);
      expect((await mapState(pane)).undo.name).toBe("レッグを曲げる");
      expect(await cardKind(pane)).toBe("section");
    } finally {
      await projects.close();
    }
  });

  test("DeleteOnALegInStageThreeKeepsItsShapeAndSaysWhere", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "stage-three-delete", stageThreeProject());
    try {
      await openStageThree(pane);
      await selectLeg(pane);
      const shape = await bends(pane);
      await pane.keyboard.press("Delete");
      await drawn(pane);
      expect(await bends(pane)).toEqual(shape);
      expect((await legOf(pane, "c1", "c2", COURSE))?.gaps).toEqual([{ start: 4, length: 1 }]);
      expect((await mapState(pane)).pressNote).toBe(KEEPS_LEG_NOTE);
      await expect(pane.getByTestId("map-hint")).toHaveText(KEEPS_LEG_NOTE);
    } finally {
      await projects.close();
    }
  });

  test("RightClickingTheSelectedLegsBendOrLineInStageThreeShowsAMenu", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "stage-three-menu", stageThreeProject());
    try {
      await openStageThree(pane);
      await selectLeg(pane);
      expect(await menuTitles(pane, BEND)).toContain("なめらか");
      expect(await cardKind(pane)).toBe("section");

      await apartFromTheLastClick(pane);
      await selectLeg(pane);
      expect(await menuTitles(pane, ON_THE_LINE)).toEqual(["レッグ 32→33", "ここに曲げ点を足す"]);

      const path = await legPath(pane, "c1", "c2", 64, COURSE);
      const onPath = pointAlong(path, lengthOf(path) * 0.7);
      await apartFromTheLastClick(pane);
      await selectLeg(pane);
      await clickMap(pane, onPath, { button: "right" });
      await pane.getByRole("menuitem", { name: "ここに曲げ点を足す" }).click();
      await drawn(pane);
      expect(await bends(pane)).toHaveLength(2);
      expect((await mapState(pane)).undo.name).toBe("曲げ点を足す");
      const after = await legPath(pane, "c1", "c2", 64, COURSE);
      for (let step = 0; step <= 20; step += 1) expect(distanceToPath(pointAlong(path, (lengthOf(path) * step) / 20), after)).toBeLessThanOrEqual(0.01);
      expect(await cardKind(pane)).toBe("section");
    } finally {
      await projects.close();
    }
  });

  test("TheSectionCardKeepsClearOfTheCorridorAroundTheLeg", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "stage-three-card-place", stageThreeProject());
    try {
      await openStageThree(pane);
      await selectLeg(pane);
      const card = pane.getByTestId("map-card");
      await expect(card).toBeVisible();
      const rect = (await card.boundingBox())!;
      const half = CORRIDOR_WIDTH_MM / 2;
      for (const corner of [{ x: 30, y: -30 - half }, { x: 50, y: -30 - half }, { x: 30, y: -30 + half }]) {
        const at = await pageOf(pane, corner);
        const inside = at.x >= rect.x && at.x <= rect.x + rect.width && at.y >= rect.y && at.y <= rect.y + rect.height;
        expect(inside, JSON.stringify(corner)).toBe(false);
      }
    } finally {
      await projects.close();
    }
  });
});
