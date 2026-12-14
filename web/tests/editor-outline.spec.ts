import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { screensDir } from "./support/environment.ts";
import { drawn, forkedRelayEvent, launchWithProject, mapState } from "./support/mapPage.ts";

const SWIFT_OUTLINE = [
  { stage: 1, pages: ["下絵", "緯度経度"] },
  { stage: 2, pages: ["コントロール", "コースの設定", "分岐と周回", "分割範囲"] },
  { stage: 3, pages: ["白", "地図の記号", "磁北線", "カスタム"] },
  { stage: 4, pages: ["印刷範囲と定義表", "シート", "クラスと割り当て"] },
];

const PAGE_ORDER = ["underlays", "georeference", "controls", "courseSettings", "forks", "splits", "white", "mapSymbols", "northLines", "custom", "printArea", "sheets", "classes"];

async function outlineRows(pane: Page): Promise<{ testid: string; text: string }[]> {
  return pane.getByTestId("outline").locator(":scope > *").evaluateAll((rows) => rows.map((row) => ({ testid: (row as HTMLElement).dataset.testid ?? row.tagName.toLowerCase(), text: row.textContent ?? "" })));
}

async function currentPage(pane: Page): Promise<string> {
  return (await mapState(pane)).page.name;
}

async function pressPage(pane: Page, name: string): Promise<void> {
  await pane.getByTestId(`outline-page-${name}`).click();
  await drawn(pane);
}

function luminance(rgb: string): number {
  const [r, g, b] = rgb.match(/\d+/g)!.slice(0, 3).map((value) => {
    const channel = Number(value) / 255;
    return channel <= 0.03928 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

test.describe("目次", () => {
  test("TheOutlineListsFourStagesThirteenPagesAndTheFindingsRow", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "outline-rows");
    try {
      const rows = await outlineRows(pane);
      const expected = SWIFT_OUTLINE.flatMap(({ stage, pages }) => [`stage-row-${stage}`, ...pages.map(() => "page")]).concat(["hr", "outline-findings", "outline-analysis"]);
      expect(rows.map((row) => (row.testid.startsWith("outline-page-") ? "page" : row.testid))).toEqual(expected);
      const pageTitles = rows.filter((row) => row.testid.startsWith("outline-page-")).map((row) => row.text.replace("全", ""));
      expect(pageTitles).toEqual(SWIFT_OUTLINE.flatMap(({ pages }) => pages));
      expect(rows.at(-2)!.text).toContain("検査");
      expect(rows.at(-1)!.text).toBe("走りを振り返る");
      const allCourses = await pane.locator(".page-row:has(.all-courses)").evaluateAll((rows) => rows.map((row) => (row as HTMLElement).dataset.testid));
      expect(allCourses).toEqual(["outline-page-custom", "outline-page-sheets", "outline-page-classes"]);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-outline-rows.png`) });
    } finally {
      await projects.close();
    }
  });

  test("TheEditorPagesMatchTheRustPageList", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "outline-table");
    try {
      const views = (await pane.getByTestId("sidebar").getAttribute("data-views"))!.split(" ");
      const table = JSON.parse((await pane.getByTestId("outline").getAttribute("data-page-table"))!) as { stages: { number: number; pages: string[] }[]; outside: string[] };
      const rustPages = [...table.stages.flatMap((stage) => stage.pages), ...table.outside];
      expect([...views].sort()).toEqual([...rustPages].sort());
      expect(new Set(views).size).toBe(views.length);
      const menu = await pane.getByTestId("page-menu").locator("option").evaluateAll((options) => options.map((option) => (option as HTMLOptionElement).value));
      expect(menu).toEqual([...table.stages.flatMap((stage) => stage.pages), ...table.outside, "openAnalysis"]);
    } finally {
      await projects.close();
    }
  });

  test("PressingAPageShowsOnlyThatPageAndHandsTheKeysToTheCanvas", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "outline-press");
    try {
      for (const name of ["courseSettings", "northLines", "sheets", "georeference"]) {
        await pressPage(pane, name);
        expect(await currentPage(pane)).toBe(name);
        await expect(pane.getByTestId("sidebar")).toHaveAttribute("data-page", name);
        await expect(pane.locator('.page-row[aria-current="page"]')).toHaveCount(1);
        await expect(pane.getByTestId(`outline-page-${name}`)).toHaveAttribute("aria-current", "page");
        await expect(pane.getByTestId("map-canvas")).toBeFocused();
      }
      expect((await mapState(pane)).stage).toBe(1);
    } finally {
      await projects.close();
    }
  });

  test("ThePageHeaderNamesThePageAndWhatItReaches", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "outline-header");
    try {
      await pane.getByTestId("course-picker").selectOption("course-a");
      await drawn(pane);
      const courseName = (await mapState(pane)).courses.find((course) => course.id === "course-a")!.name;
      const expected: [string, string, string | null][] = [
        ["underlays", "下絵", null],
        ["controls", "コントロール", courseName],
        ["northLines", "磁北線", `${courseName}・全コース`],
        ["custom", "カスタム", "全コース"],
        ["classes", "クラスと割り当て", "全コース"],
      ];
      for (const [name, title, reach] of expected) {
        await pressPage(pane, name);
        await expect(pane.getByTestId("sidebar-title")).toHaveText(title);
        if (reach === null) await expect(pane.getByTestId("sidebar-reach")).toBeHidden();
        else await expect(pane.getByTestId("sidebar-reach")).toHaveText(reach);
      }
      await pane.getByTestId("top-findings").click();
      await drawn(pane);
      await expect(pane.getByTestId("sidebar-title")).toHaveText("検査");
      await expect(pane.getByTestId("sidebar-reach")).toHaveText("全コース");
    } finally {
      await projects.close();
    }
  });

  test("TheSelectedRowsKeepWhiteTextReadable", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "outline-contrast");
    try {
      for (const scheme of ["light", "dark"] as const) {
        await pane.emulateMedia({ colorScheme: scheme });
        for (const testid of ["outline-page-controls", "outline-findings"]) {
          await pane.getByTestId(testid).click();
          await drawn(pane);
          const colours = await pane.getByTestId(testid).evaluate((row) => ({ fill: getComputedStyle(row).backgroundColor, text: getComputedStyle(row).color }));
          expect(luminance(colours.text)).toBeGreaterThan(0.99);
          expect((1.05) / (luminance(colours.fill) + 0.05)).toBeGreaterThanOrEqual(4.5);
          expect(luminance(colours.fill)).toBeGreaterThan(0.04);
        }
      }
    } finally {
      await projects.close();
    }
  });

  test("TheOutlineAndThePageKeepTheirWidths", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "outline-widths");
    try {
      await pane.setViewportSize({ width: 600, height: 700 });
      await drawn(pane);
      const widths = async () => ({
        outline: (await pane.getByTestId("outline").boundingBox())!.width,
        sidebar: (await pane.getByTestId("sidebar").boundingBox())!.width,
        editor: (await pane.getByTestId("editor").boundingBox())!.width,
        map: (await pane.getByTestId("map-area").boundingBox())!.width,
      });
      const narrow = await widths();
      expect(narrow.outline).toBe(151);
      expect(narrow.sidebar).toBe(300);
      expect(narrow.editor).toBe(820);
      expect(narrow.map).toBeGreaterThanOrEqual(300);
      await pane.setViewportSize({ width: 1200, height: 700 });
      await drawn(pane);
      const wide = await widths();
      expect(wide.outline).toBe(151);
      expect(wide.sidebar).toBe(300);
      expect(wide.map).toBe(1200 - 451);
    } finally {
      await projects.close();
    }
  });

  test("HidingTheOutlineIsRememberedAndNarrowsTheSidebar", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "outline-hide");
    try {
      await pane.setViewportSize({ width: 600, height: 700 });
      await pane.getByTestId("toggle-outline").click();
      await expect(pane.getByTestId("outline")).toBeHidden();
      await expect(pane.getByTestId("editor")).toHaveAttribute("data-outline", "hidden");
      expect((await pane.getByTestId("editor").boundingBox())!.width).toBe(720);
      expect((await pane.getByTestId("sidebar").boundingBox())!.x).toBe(0);
      await pane.reload();
      await expect(pane.locator("body")).toHaveAttribute("data-ready", "true");
      await expect(pane.getByTestId("outline")).toBeHidden();
      await expect(pane.getByTestId("toggle-outline")).toHaveText("目次を出す");
      await pane.getByTestId("toggle-outline").click();
      await expect(pane.getByTestId("outline")).toBeVisible();
      expect((await pane.getByTestId("editor").boundingBox())!.width).toBe(820);
      await pane.reload();
      await expect(pane.locator("body")).toHaveAttribute("data-ready", "true");
      await expect(pane.getByTestId("outline")).toBeVisible();
    } finally {
      await projects.close();
    }
  });

  test("AKeyHidesTheOutlineAndThePageMenuListsEveryPage", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "outline-key");
    try {
      await pane.getByTestId("map-canvas").focus();
      await pane.keyboard.press("Control+Meta+s");
      await expect(pane.getByTestId("outline")).toBeHidden();
      await pane.keyboard.press("Control+Meta+s");
      await expect(pane.getByTestId("outline")).toBeVisible();
      const groups = await pane.getByTestId("page-menu").locator(":scope > *").evaluateAll((items) =>
        items.map((item) => (item.tagName === "OPTGROUP" ? { label: (item as HTMLOptGroupElement).label, pages: [...item.children].map((option) => option.textContent) } : { label: null, pages: [item.textContent] })),
      );
      expect(groups.map((group) => group.pages)).toEqual([...SWIFT_OUTLINE.map(({ pages }) => pages), ["検査"], ["走りを振り返る"]]);
      expect(groups.slice(0, 4).every((group) => group.label !== null)).toBe(true);
      await pane.getByTestId("page-menu").selectOption("sheets");
      await drawn(pane);
      expect(await currentPage(pane)).toBe("sheets");
      expect((await mapState(pane)).stage).toBe(4);
    } finally {
      await projects.close();
    }
  });

  test("TheArrowKeysStepThroughThePagesAndStopAtTheEnds", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "outline-arrows");
    try {
      await pane.getByTestId("outline-page-underlays").focus();
      const seen = [await currentPage(pane)];
      for (let step = 0; step < PAGE_ORDER.length; step += 1) {
        await pane.keyboard.press("ArrowDown");
        await drawn(pane);
        seen.push(await currentPage(pane));
      }
      expect(seen).toEqual([...PAGE_ORDER, "classes"]);
      await expect(pane.getByTestId("outline-page-classes")).toBeFocused();
      for (let step = 0; step < PAGE_ORDER.length; step += 1) {
        await pane.keyboard.press("ArrowUp");
        await drawn(pane);
      }
      expect(await currentPage(pane)).toBe("underlays");
      expect((await mapState(pane)).stage).toBe(1);
    } finally {
      await projects.close();
    }
  });

  test("BlueDotsMarkOnlyTheChangedPages", async ({ playwright, browserName }) => {
    const dots = (pane: Page) => pane.locator("[data-testid^=outline-changed-]").evaluateAll((items) => items.map((item) => (item as HTMLElement).dataset.testid));
    for (const omitsNorthLines of [false, true]) {
      const relay = forkedRelayEvent();
      (relay.event as { courses: { omitsNorthLines: boolean }[] }).courses[0].omitsNorthLines = omitsNorthLines;
      const { window: projects, pane } = await launchWithProject(playwright, browserName, `outline-dots-${omitsNorthLines}`, relay);
      try {
        await pane.getByTestId("course-picker").selectOption("R");
        await drawn(pane);
        expect(await dots(pane)).toEqual(omitsNorthLines ? ["outline-changed-forks", "outline-changed-northLines"] : ["outline-changed-forks"]);
        await pane.getByTestId("toggle-outline").click();
        await expect(pane.getByTestId("outline")).toBeHidden();
        await expect(pane.locator("[data-testid^=outline-changed-]:visible")).toHaveCount(0);
      } finally {
        await projects.close();
      }
    }
  });
});

