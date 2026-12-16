import { expect, test, type Page } from "@playwright/test";
import { clickMap, committedProject, controlPosition, drawn, dragMap, enterStage, launchWithProject, mapState } from "./support/mapPage.ts";
import { dragPaper, openSheetOnPaper, openSheetsPage, paperProject, type PaperPoint } from "./support/sheetPage.ts";
import { areaAround, openPrintAreaPage, useFrameTool } from "./support/printArea.ts";
import { EXCHANGE, FLIP, openSplitsPage, splitProject, type SplitCourseSpec } from "./support/splits.ts";
import { reopenEditor } from "./support/findingsScenes.ts";

const CENTRE = { x: 33, y: -36 };
const ON_THE_LINE = { x: 33, y: -86 };
const FRAME = areaAround({ x: 30, y: -30 }, 297, 210);

function paperScene() {
  const sample = paperProject([
    {
      id: "sheet-1",
      name: "シート 1",
      drawsTitle: false,
      windows: [
        { id: "window-a", course: "b", at: { x: 70, y: 100 } },
        { id: "window-b", course: "a", at: { x: 200, y: 100 }, shape: "rectangle", manual: { width: 100, height: 100, mapCenter: CENTRE } },
      ],
    },
  ]);
  const event = sample.event as { courses: Record<string, unknown>[] };
  const courses = event.courses.map((course) => (course.id === "a" ? { ...course, printArea: FRAME, descriptionPlacement: { topLeft: { x: 120, y: -10 }, cellSize: 6 } } : course));
  return { ...sample, event: { ...event, courses } };
}

const SPLIT_FLIP: SplitCourseSpec = { ...FLIP, splits: ["flip-b"] };

function splitScene() {
  return splitProject([SPLIT_FLIP, EXCHANGE], [{ id: "sheet-flip", name: "フリップ", drawsTitle: false, windows: [{ id: "window-1", course: "flip", at: { x: 70, y: 100 } }] }]);
}

async function eventOf(pane: Page): Promise<unknown> {
  return (JSON.parse(await committedProject(pane)) as { event: unknown }).event;
}

async function pressKeys(pane: Page, keys: string): Promise<void> {
  await pane.getByTestId("map-canvas").focus();
  await pane.keyboard.press(keys);
  await drawn(pane);
}

async function oneStep(pane: Page, name: string, edit: () => Promise<void>, afterUndo: () => Promise<void> = async () => {}): Promise<unknown> {
  const before = await eventOf(pane);
  const count = (await mapState(pane)).undo.count;
  await edit();
  const after = await eventOf(pane);
  expect(after, name).not.toEqual(before);
  expect((await mapState(pane)).undo.count, name).toBe(count + 1);
  await pressKeys(pane, "ControlOrMeta+z");
  expect(await eventOf(pane), name).toEqual(before);
  await afterUndo();
  await pressKeys(pane, "ControlOrMeta+Shift+z");
  expect(await eventOf(pane), name).toEqual(after);
  return after;
}

async function commitField(pane: Page, testid: string, text: string): Promise<void> {
  const field = pane.getByTestId(testid);
  await field.fill(text);
  await field.press("Enter");
  await drawn(pane);
}

async function chooseMenu(pane: Page, menu: string, item: string): Promise<void> {
  await pane.getByTestId(menu).click();
  await pane.locator(`[data-testid=${item}]:visible`).click();
  await drawn(pane);
}

async function selectPaperWindow(pane: Page, number: number): Promise<void> {
  await openSheetOnPaper(pane, "シート 1");
  await pane.getByTestId(`window-row-${number}`).click();
  await drawn(pane);
}

async function dialCentre(pane: Page): Promise<PaperPoint> {
  const [anchor] = await pane.evaluate(() => window.omstrEditorTesting!.overlayAnchors("paper-north-dial"));
  return { x: anchor.x, y: 210 - anchor.y };
}

async function selectWindowOnTheMap(pane: Page): Promise<void> {
  await enterStage(pane, 4);
  await pane.getByTestId("course-picker").selectOption({ label: "紙 A" });
  await drawn(pane);
  await pane.getByTestId("page-menu").selectOption("printArea");
  await drawn(pane);
  await pane.evaluate((centre) => window.omstrEditorTesting!.setViewport(centre, 4), CENTRE);
  await drawn(pane);
  await clickMap(pane, ON_THE_LINE);
  await drawn(pane);
  const state = await mapState(pane);
  expect(state.selectedWindow).toBe("window-b");
  expect(state.paper).toBe(false);
}

test.describe("出力の段階の取り消し", () => {
  test("EveryOutputEditUndoesInOneStepAndSurvivesReopening", async ({ playwright, browserName }) => {
    test.setTimeout(180_000);
    const paper = await launchWithProject(playwright, browserName, "output-undo-paper", paperScene());
    try {
      const pane = paper.pane;
      await enterStage(pane, 4);
      await openSheetsPage(pane);
      await oneStep(pane, "シートを足す", async () => {
        await pane.getByTestId("sheet-add").click();
        await drawn(pane);
      });
      await oneStep(pane, "シートの名前を変える", async () => {
        await pane.getByTestId("sheet-row-シート 2").click();
        await drawn(pane);
        await commitField(pane, "sheet-name", "練習");
      });
      await oneStep(
        pane,
        "シートを消す",
        () => chooseMenu(pane, "sheet-menu-練習", "sheet-delete"),
        async () => {
          const state = await mapState(pane);
          expect(state.page.name).toBe("sheets");
          expect(state.paper).toBe(true);
          await expect(pane.getByTestId("sheet-name")).toHaveValue("練習");
        },
      );
      await oneStep(pane, "窓を足す", async () => {
        await openSheetOnPaper(pane, "シート 1");
        await pane.getByTestId("window-add").click();
        await drawn(pane);
      });
      await oneStep(pane, "窓を消す", async () => {
        await selectPaperWindow(pane, 3);
        await chooseMenu(pane, "window-menu", "window-delete");
      });
      await oneStep(pane, "紙で窓を動かす", async () => {
        await selectPaperWindow(pane, 1);
        await dragPaper(pane, { x: 70, y: 100 }, { x: 80, y: 110 });
      });
      await oneStep(pane, "窓を回す", async () => {
        await selectPaperWindow(pane, 1);
        await dragPaper(pane, await dialCentre(pane), { x: 80 + 40, y: 110 - 12 }, { shift: true });
      });
      await oneStep(pane, "矢印で窓を動かす", async () => {
        await selectPaperWindow(pane, 1);
        await pressKeys(pane, "ArrowRight");
      });
      await oneStep(pane, "大きさの決め方を替える", async () => {
        await selectPaperWindow(pane, 1);
        await pane.getByTestId("window-sizing").selectOption("manual");
        await drawn(pane);
      });
      await oneStep(pane, "窓のコースを替える", async () => {
        await selectPaperWindow(pane, 1);
        await pane.getByTestId("window-course").selectOption("a");
        await drawn(pane);
      });
      await oneStep(pane, "地図で窓を動かす", async () => {
        await selectWindowOnTheMap(pane);
        await dragMap(pane, CENTRE, { x: CENTRE.x + 3, y: CENTRE.y + 2 });
      });
      await openPrintAreaPage(pane);
      await useFrameTool(pane);
      await oneStep(pane, "印刷範囲を引く", async () => {
        await dragMap(pane, controlPosition(await committedProject(pane), "41"), { x: 61, y: -29 }, 16);
      });
      const last = await oneStep(pane, "定義表の欄の大きさを替える", async () => {
        await pane.getByTestId("description-cell-larger").click();
        await drawn(pane);
      });
      await reopenEditor(pane, "output-undo-paper");
      expect(await eventOf(pane)).toEqual(last);
    } finally {
      await paper.window.close();
    }

    const split = await launchWithProject(playwright, browserName, "output-undo-split", splitScene());
    try {
      const pane = split.pane;
      await openSplitsPage(pane);
      await oneStep(pane, "スタートの印を替える", async () => {
        await pane.getByTestId("splits-mark-2-1").click();
        await drawn(pane);
      });
      await oneStep(pane, "番号の付け方を替える", async () => {
        await pane.getByTestId("splits-numbering-2-1").click();
        await drawn(pane);
      });
      await oneStep(pane, "分割を動かす", async () => {
        await pane.getByTestId("splits-move-2-forward").click();
        await drawn(pane);
      });
      await oneStep(pane, "分割範囲を並べる", async () => {
        await pane.getByTestId("splits-arrange").click();
        await drawn(pane);
      });
      await oneStep(pane, "窓の分割範囲を替える", async () => {
        await enterStage(pane, 4);
        await openSheetOnPaper(pane, "フリップ");
        await pane.getByTestId("window-row-1").click();
        await drawn(pane);
        await pane.getByTestId("window-range").selectOption({ index: 1 });
        await drawn(pane);
      });
      await oneStep(pane, "分割を止める", async () => {
        await openSplitsPage(pane);
        await chooseMenu(pane, "splits-point-menu-2", "splits-point-stop-2");
      });
      const last = await oneStep(pane, "分割を置く", async () => {
        await enterStage(pane, 2);
        await pane.getByTestId("page-menu").selectOption("controls");
        await drawn(pane);
        await pane.getByTestId("control-row-flip-b").click();
        await drawn(pane);
        await pane.getByTestId("card-split").click();
        await drawn(pane);
      });
      await reopenEditor(pane, "output-undo-split");
      expect(await eventOf(pane)).toEqual(last);
    } finally {
      await split.window.close();
    }
  });

  test("ARefusedOutputEditLeavesTheDocumentAndTheUndoAlone", async ({ playwright, browserName }) => {
    const { window, pane } = await launchWithProject(playwright, browserName, "output-undo-refused", paperScene());
    try {
      await enterStage(pane, 4);
      await openSheetsPage(pane);
      await pane.getByTestId("sheet-add").click();
      await drawn(pane);
      await pane.getByTestId("sheet-row-シート 2").click();
      await drawn(pane);
      const before = await committedProject(pane);
      const count = (await mapState(pane)).undo.count;
      await commitField(pane, "sheet-name", "シート 1");
      expect(await committedProject(pane)).toBe(before);
      expect((await mapState(pane)).undo.count).toBe(count);
      await expect(pane.getByTestId("page-message")).toContainText("「シート 1」と同じ名前のファイルになるシートがあります");

      await selectPaperWindow(pane, 1);
      await pane.getByTestId("window-sizing").selectOption("manual");
      await drawn(pane);
      const sized = await committedProject(pane);
      const sizedCount = (await mapState(pane)).undo.count;
      for (const text of ["0", "-3", "", "12abc"]) {
        await commitField(pane, "window-diameter", text);
        expect(await committedProject(pane), text).toBe(sized);
        expect((await mapState(pane)).undo.count, text).toBe(sizedCount);
      }
    } finally {
      await window.close();
    }
  });
});
