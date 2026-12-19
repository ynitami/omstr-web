import { expect, test, type Page } from "@playwright/test";
import { takeScreen } from "./support/screens.ts";
import { drawn, enterStage, launchWithProject } from "./support/mapPage.ts";
import { launchOcad, openPage } from "./support/mapSymbolsPage.ts";
import { openSheetOnPaper, paperProject } from "./support/sheetPage.ts";
import { openPrintAreaPage, printAreaProject } from "./support/printArea.ts";
import { EXCHANGE, FLIP, openSplitsPage, splitProject } from "./support/splits.ts";

type Box = { left: number; right: number; top: number; bottom: number };

async function boxOf(page: Page, selector: string): Promise<Box> {
  return page.locator(selector).first().evaluate((element) => {
    const rect = element.getBoundingClientRect();
    return { left: rect.left, right: rect.right, top: rect.top, bottom: rect.bottom };
  });
}

async function everyBubbleStaysInside(page: Page, where: string, screen?: string): Promise<number> {
  const topics = await page.locator('[data-testid="sidebar"] .info-button:visible').evaluateAll((buttons) => buttons.map((button) => (button as HTMLElement).dataset.testid!));
  expect(topics.length, `${where} に情報の窓がある`).toBeGreaterThan(0);
  const sidebar = await boxOf(page, '[data-testid="sidebar"]');
  for (const topic of topics) {
    await page.getByTestId(topic).click();
    await drawn(page);
    const note = page.getByTestId("info-note");
    await expect(note, `${where} の ${topic}`).toBeVisible();
    const box = await boxOf(page, '[data-testid="info-note"]');
    expect(box.left, `${where} の ${topic} の左端`).toBeGreaterThanOrEqual(sidebar.left - 0.5);
    expect(box.right, `${where} の ${topic} の右端`).toBeLessThanOrEqual(sidebar.right + 0.5);
    if (screen && topic === topics[0]) await takeScreen(page, screen, note);
    await page.getByTestId(topic).click();
    await drawn(page);
    await expect(note).toHaveCount(0);
  }
  return topics.length;
}

test.describe("情報の吹き出し", () => {
  test("InfoBubblesStayInsideTheSidebarOnEveryPage", async ({ playwright, browserName }) => {
    test.setTimeout(180_000);
    const ocad = await launchOcad(playwright, browserName, "info-north-lines");
    try {
      await openPage(ocad.pane, "northLines");
      await everyBubbleStaysInside(ocad.pane, "磁北線のページ", `${browserName}-info-bubble-north-lines`);
    } finally {
      await ocad.window.close();
    }

    const paper = await launchWithProject(playwright, browserName, "info-sheets", paperProject());
    try {
      await enterStage(paper.pane, 4);
      await openSheetOnPaper(paper.pane, "シート 1");
      await everyBubbleStaysInside(paper.pane, "シートのページ");
      await paper.pane.getByTestId("window-row-2").click();
      await drawn(paper.pane);
      await everyBubbleStaysInside(paper.pane, "窓の欄", `${browserName}-info-bubble-window-fields`);
    } finally {
      await paper.window.close();
    }

    const print = await launchWithProject(playwright, browserName, "info-print-area", printAreaProject({ a: { description: { topLeft: { x: 120, y: -10 }, cellSize: 6 } } }));
    try {
      await openPrintAreaPage(print.pane);
      await everyBubbleStaysInside(print.pane, "印刷範囲のページ");
    } finally {
      await print.window.close();
    }

    const splits = await launchWithProject(playwright, browserName, "info-splits", splitProject([{ ...FLIP, splits: ["flip-b"] }, EXCHANGE]));
    try {
      await openSplitsPage(splits.pane);
      await everyBubbleStaysInside(splits.pane, "分割範囲のページ");
    } finally {
      await splits.window.close();
    }
  });
});
