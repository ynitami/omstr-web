import { expect, test, type Page } from "@playwright/test";
import { committedProject, drawn, launchWithProject, mapState } from "./support/mapPage.ts";
import { cellOf, choose, descriptionProject, openCard, openCourseA, selectField } from "./support/descriptions.ts";

async function keyOnTheMap(pane: Page, key: string): Promise<void> {
  await pane.getByTestId("map-canvas").focus();
  await pane.keyboard.press(key);
  await drawn(pane);
}

async function courseACodes(pane: Page): Promise<string[]> {
  return (await mapState(pane)).controls.rows.map((row) => row.code);
}

test.describe("カードの定義の欄", () => {
  test("TheCardCellsShowTheSymbolsOfTheControl", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "descriptions-cells", descriptionProject());
    try {
      await openCourseA(pane);
      await openCard(pane, "31");
      await selectField(pane, "D");
      await choose(pane, "1.7");
      await selectField(pane, "F");
      const size = pane.getByTestId("description-size");
      await size.fill("2|3");
      await size.press("Enter");
      await drawn(pane);
      const description = (await mapState(pane)).card!.description!;
      expect(description.cells.map((cell) => cell.column)).toEqual(["C", "D", "E", "F", "G", "H"]);
      expect(await cellOf(pane, "D")).toEqual({ symbol: "1.7", text: null });
      expect(await cellOf(pane, "F")).toEqual({ symbol: null, text: "2|3" });
      await expect(pane.getByTestId("description-column-D").locator('svg[data-symbol-picture="1.7"]')).toHaveCount(1);
      await expect(pane.getByTestId("description-column-F")).toContainText("2|3");
      await expect(pane.getByTestId("card-instruction")).toHaveCount(0);
      await expect(pane.getByTestId("card-collapsed-details")).toContainText("この後の指示");
      await pane.getByTestId("description-column-F").click();
      await drawn(pane);
      await expect(pane.getByTestId("card-instruction")).toContainText("この後の指示");
      expect(description.instruction?.cell.column).toBe("instruction");
      await openCard(pane, "S1");
      await expect(pane.getByTestId("card-instruction")).toContainText("スタート三角までの距離");
      expect((await mapState(pane)).card!.description!.instruction?.cell.column).toBe("startDistance");
      await openCard(pane, "F1");
      await expect(pane.getByTestId("card-instruction")).toHaveCount(0);
      expect((await mapState(pane)).card!.description!.instruction).toBeNull();
    } finally {
      await projects.close();
    }
  });

  test("ChoosingFromTheGridFillsTheFieldAndUndoes", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "descriptions-choose", descriptionProject());
    try {
      await openCourseA(pane);
      await openCard(pane, "31");
      await selectField(pane, "D");
      await choose(pane, "1.7");
      const after = await mapState(pane);
      expect(await cellOf(pane, "D")).toEqual({ symbol: "1.7", text: null });
      expect(after.card).toMatchObject({ kind: "selection", description: { selectedField: null } });
      expect(after.undo.name).toBe("定義の D 欄を変える");
      await expect(pane.getByTestId("description-grid")).toHaveCount(0);
      expect(await committedProject(pane)).toContain('"1.7"');
      await selectField(pane, "D");
      await expect(pane.getByTestId("description-recent-1.7")).toBeVisible();
      await pane.getByTestId("undo").click();
      await drawn(pane);
      expect(await cellOf(pane, "D")).toEqual({ symbol: null, text: null });
      await pane.getByTestId("redo").click();
      await drawn(pane);
      expect(await cellOf(pane, "D")).toEqual({ symbol: "1.7", text: null });
    } finally {
      await projects.close();
    }
  });

  test("WithAFieldSelectedDeleteArrowsAndEscapeFollowTheFieldOrder", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "descriptions-keys", descriptionProject());
    try {
      await openCourseA(pane);
      await openCard(pane, "31");
      await selectField(pane, "D");
      await choose(pane, "1.7");
      await selectField(pane, "D");
      await keyOnTheMap(pane, "Delete");
      expect(await cellOf(pane, "D")).toEqual({ symbol: null, text: null });
      expect(await courseACodes(pane)).toEqual(["S1", "31", "32", "F1"]);
      expect((await mapState(pane)).card?.description?.selectedField).toBe("D");

      await keyOnTheMap(pane, "ArrowDown");
      const moved = await mapState(pane);
      expect(moved.selection).toMatchObject({ kind: "control", code: "32" });
      expect(moved.card?.description?.selectedField).toBe("D");

      await pane.getByTestId("description-grid-scroll").focus();
      await pane.keyboard.press("Escape");
      await drawn(pane);
      const fieldClosed = await mapState(pane);
      expect(fieldClosed.card?.description?.selectedField).toBeNull();
      expect(fieldClosed.card?.kind).toBe("selection");
      await keyOnTheMap(pane, "Delete");
      expect(await courseACodes(pane)).toEqual(["S1", "31", "F1"]);
    } finally {
      await projects.close();
    }
  });

  test("TheInstructionAfterAControlIsChosenFromItsWideSymbols", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "descriptions-instruction", descriptionProject());
    try {
      await openCourseA(pane);
      await openCard(pane, "32");
      await selectField(pane, "instruction");
      await choose(pane, "15.3");
      const length = pane.getByTestId("description-instruction-length");
      await length.fill("80");
      await length.press("Enter");
      await drawn(pane);
      const instructionOf = async () => {
        const course = (JSON.parse(await committedProject(pane)) as { event: { courses: { id: string; elements: { control?: { controlID: string; instructionAfter?: unknown } }[] }[] } }).event.courses.find((each) => each.id === "course-a")!;
        return course.elements.find((element) => element.control?.controlID === "control-32")?.control?.instructionAfter;
      };
      expect(await instructionOf()).toEqual({ symbol: "15.3", length: 80 });
      await selectField(pane, "instruction");
      await choose(pane, "15.2");
      expect(await instructionOf()).toEqual({ symbol: "15.2", length: 80 });
      await expect(pane.getByTestId("description-instruction-length")).toHaveValue("80");
    } finally {
      await projects.close();
    }
  });
});
