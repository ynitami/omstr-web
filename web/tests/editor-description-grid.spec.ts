import { expect, test } from "@playwright/test";
import { judge } from "./support/pixelJudge.ts";
import { PIXELS_PER_MM, POINTS_PER_MM } from "./support/coursePdf.ts";
import { closeCard, drawn, launchWithProject } from "./support/mapPage.ts";
import { cellOf, choose, descriptionProject, groupButtons, openCard, openCourseA, selectField, visibleSymbols } from "./support/descriptions.ts";
import type { RgbaImage } from "./support/png.ts";
import { sheetSceneRecord, swiftSheetPng } from "./support/sheetPdf.ts";
import { cropAround, cropSize, differencesFromPainter, mirrorsUpright, onPaper, painterOutput, panelTablePicture, pictureFromTable, rasterizePictures, screenPictures, SWIFT_PICTURE_PT, translatedMatches, type PictureRaster } from "./support/symbolPictures.ts";

const SHIFTS = [-2, -1, 0, 1, 2];
const CARD_COLUMNS = ["C", "D", "E", "F", "G", "H"];

test.describe("定義の記号の格子", () => {
  test("TheGridOpensOnEveryFeatureGroupWithTheFirstSymbolFirst", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "grid-groups", descriptionProject());
    try {
      await openCourseA(pane);
      await openCard(pane, "31");
      await selectField(pane, "D");
      expect((await visibleSymbols(pane))[0]).toBe("1.1");
      expect(await groupButtons(pane)).toEqual([1, 2, 3, 4, 5, 6].map((group) => `description-group-${group}`));
      await choose(pane, "1.1");
      expect(await cellOf(pane, "D")).toEqual({ symbol: "1.1", text: null });
    } finally {
      await projects.close();
    }
  });

  test("PressingAGroupBringsItsSymbolsIntoTheGrid", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "grid-jump", descriptionProject());
    try {
      await openCourseA(pane);
      await openCard(pane, "31");
      await selectField(pane, "D");
      expect(await visibleSymbols(pane)).not.toContain("5.1");
      await pane.getByTestId("description-group-5").click();
      await expect.poll(() => visibleSymbols(pane)).toContain("5.1");
      await choose(pane, "5.1");
      expect(await cellOf(pane, "D")).toEqual({ symbol: "5.1", text: null });
    } finally {
      await projects.close();
    }
  });

  test("TypingAJapaneseNameNarrowsTheGridToTheMatch", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "grid-search-name", descriptionProject());
    try {
      await openCourseA(pane);
      await openCard(pane, "31");
      await selectField(pane, "D");
      await pane.getByTestId("description-search").fill("きれつ");
      expect((await visibleSymbols(pane))[0]).toBe("1.7");
      expect(await groupButtons(pane)).toEqual([]);
      await choose(pane, "1.7");
      expect(await cellOf(pane, "D")).toEqual({ symbol: "1.7", text: null });
    } finally {
      await projects.close();
    }
  });

  test("TypingADirectionNarrowsColumnG", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "grid-search-direction", descriptionProject());
    try {
      await openCourseA(pane);
      await openCard(pane, "31");
      await selectField(pane, "G");
      await pane.getByTestId("description-search").fill("北東");
      expect((await visibleSymbols(pane))[0]).toBe("12.1NE");
      await choose(pane, "12.1NE");
      expect(await cellOf(pane, "G")).toEqual({ symbol: "12.1NE", text: null });
    } finally {
      await projects.close();
    }
  });

  test("AColumnWithOneGroupHasNoGroupButtons", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "grid-one-group", descriptionProject());
    try {
      await openCourseA(pane);
      await openCard(pane, "31");
      await selectField(pane, "C");
      expect(await groupButtons(pane)).toEqual([]);
      expect(await visibleSymbols(pane)).not.toEqual([]);
    } finally {
      await projects.close();
    }
  });

  test("WideInstructionSymbolsStandOnePerRow", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "grid-wide", descriptionProject());
    try {
      await openCourseA(pane);
      await openCard(pane, "31");
      await selectField(pane, "instruction");
      await drawn(pane);
      const lefts = await pane.getByTestId("description-grid-scroll").locator("[data-symbol]").evaluateAll((tiles) => tiles.map((tile) => Math.round(tile.getBoundingClientRect().left)));
      expect(lefts.length).toBeGreaterThan(1);
      expect(new Set(lefts).size).toBe(1);
    } finally {
      await projects.close();
    }
  });

  test("EveryDescriptionSymbolPictureIsTheRustPainterOutput", async ({ playwright, browserName }) => {
    test.setTimeout(240_000);
    const painter = painterOutput();
    const painted = new Map(painter.symbols.map((symbol) => [symbol.id, symbol]));
    const record = sheetSceneRecord("description-symbols");
    const sizes = Object.fromEntries(record.symbols!.map((slot) => [slot.id, { box: [slot.box[2], slot.box[3]] as [number, number], crop: cropSize([slot.box[2], slot.box[3]]) }]));
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "grid-pictures", descriptionProject());
    try {
      const compared = new Set<string>();
      const differences: string[] = [];
      const rasters = new Map<string, PictureRaster>();
      const readGrid = async () => {
        const grid = pane.getByTestId("description-grid-scroll");
        for (const picture of await screenPictures(grid)) {
          const symbol = painted.get(picture.id);
          if (!symbol) {
            differences.push(`${picture.id}: 描き手の一覧に無い`);
            continue;
          }
          const size = symbol.wide ? SWIFT_PICTURE_PT.wideGridTile : SWIFT_PICTURE_PT.gridTile;
          if (picture.box.width !== size * (symbol.wide ? 8 : 1) || picture.box.height !== size) differences.push(`${picture.id}: 格子の絵の大きさ ${picture.box.width}×${picture.box.height} px`);
          differences.push(...differencesFromPainter(`格子の ${picture.id}`, onPaper(picture, painter.cell), symbol.marks));
          compared.add(picture.id);
        }
        const unseen = Object.fromEntries(Object.entries(sizes).filter(([id]) => !rasters.has(id)));
        for (const raster of await rasterizePictures(pane, grid, unseen)) rasters.set(raster.id, raster);
      };
      const readCardFields = async (code: string) => {
        await openCard(pane, code);
        const fields = await pane.locator('[data-testid^="description-column-"]').evaluateAll((found) => found.map((field) => (field as HTMLElement).dataset.testid!.replace("description-column-", "")));
        for (const column of fields) {
          await openCard(pane, code);
          await selectField(pane, column);
          await readGrid();
        }
        return fields;
      };

      await openCourseA(pane);
      expect(await readCardFields("31")).toEqual(["C", "D", "E", "F", "G", "H", "instruction"]);
      expect(await readCardFields("S1")).toContain("startDistance");
      await closeCard(pane);
      await pane.getByTestId("page-menu").selectOption("courseSettings");
      await drawn(pane);
      await pane.getByTestId("finish-instruction").click();
      await expect(pane.getByTestId("description-grid")).toHaveAttribute("data-column", "finish");
      await readGrid();

      await pane.getByTestId("page-menu").selectOption("controls");
      await drawn(pane);
      const list = pane.getByTestId("control-row-course-a-0");
      for (const picture of await screenPictures(list)) {
        const symbol = painted.get(picture.id)!;
        if (picture.box.height !== SWIFT_PICTURE_PT.listCell) differences.push(`一覧の ${picture.id}: 絵の高さ ${picture.box.height} px`);
        differences.push(...differencesFromPainter(`一覧の ${picture.id}`, onPaper(picture, painter.cell), symbol.marks));
        compared.add(picture.id);
      }
      for (const raster of await rasterizePictures(pane, list, Object.fromEntries(Object.entries(sizes).filter(([id]) => !rasters.has(id))))) rasters.set(raster.id, raster);

      for (const column of CARD_COLUMNS) {
        await openCard(pane, "31");
        await selectField(pane, column);
        const id = (await visibleSymbols(pane)).at(-1)!;
        await choose(pane, id);
        const field = pane.getByTestId(`description-column-${column}`);
        const fieldBox = (await field.locator(".description-cell").boundingBox())!;
        expect([fieldBox.width, fieldBox.height], `欄 ${column} の箱（px）`).toEqual([SWIFT_PICTURE_PT.cardFieldBox, SWIFT_PICTURE_PT.cardFieldBox]);
        const [picture] = await screenPictures(field);
        expect(picture.id).toBe(id);
        expect([picture.box.width, picture.box.height], `欄 ${column} の絵の大きさ（px）`).toEqual([SWIFT_PICTURE_PT.cardField, SWIFT_PICTURE_PT.cardField]);
        expect(differencesFromPainter(`欄 ${column} の ${id}`, onPaper(picture, painter.cell), painted.get(id)!.marks)).toEqual([]);
      }

      await pane.getByTestId("page-menu").selectOption("printArea");
      await drawn(pane);
      const panel = pane.getByTestId("description-panel");
      const table = await panelTablePicture(panel, painter.cell);
      expect([table.box.width, table.box.height], "定義表の欄の表の絵の大きさ（px）").toEqual([table.columns * SWIFT_PICTURE_PT.panelTableCell, table.rows * SWIFT_PICTURE_PT.panelTableCell]);
      for (const id of painter.ids.filter((id) => !compared.has(id))) {
        const marks = painted.get(id)!.marks;
        const [match] = translatedMatches(table.marks, marks);
        if (!match) {
          differences.push(`表の絵に ${id} が描き手の形のまま無い`);
          continue;
        }
        compared.add(id);
        await pictureFromTable(panel, id, match.at, marks.length, [match.offset[0] / painter.cell, match.offset[1] / painter.cell]);
      }
      for (const raster of await rasterizePictures(pane, panel, Object.fromEntries(Object.entries(sizes).filter(([id]) => !rasters.has(id))))) rasters.set(raster.id, raster);
      expect(differences, "画面の絵と描き手の出力の違い").toEqual([]);
      expect([...compared].sort(), "比べた記号の集合").toEqual([...painter.ids].sort());

      const pngs = record.pages.map((page) => swiftSheetPng("description-symbols", page));
      expect([...rasters.keys()].sort(), "向きを比べた記号の集合").toEqual([...painter.ids].sort());
      const wrongWay: string[] = [];
      let told = 0;
      for (const slot of record.symbols!) {
        const raster = rasters.get(slot.id)!;
        const centre: [number, number] = [slot.centre[0] * PIXELS_PER_MM, (record.pages[slot.page].mediaBox[3] / POINTS_PER_MM - slot.centre[1]) * PIXELS_PER_MM];
        const nearest = (picture: RgbaImage) => Math.min(...SHIFTS.flatMap((dx) => SHIFTS.map((dy) => judge(cropAround(pngs[slot.page], [centre[0] + dx, centre[1] + dy], sizes[slot.id].crop), picture).rate)));
        if (mirrorsUpright(painted.get(slot.id)!.marks)) continue;
        const upright = nearest(raster.upright);
        const flipped = nearest(raster.flipped);
        if (upright >= flipped) wrongWay.push(`${slot.id}: ${upright.toFixed(4)} ≧ ${flipped.toFixed(4)}`);
        told++;
      }
      expect(wrongWay, "上下を返した絵のほうが Swift の絵に近い記号").toEqual([]);
      test.info().annotations.push({ type: "向きを見分けた記号", description: String(told) });
      expect(told, "上下で形の違う記号が向きを見分けた数").toBeGreaterThan(0);
    } finally {
      await projects.close();
    }
  });
});
