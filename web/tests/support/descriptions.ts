import { expect, type Page } from "@playwright/test";
import { clickMap, closeCard, COURSE_CONTROLS, drawn, enterStage, mapState, syntheticEvent, TWO_COURSES, type Point } from "./mapPage.ts";

export const POINTS: Record<string, Point> = Object.fromEntries(COURSE_CONTROLS.map((control) => [control.code, control.at]));

export function descriptionProject() {
  return syntheticEvent("定義の計画", COURSE_CONTROLS, TWO_COURSES);
}

async function showTheWholeCourse(pane: Page): Promise<void> {
  await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 50, y: -15 }, 6));
  await drawn(pane);
}

export async function openCourseA(pane: Page): Promise<void> {
  await enterStage(pane, 2);
  await pane.getByTestId("course-picker").selectOption("course-a");
  await showTheWholeCourse(pane);
}

export async function openCard(pane: Page, code: string): Promise<void> {
  await closeCard(pane);
  await showTheWholeCourse(pane);
  await clickMap(pane, POINTS[code]);
  await expect(pane.getByTestId("card-title")).toContainText(code);
}

export async function selectField(pane: Page, column: string): Promise<void> {
  await pane.getByTestId(`description-column-${column}`).click();
  await drawn(pane);
  await expect(pane.getByTestId("description-grid")).toHaveAttribute("data-column", column);
}

export async function choose(pane: Page, symbol: string): Promise<void> {
  await pane.getByTestId(`description-symbol-${symbol}`).click();
  await drawn(pane);
}

export async function cellOf(pane: Page, column: string): Promise<{ symbol: string | null; text: string | null } | null> {
  const description = (await mapState(pane)).card?.description;
  const cell = description?.cells.find((each) => each.column === column) ?? (description?.instruction?.cell.column === column ? description.instruction.cell : undefined);
  return cell ? { symbol: cell.symbol, text: cell.text } : null;
}

export async function visibleSymbols(pane: Page): Promise<string[]> {
  return pane.getByTestId("description-grid-scroll").evaluate((scroller) => {
    const frame = scroller.getBoundingClientRect();
    return [...scroller.querySelectorAll<HTMLElement>("[data-symbol]")]
      .filter((tile) => {
        const box = tile.getBoundingClientRect();
        return box.bottom > frame.top + 1 && box.top < frame.bottom - 1;
      })
      .map((tile) => tile.dataset.symbol!);
  });
}

export async function groupButtons(pane: Page): Promise<string[]> {
  return pane.locator('[data-testid^="description-group-"]').evaluateAll((buttons) => buttons.map((button) => (button as HTMLElement).dataset.testid!));
}
