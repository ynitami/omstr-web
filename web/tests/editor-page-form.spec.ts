import { readFileSync } from "node:fs";
import { expect, test, type Page } from "@playwright/test";
import { samplePhoto } from "./support/projects.ts";
import { drawn, launchWithProject, mapState, placeUnderlayFile } from "./support/mapPage.ts";

const PAGE_STYLE = { labelWidth: 84, columnSpacing: 8 };

const PAGES_BUILT_FROM_THE_FORM = ["underlays", "georeference", "controls", "courseSettings", "forks", "splits", "white", "mapSymbols", "northLines", "custom", "printArea", "sheets", "classes"];

const LIST_PAGES = ["findings"];

type Box = { left: number; right: number; top: number; bottom: number };
type RowLayout = { label: Box; value: Box; text: string; labelOverflows: boolean };
type PageLayout = { sidebar: Box; outside: string[]; rows: RowLayout[]; bodyChildren: string[] };

async function addPhoto(pane: Page): Promise<void> {
  await placeUnderlayFile(pane, { name: "image-b.jpg", mimeType: "image/jpeg", buffer: readFileSync(samplePhoto) });
  await expect.poll(async () => (await mapState(pane)).underlays.at(-1)?.status.kind).toBe("loaded");
  await drawn(pane);
}

async function everyPage(pane: Page): Promise<string[]> {
  const table = JSON.parse((await pane.locator("[data-page-table]").getAttribute("data-page-table"))!) as { stages: { pages: string[] }[]; outside: string[] };
  return [...table.stages.flatMap((stage) => stage.pages), ...table.outside];
}

async function showPage(pane: Page, name: string): Promise<void> {
  await pane.getByTestId("page-menu").selectOption(name);
  await drawn(pane);
}

async function layoutOf(pane: Page): Promise<PageLayout> {
  return pane.evaluate(() => {
    const boxOf = (element: Element) => {
      const rect = element.getBoundingClientRect();
      return { left: rect.left, right: rect.right, top: rect.top, bottom: rect.bottom };
    };
    const sidebar = document.querySelector('[data-testid="sidebar"]')!;
    const body = document.querySelector('[data-testid="page-body"]')!;
    const limit = boxOf(sidebar);
    const shown = [...body.querySelectorAll("*")].filter((element) => {
      const rect = element.getBoundingClientRect();
      return rect.width > 0 && rect.height > 0 && getComputedStyle(element).visibility !== "hidden";
    });
    const outside = shown
      .filter((element) => !element.closest(".row-menu-items, .info-note"))
      .filter((element) => {
        const rect = element.getBoundingClientRect();
        return rect.left < limit.left - 0.5 || rect.right > limit.right + 0.5;
      })
      .map((element) => `${element.tagName} ${(element as HTMLElement).dataset.testid ?? element.className}`);
    const rows = [...body.querySelectorAll<HTMLElement>('[data-form="row"]')].map((row) => {
      const label = row.querySelector(":scope > .form-label")!;
      const value = row.querySelector(":scope > .form-value")!;
      return { label: boxOf(label), value: boxOf(value), text: label.textContent ?? "", labelOverflows: label.scrollWidth > label.clientWidth + 0.5 };
    });
    const bodyChildren = [...body.children].map((child) => (child as HTMLElement).dataset.form ?? child.tagName);
    return { sidebar: limit, outside, rows, bodyChildren };
  });
}

test.describe("ページのフォーム", () => {
  test("ThePageFormKeepsRowsAndLabelsInsideTheColumn", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "page-form-every-page");
    try {
      await addPhoto(pane);
      await pane.getByTestId("course-picker").selectOption("course-a");
      await drawn(pane);
      const built: string[] = [];
      for (const name of await everyPage(pane)) {
        await showPage(pane, name);
        expect((await mapState(pane)).page.name).toBe(name);
        const layout = await layoutOf(pane);
        expect(layout.outside, name).toEqual([]);
        for (const row of layout.rows) {
          expect(row.label.right, `${name} ${row.text}`).toBeLessThanOrEqual(row.value.left - PAGE_STYLE.columnSpacing + 0.5);
          expect(row.label.right - row.label.left, `${name} ${row.text}`).toBeLessThanOrEqual(PAGE_STYLE.labelWidth + 0.5);
          expect(row.labelOverflows, `${name} ${row.text}`).toBe(false);
        }
        if (layout.bodyChildren.length === 0 || LIST_PAGES.includes(name)) continue;
        built.push(name);
        expect(layout.bodyChildren.every((form) => form === "box" || form === "caption"), `${name} ${layout.bodyChildren.join(" ")}`).toBe(true);
        expect(await pane.getByTestId("page-body").locator('[data-form="box"]').count(), name).toBeGreaterThan(0);
      }
      expect(built).toEqual(PAGES_BUILT_FROM_THE_FORM);
    } finally {
      await projects.close();
    }
  });

  test("TheUnderlaysPageIsBuiltFromTheSharedForm", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "page-form-underlays");
    try {
      await addPhoto(pane);
      const body = pane.getByTestId("page-body");
      await expect(body.locator(':scope > [data-form="caption"]')).toHaveCount(1);
      const row = pane.getByTestId("underlay-row");
      await expect(row).toHaveAttribute("data-form", "box");
      await expect(row.locator('[data-form="row-menu"]')).toHaveCount(1);
      const labels = await row.locator(':scope > [data-form="row"] > .form-label').allTextContents();
      expect(labels).toEqual(["薄く", "表示"]);
      const widths = await row.locator(':scope > [data-form="row"]').evaluateAll((rows) => rows.map((each) => Number((each as HTMLElement).dataset.labelWidth)));
      for (const [index, label] of labels.entries()) expect(widths[index], label).toBe(await pane.evaluate((text) => window.omstrEditorTesting!.labelWidth(text), label));
      const columns = await row.locator(':scope > [data-form="row"] > .form-value').evaluateAll((values) => values.map((value) => Math.round(value.getBoundingClientRect().left)));
      expect(new Set(columns).size).toBe(1);
    } finally {
      await projects.close();
    }
  });

  test("ALongLabelWrapsInsideTheLabelColumn", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "page-form-long-label");
    try {
      const width = (label: string) => pane.evaluate((text) => window.omstrEditorTesting!.labelWidth(text), label);
      expect(await width("とても長いラベルの名前がここに入る")).toBe(PAGE_STYLE.labelWidth);
      expect(await width("")).toBe(0);
      expect(await width("形")).toBeLessThan(await width("区間"));
    } finally {
      await projects.close();
    }
  });
});
