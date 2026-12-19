import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { screensDir } from "./support/environment.ts";
import { chooseSlot, clickMap, committedProject, drawn, dragMap, enterStage, launchWithProject, mapState, mapView, type Point } from "./support/mapPage.ts";
import { cornerTopLeftOnPaper, farthestMm, grown, mapOfPaper, PAPER_DISTANCE_MM, paperOfMap, pastedFrameOnPaper, TABLE_OUTLINE_GROWTH_PT, type Corner, type Page as PrintedPaper, type PaperRectMm } from "./support/pastedTable.ts";
import { openPrintAreaPage, printAreaProject, storedCourse, undoCount } from "./support/printArea.ts";
import { sheetSceneRecord } from "./support/sheetPdf.ts";
import { openScene, sceneProject, type SceneEvent } from "./support/sheetScenes.ts";

const PLACED = { topLeft: { x: -40, y: 20 }, cellSize: 6 };

async function placement(pane: Page, course = "a") {
  return storedCourse(await committedProject(pane), course).descriptionPlacement;
}

async function pressKeys(pane: Page, keys: string): Promise<void> {
  await pane.getByTestId("map-canvas").focus();
  await pane.keyboard.press(keys);
  await drawn(pane);
}

async function eventOf(pane: Page): Promise<unknown> {
  return (JSON.parse(await committedProject(pane)) as { event: unknown }).event;
}

test.describe("定義表のページ", () => {
  test("TheDescriptionTablePageSettingsChangeTheEventAndUndoInOneStep", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "description-table", printAreaProject({ a: { description: PLACED } }));
    try {
      await openPrintAreaPage(pane);
      await expect(pane.getByTestId("description-summary")).toHaveText("地図に貼ってあります。欄の大きさを替えても左上の位置は動きません");
      await expect(pane.getByTestId("description-cell")).toHaveText("6.0 mm（5〜7）");
      const before = await eventOf(pane);
      await pane.getByTestId("description-cell-larger").click();
      await drawn(pane);
      expect(await placement(pane)).toEqual({ topLeft: PLACED.topLeft, cellSize: 6.5 });
      await expect(pane.getByTestId("description-cell")).toHaveText("6.5 mm（5〜7）");
      expect(await undoCount(pane)).toBe(1);
      await pressKeys(pane, "ControlOrMeta+z");
      expect(await eventOf(pane)).toEqual(before);
      await pressKeys(pane, "ControlOrMeta+Shift+z");
      expect((await placement(pane))?.cellSize).toBe(6.5);

      await pane.getByTestId("description-cell-larger").click();
      await drawn(pane);
      await expect(pane.getByTestId("description-cell-larger")).toBeDisabled();
      expect((await placement(pane))?.cellSize).toBe(7);
      for (const cell of [6.5, 6, 5.5, 5]) {
        await pane.getByTestId("description-cell-smaller").click();
        await drawn(pane);
        expect((await placement(pane))?.cellSize).toBe(cell);
      }
      await expect(pane.getByTestId("description-cell-smaller")).toBeDisabled();
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-description-table-page.png`) });

      const placed = await eventOf(pane);
      const count = await undoCount(pane);
      await pane.getByTestId("description-remove").click();
      await drawn(pane);
      expect(await placement(pane)).toBeUndefined();
      await expect(pane.getByTestId("description-summary")).toHaveText("地図に貼っていません");
      await expect(pane.getByTestId("description-cell")).toHaveCount(0);
      expect(await undoCount(pane)).toBe(count + 1);
      await pressKeys(pane, "ControlOrMeta+z");
      expect(await eventOf(pane)).toEqual(placed);

      await pane.getByTestId("course-picker").selectOption({ label: "紙 B" });
      await drawn(pane);
      await expect(pane.getByTestId("description-summary")).toHaveText("地図に貼っていません");
      await expect(pane.getByTestId("description-remove")).toHaveCount(0);
    } finally {
      await projects.close();
    }
  });
});

const TABLE_SCENE = "map-table-a4-portrait";
const TABLE_COURSE = "A";
const FORKED_COURSE = "RA";
const SWIFT_ROWS = sheetSceneRecord(TABLE_SCENE).pages[0].descriptions!.rows.length;
const EXTRA_VISITS = 40;
const PRINT_SCALE = 15000;
const MOVE_TOOL_NOTE = "定義表は引いて動かします";
const FREE_NOTE = "地図で動かした位置です。「貼り直す」は位置を保ったまま欄の大きさを替えます";
const NOT_PLACED = "地図に貼っていません";
const VARIATION_NOTE = (title: string) => `${title}の定義表です。分岐のあるコースは、バリエーションとチーム×走順の PDF に、そのバリエーションの表を貼ります`;

type Placement = { topLeft: Point; cellSize: number };
type Area = { minX: number; minY: number; maxX: number; maxY: number };

function courseOf(event: SceneEvent, id: string) {
  return event.courses.find((course) => course.id === id)!;
}

function printedPaperOf(event: SceneEvent, course: string): PrintedPaper {
  const found = courseOf(event, course);
  return { paper: [210, 297], printArea: found.printArea!, paperPerCanonical: event.mapScale / found.printScale! };
}

function swiftScene(edit: (event: SceneEvent) => void = () => {}) {
  let event: SceneEvent | null = null;
  const scene = sceneProject(TABLE_SCENE, undefined, (found) => {
    edit(found);
    event = found;
  });
  return { scene, event: event! };
}

function tallTableScene() {
  return swiftScene((event) => {
    const course = courseOf(event, TABLE_COURSE);
    const area = course.printArea!;
    const middle = { x: (area.minX + area.maxX) / 2, y: (area.minY + area.maxY) / 2 };
    const grow = PRINT_SCALE / event.mapScale;
    course.printScale = PRINT_SCALE;
    course.printArea = { minX: middle.x - 105 * grow, maxX: middle.x + 105 * grow, minY: middle.y - 148.5 * grow, maxY: middle.y + 148.5 * grow };
    delete course.descriptionPlacement;
    const finish = course.elements.pop()!;
    const codes = ["31", "33", "36", "32"];
    for (let visit = 0; visit < EXTRA_VISITS; visit++) course.elements.push({ control: { circleGaps: [], controlID: codes[visit % codes.length], id: `visit-${visit}` } });
    course.elements.push(finish);
  });
}

function placedFrame(page: PrintedPaper, placed: Placement, rows: number): PaperRectMm {
  return pastedFrameOnPaper(page, paperOfMap(page, placed.topLeft), rows, placed.cellSize);
}

function mapRectOf(page: PrintedPaper, frame: PaperRectMm): Area {
  const low = mapOfPaper(page, { x: frame.minX, y: frame.minY });
  const high = mapOfPaper(page, { x: frame.maxX, y: frame.maxY });
  return { minX: low.x, minY: low.y, maxX: high.x, maxY: high.y };
}

function centreOf(area: Area): Point {
  return { x: (area.minX + area.maxX) / 2, y: (area.minY + area.maxY) / 2 };
}

async function drawnOutlineOnPaper(pane: Page, page: PrintedPaper): Promise<PaperRectMm | null> {
  const paths = await pane.evaluate(() => window.omstrEditorTesting!.overlayScreenPaths("description-table-outline"));
  if (paths.length === 0) return null;
  expect(paths).toHaveLength(1);
  const { pointsPerMm } = await mapView(pane);
  const onPaper = paths[0].points.map((point) => paperOfMap(page, { x: paths[0].anchor.x + point.x / pointsPerMm, y: paths[0].anchor.y + point.y / pointsPerMm }));
  return { minX: Math.min(...onPaper.map((point) => point.x)), minY: Math.min(...onPaper.map((point) => point.y)), maxX: Math.max(...onPaper.map((point) => point.x)), maxY: Math.max(...onPaper.map((point) => point.y)) };
}

async function outlineGrowthMm(pane: Page, page: PrintedPaper): Promise<number> {
  return (TABLE_OUTLINE_GROWTH_PT / (await mapView(pane)).pointsPerMm) * page.paperPerCanonical;
}

async function showForks(pane: Page): Promise<void> {
  await pane.getByTestId("outline-page-forks").click();
  await drawn(pane);
  await expect.poll(async () => (await mapState(pane)).page.name).toBe("forks");
}

async function pasteAt(pane: Page, corner: Corner | "free"): Promise<void> {
  await pane.getByTestId("description-corner").selectOption(corner);
  await pane.getByTestId("description-place").click();
  await drawn(pane);
}

const DRAG_POINTS_PER_MM = 16;

async function zoomInAt(pane: Page, centre: Point): Promise<void> {
  await pane.evaluate(({ centre, scale }) => window.omstrEditorTesting!.setViewport(centre, scale), { centre, scale: DRAG_POINTS_PER_MM });
  await drawn(pane);
}

function paperDistance(page: PrintedPaper, a: Point, b: Point): number {
  return Math.hypot(a.x - b.x, a.y - b.y) * page.paperPerCanonical;
}

test.describe("地図の上の定義表", () => {
  test("PastingTheTableInACornerPutsItThereAndItIsDrawnOnlyWithTheTableTool", async ({ playwright, browserName }) => {
    const { scene, event } = tallTableScene();
    const page = printedPaperOf(event, TABLE_COURSE);
    const rows = SWIFT_ROWS + EXTRA_VISITS;
    const { window: projects, pane } = await openScene(playwright, browserName, "description-table-corners", scene);
    try {
      await openPrintAreaPage(pane, TABLE_COURSE);
      await expect(pane.getByTestId("print-area-title")).toHaveText(`A4 縦・1:${PRINT_SCALE}`);
      expect(await placement(pane, TABLE_COURSE)).toBeUndefined();
      const placedOnce = await undoCount(pane);
      await pasteAt(pane, "topRight");
      expect(await undoCount(pane)).toBe(placedOnce + 1);
      await pressKeys(pane, "ControlOrMeta+z");
      expect(await placement(pane, TABLE_COURSE)).toBeUndefined();
      await pressKeys(pane, "ControlOrMeta+Shift+z");

      const splits: number[] = [];
      for (const corner of ["topRight", "bottomRight", "bottomLeft", "topLeft"] as Corner[]) {
        await pasteAt(pane, corner);
        const placed = (await placement(pane, TABLE_COURSE))!;
        const expected = mapOfPaper(page, cornerTopLeftOnPaper(page, corner, rows, placed.cellSize));
        expect(paperDistance(page, placed.topLeft, expected), `${corner} の左上（紙の mm）`).toBeLessThanOrEqual(PAPER_DISTANCE_MM);
        await expect(pane.getByTestId("description-corner")).toHaveValue(corner);
        const frame = placedFrame(page, placed, rows);
        splits.push(Math.round((frame.maxX - frame.minX) / (8 * placed.cellSize)));

        await chooseSlot(pane, "select");
        expect(await drawnOutlineOnPaper(pane, page), `${corner} の選ぶ道具の枠`).toBeNull();
        await chooseSlot(pane, "descriptionTable");
        const outline = (await drawnOutlineOnPaper(pane, page))!;
        expect(farthestMm(outline, grown(frame, await outlineGrowthMm(pane, page))), `${corner} の枠（紙の mm）`).toBeLessThanOrEqual(PAPER_DISTANCE_MM);
        await pane.getByTestId("page-menu").selectOption("printArea");
        await drawn(pane);
      }
      expect(splits, "列の数（右上・右下・左下・左上）").toEqual([2, 1, 1, 2]);
    } finally {
      await projects.close();
    }
  });

  test("DraggingTheTableOnTheMapMovesItAndFreesItsCorner", async ({ playwright, browserName }) => {
    const { scene, event } = swiftScene();
    const page = printedPaperOf(event, TABLE_COURSE);
    const { window: projects, pane } = await openScene(playwright, browserName, "description-table-drag", scene);
    try {
      await openPrintAreaPage(pane, TABLE_COURSE);
      const before = (await placement(pane, TABLE_COURSE))!;
      await expect(pane.getByTestId("description-corner")).toHaveValue("topLeft");
      const start = centreOf(mapRectOf(page, placedFrame(page, before, SWIFT_ROWS)));
      await chooseSlot(pane, "descriptionTable");
      await zoomInAt(pane, start);
      const count = await undoCount(pane);
      await dragMap(pane, start, { x: start.x - 20, y: start.y - 10 });
      const after = (await placement(pane, TABLE_COURSE))!;
      expect(paperDistance(page, after.topLeft, { x: before.topLeft.x - 20, y: before.topLeft.y - 10 })).toBeLessThanOrEqual(PAPER_DISTANCE_MM);
      expect(after.cellSize).toBe(before.cellSize);
      expect(await undoCount(pane)).toBe(count + 1);
      await pane.getByTestId("page-menu").selectOption("printArea");
      await drawn(pane);
      await expect(pane.getByTestId("description-corner")).toHaveValue("free");
      await pressKeys(pane, "ControlOrMeta+z");
      expect(await placement(pane, TABLE_COURSE)).toEqual(before);
      await expect(pane.getByTestId("description-corner")).toHaveValue("topLeft");

      await chooseSlot(pane, "select");
      await clickMap(pane, start);
      expect((await mapState(pane)).pressNote).toBe(MOVE_TOOL_NOTE);
      expect((await mapState(pane)).card).toBeNull();
      expect(await placement(pane, TABLE_COURSE)).toEqual(before);
      await dragMap(pane, start, { x: start.x, y: start.y - 15 });
      const dragged = (await placement(pane, TABLE_COURSE))!;
      expect(paperDistance(page, dragged.topLeft, { x: before.topLeft.x, y: before.topLeft.y - 15 })).toBeLessThanOrEqual(PAPER_DISTANCE_MM);
      await pressKeys(pane, "ControlOrMeta+z");
      expect(await placement(pane, TABLE_COURSE)).toEqual(before);
    } finally {
      await projects.close();
    }
  });

  test("AMovedTableShowsTheFreeCornerAndRepastingKeepsItsPlaceWithTheNewCellSize", async ({ playwright, browserName }) => {
    const { scene, event } = swiftScene();
    const page = printedPaperOf(event, TABLE_COURSE);
    const { window: projects, pane } = await openScene(playwright, browserName, "description-table-free", scene);
    try {
      await openPrintAreaPage(pane, TABLE_COURSE);
      const before = (await placement(pane, TABLE_COURSE))!;
      const start = centreOf(mapRectOf(page, placedFrame(page, before, SWIFT_ROWS)));
      await chooseSlot(pane, "descriptionTable");
      await zoomInAt(pane, start);
      await dragMap(pane, start, { x: start.x + 20, y: start.y });
      await pane.getByTestId("page-menu").selectOption("printArea");
      await drawn(pane);
      await expect(pane.getByTestId("description-corner")).toHaveValue("free");
      await expect(pane.getByTestId("description-free-note")).toHaveText(FREE_NOTE);
      await expect(pane.getByTestId("description-place")).toHaveText("貼り直す");
      const moved = (await placement(pane, TABLE_COURSE))!;

      await pane.getByTestId("description-cell-larger").click();
      await drawn(pane);
      await pasteAt(pane, "free");
      expect(await placement(pane, TABLE_COURSE)).toEqual({ topLeft: moved.topLeft, cellSize: moved.cellSize + 0.5 });
      await expect(pane.getByTestId("description-corner")).toHaveValue("free");

      await pasteAt(pane, "bottomLeft");
      const pasted = (await placement(pane, TABLE_COURSE))!;
      expect(pasted.cellSize).toBe(moved.cellSize + 0.5);
      expect(paperDistance(page, pasted.topLeft, mapOfPaper(page, cornerTopLeftOnPaper(page, "bottomLeft", SWIFT_ROWS, pasted.cellSize)))).toBeLessThanOrEqual(PAPER_DISTANCE_MM);
      await expect(pane.getByTestId("description-corner")).toHaveValue("bottomLeft");
      await expect(pane.getByTestId("description-free-note")).toHaveCount(0);
      await expect(pane.getByTestId("description-corner").locator('option[value="free"]')).toHaveCount(0);

      await pane.getByTestId("description-remove").click();
      await drawn(pane);
      expect(await placement(pane, TABLE_COURSE)).toBeUndefined();
      await expect(pane.getByTestId("description-summary")).toHaveText(NOT_PLACED);
      await expect(pane.getByTestId("description-place")).toHaveText("貼る");
    } finally {
      await projects.close();
    }
  });

  test("TheTableCoversTheCourseBelowIt", async ({ playwright, browserName }) => {
    const covered = "33";
    let under: Point = { x: 0, y: 0 };
    const { scene, event } = swiftScene((found) => {
      const page = printedPaperOf(found, TABLE_COURSE);
      const placed = courseOf(found, TABLE_COURSE).descriptionPlacement!;
      under = centreOf(mapRectOf(page, placedFrame(page, placed, SWIFT_ROWS)));
      found.controls.find((control) => control.code === covered)!.position = under;
    });
    expect(courseOf(event, TABLE_COURSE).descriptionPlacement).toBeDefined();
    const { window: projects, pane } = await openScene(playwright, browserName, "description-table-cover", scene);
    try {
      await openPrintAreaPage(pane, TABLE_COURSE);
      await chooseSlot(pane, "select");
      await clickMap(pane, under);
      expect((await mapState(pane)).card).toBeNull();
      expect((await mapState(pane)).pressNote).toBe(MOVE_TOOL_NOTE);

      await pane.getByTestId("page-menu").selectOption("printArea");
      await drawn(pane);
      await pane.getByTestId("description-remove").click();
      await drawn(pane);
      await chooseSlot(pane, "select");
      await clickMap(pane, under);
      await expect(pane.getByTestId("card-title")).toContainText(covered);
    } finally {
      await projects.close();
    }
  });

  test("TheTablePanelSaysWhichVariationItShows", async ({ playwright, browserName }) => {
    const { scene } = swiftScene();
    const { window: projects, pane } = await openScene(playwright, browserName, "description-table-variation", scene);
    try {
      await openPrintAreaPage(pane, TABLE_COURSE);
      await expect(pane.getByTestId("description-note")).toHaveCount(0);
      await pane.getByTestId("course-picker").selectOption({ label: FORKED_COURSE });
      await drawn(pane);
      const shown = (await mapState(pane)).status.lines.join("\n");
      const representative = /画面は(代表のバリエーション「[^」]+」)です。PDF は全体図（番号なし）になります/u.exec(shown);
      expect(representative, shown).not.toBeNull();
      await expect(pane.getByTestId("description-note")).toHaveText(VARIATION_NOTE(representative![1]));
      const representativeTable = await pane.getByTestId("description-table-picture").innerHTML();

      await enterStage(pane, 2);
      await showForks(pane);
      const variations = (await mapState(pane)).forks!.variations;
      const other = variations.find((variation: { name: string }) => !representative![1].includes(`「${variation.name}」`))!;
      await pane.getByTestId(`variation-row-${other.index}`).click();
      await drawn(pane);
      await openPrintAreaPage(pane, FORKED_COURSE);
      await expect(pane.getByTestId("description-note")).toHaveText(VARIATION_NOTE(`選んだバリエーション「${other.name}」`));
      expect(await pane.getByTestId("description-table-picture").innerHTML()).not.toBe(representativeTable);
    } finally {
      await projects.close();
    }
  });
});
