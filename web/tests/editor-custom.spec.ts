import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { screensDir } from "./support/environment.ts";
import { chooseSlot, clickMap, closeCard, committedProject, drawn, enterStage, launchWithProject, mapState, pageOf, syntheticEvent, waitSaved, type Point } from "./support/mapPage.ts";

const CUSTOM_VIEW = { centre: { x: 50, y: -30 }, pointsPerMm: 6 };
const COURSE_A = "course-a";
const COURSE_B = "course-b";

type CustomObject = { id: string; symbol: string; geometry: { point?: { _0: Point }; path?: { _0: Point[]; closed: boolean } }; text?: { string: string; alignment: string }; courses?: string[]; rotationDegrees: number };
type CustomColor = { id: string; name: string; rgb: { red: number; green: number; blue: number }; layer: { tier: string; position: number } };
type CustomSymbol = { id: string; name: string; kind: Record<string, Record<string, unknown>> };
type Custom = { colors: CustomColor[]; symbols: CustomSymbol[]; objects: CustomObject[] };

function customProject(extra: Record<string, unknown> = {}) {
  return syntheticEvent(
    "カスタムの計画",
    [{ id: "c0", code: "31", at: { x: 90, y: -50 } }],
    [
      { id: COURSE_A, name: "A", controls: ["c0"] },
      { id: COURSE_B, name: "B", controls: [] },
    ],
    extra,
  );
}

const ZONE_PROJECT = {
  custom: {
    colors: [{ id: "color-tape", layer: { position: 0, tier: "top" }, name: "テープ", rgb: { red: 1, green: 0.5, blue: 0 } }],
    symbols: [{ id: "symbol-zone", kind: { area: { border: "color-tape", borderWidth: 0.3, fill: "color-tape" } }, name: "区域" }],
    objects: [{ geometry: { path: { _0: [{ x: 40, y: -40 }, { x: 60, y: -40 }, { x: 50, y: -25 }], closed: true } }, id: "object-zone", rotationDegrees: 0, symbol: "symbol-zone" }],
  },
};

const SPECIAL_PROJECT = { specialSymbols: [{ angleDegrees: 0, id: "special-aid", points: [{ x: 30, y: -20 }], symbol: "firstAidPost" }] };

async function openCustomPage(pane: Page): Promise<void> {
  await enterStage(pane, 3);
  await pane.evaluate(({ centre, pointsPerMm }) => window.omstrEditorTesting!.setViewport(centre, pointsPerMm), CUSTOM_VIEW);
  await pane.getByTestId("page-menu").selectOption("custom");
  await drawn(pane);
  expect((await mapState(pane)).page.name).toBe("custom");
}

async function custom(pane: Page): Promise<Custom> {
  return (JSON.parse(await committedProject(pane)) as { event: { custom: Custom } }).event.custom;
}

async function addSymbol(pane: Page, shape: string): Promise<void> {
  await pane.getByTestId("custom-add-symbol").click();
  await pane.getByTestId(`custom-add-symbol-${shape}`).click();
  await drawn(pane);
}

async function openSymbol(pane: Page, name: string): Promise<void> {
  const opener = pane.getByTestId(`custom-symbol-open-${name}`);
  if ((await opener.getAttribute("aria-expanded")) !== "true") await opener.click();
}

async function commitText(pane: Page, testid: string, text: string): Promise<void> {
  const field = pane.getByTestId(testid);
  await field.fill(text);
  await field.press("Enter");
  await drawn(pane);
}

async function undoCount(pane: Page): Promise<number> {
  return (await mapState(pane)).undo.count;
}

async function press(pane: Page, key: string): Promise<void> {
  await pane.keyboard.press(key);
  await drawn(pane);
}

async function dragOnMap(pane: Page, from: Point, to: Point): Promise<void> {
  const start = await pageOf(pane, from);
  const end = await pageOf(pane, to);
  await pane.mouse.move(start.x, start.y);
  await pane.mouse.down();
  await pane.mouse.move(end.x, end.y, { steps: 8 });
  await pane.mouse.up();
  await drawn(pane);
}

function pathOf(object: CustomObject | undefined): Point[] {
  return object?.geometry.path?._0 ?? [];
}

async function apartFromTheLastClick(pane: Page): Promise<void> {
  await pane.waitForTimeout(600);
}

async function layerIds(pane: Page): Promise<string[]> {
  return (await pane.evaluate(() => window.omstrEditorProbe!.layersAgainstRebuilt())).drawn;
}

test.describe("カスタム", () => {
  test("TheCustomPageShowsTheTextToPlaceOnlyWithTheTextToolThenTheSelectedObjectAndTheReplacedFont", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "custom-text", customProject());
    try {
      await openCustomPage(pane);
      await addSymbol(pane, "text");
      const [text] = (await custom(pane)).symbols;
      await openSymbol(pane, text.name);
      await commitText(pane, "custom-symbol-font", "OmstrMissingFont");
      expect(Object.values((await custom(pane)).symbols[0].kind)[0].fontName).toBe("OmstrMissingFont");
      await expect(pane.getByTestId("custom-text-draft")).toHaveCount(0);

      await pane.getByTestId("custom-place-text").click();
      await drawn(pane);
      const row = pane.getByTestId(`custom-symbol-${text.name}`);
      await expect(row.getByTestId("custom-text-draft")).toBeVisible();
      await row.getByTestId("custom-text-draft").fill("給水所");
      await clickMap(pane, { x: 30, y: -10 });

      const placed = (await custom(pane)).objects;
      expect(placed.map((object) => object.text?.string)).toEqual(["給水所"]);
      expect(placed[0].geometry.point?._0).toEqual({ x: expect.closeTo(30, 0) as unknown as number, y: expect.closeTo(-10, 0) as unknown as number });
      const selected = pane.getByTestId("custom-selected-object");
      await expect(selected).toBeVisible();
      await expect(selected.getByRole("heading")).toHaveText(`選んだ物（${text.name}）`);
      await expect(selected.getByTestId("custom-object-text")).toHaveValue("給水所");
      await expect(selected.getByTestId("custom-object-commit-text")).toBeDisabled();
      await expect(selected.getByTestId("custom-object-align-left")).toHaveAttribute("aria-pressed", "true");
      await expect(selected.getByTestId("custom-object-every-course")).toBeChecked();

      const fonts = pane.getByTestId("custom-font-substitutions");
      await expect(fonts).toBeVisible();
      await expect(fonts).toContainText("OmstrMissingFont →");
      const boxes = await pane.locator("[data-testid=sidebar] .page-box:not(.nested)").evaluateAll((list) => list.map((box) => (box as HTMLElement).dataset.testid));
      expect(boxes.at(-1), "置き換えたフォントの節は最後").toBe("custom-fonts");
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-custom-object-selected.png`) });
    } finally {
      await projects.close();
    }
  });

  test("SymbolsArePlacedMovedReshapedAndDeletedOnTheMapWithUndo", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "custom-undo", customProject());
    try {
      await openCustomPage(pane);
      await addSymbol(pane, "line");
      await addSymbol(pane, "text");
      expect((await custom(pane)).colors).toHaveLength(1);
      const [line, text] = (await custom(pane)).symbols;

      await pane.getByTestId("custom-place-line").click();
      await drawn(pane);
      await clickMap(pane, { x: 20, y: -30 });
      await apartFromTheLastClick(pane);
      await clickMap(pane, { x: 40, y: -30 });
      await apartFromTheLastClick(pane);
      await clickMap(pane, { x: 40, y: -30 }, { clickCount: 2 });
      const placed = (await custom(pane)).objects[0];
      expect(placed.geometry.path?.closed).toBe(false);
      expect(pathOf(placed).map(({ x, y }) => [Math.round(x), Math.round(y)])).toEqual([
        [20, -30],
        [40, -30],
      ]);
      expect((await mapState(pane)).pendingPoints).toBe(0);
      await expect(pane.getByTestId("custom-selected-object").getByRole("heading")).toHaveText(`選んだ物（${line.name}）`);

      const afterPlacing = await undoCount(pane);
      await press(pane, "ControlOrMeta+z");
      expect((await custom(pane)).objects, "置いたのを ⌘Z 一回で戻す").toEqual([]);
      await press(pane, "ControlOrMeta+Shift+z");
      expect((await custom(pane)).objects).toEqual([placed]);
      expect(await undoCount(pane)).toBe(afterPlacing);

      await pane.getByTestId("custom-place-text").click();
      const draft = pane.getByTestId(`custom-symbol-${text.name}`).getByTestId("custom-text-draft");
      await draft.fill("給水所");
      await closeCard(pane);
      await clickMap(pane, { x: 30, y: -10 });
      expect((await custom(pane)).objects.at(-1)?.text?.string).toBe("給水所");

      await chooseSlot(pane, "select");
      const beforeMove = await undoCount(pane);
      await dragOnMap(pane, { x: 30, y: -30 }, { x: 30, y: -36 });
      expect(await undoCount(pane), "引いて動かすのは一手").toBe(beforeMove + 1);
      const moved = (await custom(pane)).objects.find((object) => object.id === placed.id)!;
      expect(pathOf(moved)[0].y).toBeCloseTo(-36, 0);
      expect(pathOf(moved)[1].x).toBeCloseTo(40, 0);

      const beforeReshape = await undoCount(pane);
      await dragOnMap(pane, pathOf(moved)[1], { x: 50, y: -20 });
      expect(await undoCount(pane), "頂点を引くのは一手").toBe(beforeReshape + 1);
      const reshaped = (await custom(pane)).objects.find((object) => object.id === placed.id)!;
      expect(pathOf(reshaped)[1].x).toBeCloseTo(50, 0);
      expect(pathOf(reshaped)[0]).toEqual(pathOf(moved)[0]);

      await press(pane, "ControlOrMeta+z");
      expect((await custom(pane)).objects.find((object) => object.id === placed.id)?.geometry).toEqual(moved.geometry);
      await press(pane, "ControlOrMeta+z");
      expect((await custom(pane)).objects.find((object) => object.id === placed.id)?.geometry).toEqual(placed.geometry);
      await press(pane, "ControlOrMeta+Shift+z");
      await press(pane, "ControlOrMeta+Shift+z");
      expect((await custom(pane)).objects.find((object) => object.id === placed.id)?.geometry).toEqual(reshaped.geometry);

      const [lineStart, lineEnd] = pathOf(reshaped);
      await closeCard(pane);
      await clickMap(pane, { x: (lineStart.x + lineEnd.x) / 2, y: (lineStart.y + lineEnd.y) / 2 });
      await expect(pane.getByTestId("custom-selected-object").getByRole("heading")).toHaveText(`選んだ物（${line.name}）`);
      const beforeDelete = await undoCount(pane);
      await press(pane, "Delete");
      expect((await custom(pane)).objects.map((object) => object.id)).not.toContain(placed.id);
      expect(await undoCount(pane), "消すのは一手").toBe(beforeDelete + 1);
      await press(pane, "ControlOrMeta+z");
      expect((await custom(pane)).objects.find((object) => object.id === placed.id)?.geometry).toEqual(reshaped.geometry);

      await pane.getByTestId(`custom-symbol-menu-${line.name}`).click();
      await pane.getByTestId(`custom-symbol-remove-${line.name}`).click();
      await expect(pane.getByTestId("page-message")).toContainText("「記号を消す」はできませんでした: この記号を使うオブジェクトが地図にあります。先にオブジェクトを消してください");
      expect((await custom(pane)).symbols.map((symbol) => symbol.id)).toContain(line.id);
    } finally {
      await projects.close();
    }
  });

  test("CustomLayersFollowTheirTierAndSurviveReopening", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "custom-layers", customProject());
    try {
      await openCustomPage(pane);
      for (const tier of ["belowUnderlay", "aboveUnderlayBelowUpperPurple", "top"]) {
        await pane.getByTestId("custom-add-color").click();
        await drawn(pane);
        const added = (await custom(pane)).colors.at(-1)!;
        await pane.getByTestId(`custom-color-tier-${added.name}`).selectOption(tier);
        await drawn(pane);
      }
      const colors = (await custom(pane)).colors;
      expect(colors.map((color) => color.layer.tier)).toEqual(["belowUnderlay", "aboveUnderlayBelowUpperPurple", "top"]);
      await expect(pane.getByTestId("custom-below-underlay-notice")).toContainText("下絵より下の色は");

      for (const [shape, color] of [
        ["area", colors[0]],
        ["line", colors[1]],
        ["point", colors[2]],
      ] as const) {
        await addSymbol(pane, shape);
        const symbol = (await custom(pane)).symbols.at(-1)!;
        await openSymbol(pane, symbol.name);
        const picker = pane.getByTestId(`custom-symbol-${symbol.name}`).getByTestId(shape === "area" ? "custom-symbol-fill" : "custom-symbol-color");
        await picker.selectOption(color.id);
        await drawn(pane);
        await pane.getByTestId(`custom-place-${shape}`).click();
        const points: Point[] = shape === "area" ? [{ x: 5, y: -50 }, { x: 25, y: -50 }, { x: 25, y: -40 }] : shape === "line" ? [{ x: 5, y: -60 }, { x: 50, y: -60 }] : [{ x: 30, y: -15 }];
        for (const [index, point] of points.entries()) {
          await apartFromTheLastClick(pane);
          await clickMap(pane, point, index === points.length - 1 && points.length > 1 ? { clickCount: 2 } : {});
        }
      }
      expect((await custom(pane)).objects).toHaveLength(3);

      const ids = await layerIds(pane);
      expect(ids[0]).toBe("custom-belowUnderlay");
      expect(ids.indexOf("course-lower")).toBeLessThan(ids.indexOf("custom-aboveUnderlayBelowUpperPurple"));
      expect(ids.at(-1)).toBe("custom-top");

      await pane.getByTestId("custom-object-every-course").uncheck();
      await drawn(pane);
      expect((await custom(pane)).objects.at(-1)?.courses).toEqual([COURSE_A]);
      await pane.getByTestId(`custom-object-course-${COURSE_A}`).uncheck();
      await drawn(pane);
      expect((await custom(pane)).objects.at(-1)?.courses).toEqual([]);
      expect(await layerIds(pane), "どのコースにも出さない物の段は描かない").not.toContain("custom-top");

      const saved = await custom(pane);
      await waitSaved(pane);
      await pane.reload();
      await expect(pane.locator("body")).toHaveAttribute("data-ready", "true");
      expect(await custom(pane)).toEqual(saved);
    } finally {
      await projects.close();
    }
  });

  test("TheCustomPageAddsAndOrdersColors", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "custom-colors", customProject());
    try {
      await openCustomPage(pane);
      await expect(pane.getByTestId("custom-colors")).toContainText("まだありません");
      await pane.getByTestId("info-custom-colors").click();
      await expect(pane.getByTestId("info-note")).toContainText("色は重なり順を持ちます");
      await pane.getByTestId("info-custom-colors").click();
      for (let index = 0; index < 3; index++) {
        await pane.getByTestId("custom-add-color").click();
        await drawn(pane);
      }
      expect((await custom(pane)).colors.map((color) => color.name)).toEqual(["色 1", "色 2", "色 3"]);
      await commitText(pane, "custom-color-name-色 1", "テープ");
      await pane.getByTestId("custom-color-rgb-色 2").fill("#00ff00");
      await drawn(pane);
      const renamed = await custom(pane);
      expect(renamed.colors.map((color) => color.name)).toEqual(["テープ", "色 2", "色 3"]);
      expect(renamed.colors[1].rgb).toEqual({ red: 0, green: 1, blue: 0 });

      const order = async () => (await pane.locator(".custom-color-row").evaluateAll((rows) => rows.map((row) => (row as HTMLElement).dataset.testid)));
      expect(await order()).toEqual(["custom-color-テープ", "custom-color-色 2", "custom-color-色 3"]);
      await pane.getByTestId("custom-color-menu-テープ").click();
      await expect(pane.getByTestId("custom-color-lower-テープ")).toBeDisabled();
      await pane.getByTestId("custom-color-raise-テープ").click();
      await drawn(pane);
      expect(await order()).toEqual(["custom-color-色 2", "custom-color-テープ", "custom-color-色 3"]);
      await pane.getByTestId("custom-color-menu-色 3").click();
      await expect(pane.getByTestId("custom-color-raise-色 3")).toBeDisabled();
      await pane.getByTestId("custom-color-lower-色 3").click();
      await drawn(pane);
      expect(await order()).toEqual(["custom-color-色 2", "custom-color-色 3", "custom-color-テープ"]);

      await expect(pane.getByTestId("custom-below-underlay-notice")).toHaveCount(0);
      await pane.getByTestId("custom-color-tier-色 2").selectOption("belowUnderlay");
      await drawn(pane);
      expect((await custom(pane)).colors.find((color) => color.name === "色 2")?.layer.tier).toBe("belowUnderlay");
      await expect(pane.getByTestId("custom-below-underlay-notice")).toContainText("下絵より下の色は");

      await pane.getByTestId("custom-color-menu-色 3").click();
      await pane.getByTestId("custom-color-remove-色 3").click();
      await drawn(pane);
      expect((await custom(pane)).colors.map((color) => color.name).sort()).toEqual(["テープ", "色 2"].sort());
    } finally {
      await projects.close();
    }
  });

  test("TheCustomColorMenuMovesWithinItsTierAndRemoves", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "custom-color-menu", customProject());
    try {
      await openCustomPage(pane);
      for (let index = 0; index < 2; index++) {
        await pane.getByTestId("custom-add-color").click();
        await drawn(pane);
      }
      await expect(pane.locator('[data-testid^="custom-color-menu-"]')).toHaveCount(2);
      const [first, second] = (await custom(pane)).colors.map((color) => color.id);
      await pane.getByTestId("custom-color-menu-色 1").click();
      const items = pane.getByTestId("custom-color-menu-色 1").locator("..").getByRole("menuitem");
      await expect(items).toHaveText(["上へ（後に描く）", "下へ（先に描く）", "色を消す"]);
      expect(await items.evaluateAll((buttons) => buttons.map((button) => !(button as HTMLButtonElement).disabled))).toEqual([true, false, true]);

      await pane.getByTestId("custom-color-raise-色 1").click();
      await drawn(pane);
      const raised = (await custom(pane)).colors;
      expect([...raised].sort((a, b) => a.layer.position - b.layer.position).map((color) => color.id)).toEqual([second, first]);
      expect(new Set(raised.map((color) => color.layer.tier)).size).toBe(1);

      await pane.getByTestId("custom-color-menu-色 1").click();
      await pane.getByTestId("custom-color-remove-色 1").click();
      await drawn(pane);
      expect((await custom(pane)).colors.map((color) => color.id)).toEqual([second]);
    } finally {
      await projects.close();
    }
  });

  test("TheCustomPageAddsSymbolsAndEditsTheirSettings", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "custom-symbols", customProject());
    try {
      await openCustomPage(pane);
      await expect(pane.getByTestId("custom-symbols")).toContainText("まだありません");
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-custom-page-empty.png`) });
      for (const shape of ["point", "line", "area", "text"]) await addSymbol(pane, shape);
      await pane.getByTestId("custom-add-color").click();
      await drawn(pane);
      const { symbols, colors } = await custom(pane);
      expect(symbols.map((symbol) => Object.keys(symbol.kind)[0])).toEqual(["point", "line", "area", "text"]);
      const [point, line, area, text] = symbols;
      const second = colors[1];
      const inRow = (symbol: CustomSymbol, testid: string) => pane.getByTestId(`custom-symbol-${symbol.name}`).getByTestId(testid);

      await openSymbol(pane, point.name);
      await inRow(point, "custom-symbol-color").selectOption(second.id);
      await inRow(point, "custom-number-diameter").fill("2.5");
      await inRow(point, "custom-number-diameter").press("Enter");
      await expect(inRow(point, "unit-custom-number-diameter")).toHaveText("印刷 mm");

      await openSymbol(pane, line.name);
      await inRow(line, "custom-number-width").fill("0.5");
      await inRow(line, "custom-number-width").press("Enter");
      await inRow(line, "custom-symbol-dashed").check();

      await openSymbol(pane, area.name);
      await expect(inRow(area, "custom-number-borderWidth")).toHaveCount(0);
      await inRow(area, "custom-symbol-border").selectOption(second.id);
      await expect(inRow(area, "custom-number-borderWidth")).toBeVisible();
      await inRow(area, "custom-symbol-fill").selectOption("");

      await openSymbol(pane, text.name);
      await inRow(text, "custom-number-size").fill("6");
      await inRow(text, "custom-number-size").press("Enter");
      await inRow(text, "custom-symbol-bold").check();
      await inRow(text, "custom-symbol-italic").check();
      await commitText(pane, `custom-symbol-name-${text.name}`, "案内");
      await drawn(pane);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-custom-page.png`) });

      const kinds = (await custom(pane)).symbols.map((symbol) => [symbol.name, symbol.kind]);
      expect(kinds).toEqual([
        [point.name, { point: { color: second.id, diameter: 2.5 } }],
        [line.name, { line: { color: colors[0].id, width: 0.5, dash: { dashed: { dash: 2, gap: 1 } } } }],
        [area.name, { area: { border: second.id, borderWidth: 0.25 } }],
        ["案内", { text: { color: colors[0].id, fontName: "Hiragino Sans", size: 6, bold: true, italic: true } }],
      ]);
    } finally {
      await projects.close();
    }
  });

  test("ASpecialSymbolCardShowsOnlyThisCourseAndDelete", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "custom-special", customProject(SPECIAL_PROJECT));
    try {
      await openCustomPage(pane);
      await clickMap(pane, { x: 30, y: -20 });
      const card = pane.getByTestId("map-card");
      await expect(card).toBeVisible();
      expect((await mapState(pane)).card?.subject).toBe("special");
      const only = card.getByTestId("card-special-only-current");
      await expect(only).not.toBeChecked();
      await expect(card.getByTestId("card-delete")).toHaveText("削除");
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-special-symbol-card.png`) });
      await only.check();
      await drawn(pane);
      const specials = async () => (JSON.parse(await committedProject(pane)) as { event: { specialSymbols: { id: string; courses?: string[] }[] } }).event.specialSymbols;
      expect((await specials())[0].courses).toEqual([COURSE_A]);
      await card.getByTestId("card-delete").click();
      await drawn(pane);
      expect(await specials()).toEqual([]);
    } finally {
      await projects.close();
    }
  });

  test("ACustomObjectCardOpensTheCustomPageAndEscapeClosesIt", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "custom-card", customProject(ZONE_PROJECT));
    try {
      await enterStage(pane, 3);
      await pane.evaluate(({ centre, pointsPerMm }) => window.omstrEditorTesting!.setViewport(centre, pointsPerMm), CUSTOM_VIEW);
      await drawn(pane);
      expect((await mapState(pane)).page.name).not.toBe("custom");
      await clickMap(pane, { x: 50, y: -35 });
      const card = pane.getByTestId("map-card");
      await expect(card).toBeVisible();
      await expect(card.getByTestId("card-title")).toHaveText("カスタム 区域");
      await expect(card.getByTestId("card-delete")).toHaveText("削除");
      expect((await mapState(pane)).page.name, "カスタムのページが開く").toBe("custom");
      await expect(pane.getByTestId("custom-selected-object").getByRole("heading")).toHaveText("選んだ物（区域）");

      await press(pane, "Escape");
      await expect(card).toBeHidden();
      await expect(pane.getByTestId("custom-selected-object")).toHaveCount(0);

      await clickMap(pane, { x: 50, y: -35 });
      await expect(card).toBeVisible();
      await card.getByTestId("card-delete").click();
      await drawn(pane);
      expect((await custom(pane)).objects).toEqual([]);
      await press(pane, "ControlOrMeta+z");
      expect((await custom(pane)).objects.map((object) => object.id), "カードで消したのも ⌘Z 一回で戻る").toEqual(["object-zone"]);
    } finally {
      await projects.close();
    }
  });

  test("TheDockSaysToMakeACustomSymbolFirst", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "custom-dock", customProject());
    try {
      await enterStage(pane, 3);
      const message = pane.getByTestId("map-hint");
      const refusal = "カスタムの記号がまだありません。「カスタム」のページで記号を作ってください";
      await chooseSlot(pane, "custom");
      await expect(message).toContainText(refusal);
      expect((await mapState(pane)).page.name).toBe("custom");
      expect((await mapState(pane)).tool.slot).not.toBe("custom");

      await pane.getByTestId("page-menu").selectOption("white");
      await drawn(pane);
      await pane.locator("[data-testid=map-canvas]").click({ position: { x: 5, y: 5 }, force: true }).catch(() => undefined);
      await pane.keyboard.press("k");
      await drawn(pane);
      await expect(message).toContainText(refusal);
      expect((await mapState(pane)).page.name, "K でもカスタムのページを開く").toBe("custom");

      await addSymbol(pane, "point");
      await chooseSlot(pane, "custom");
      expect((await mapState(pane)).tool.slot).toBe("custom");
      await expect(pane.getByTestId("custom-place-point")).toHaveAttribute("aria-pressed", "true");
    } finally {
      await projects.close();
    }
  });
});
