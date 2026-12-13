import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { screensDir } from "./support/environment.ts";
import { COURSE_CONTROLS, drawn, enterStage, launchWithProject, mapState, syntheticEvent, TWO_COURSES } from "./support/mapPage.ts";

const SWIFT_PAGE_OF_TARGET: Record<string, { page: string; stage: number }> = {
  control: { page: "controls", stage: 2 },
  leg: { page: "controls", stage: 2 },
  fork: { page: "forks", stage: 2 },
  relayClass: { page: "classes", stage: 4 },
  maskEdit: { page: "white", stage: 3 },
  sheetWindow: { page: "sheets", stage: 4 },
  splitRanges: { page: "splits", stage: 2 },
  printArea: { page: "printArea", stage: 4 },
};

function wideProject() {
  const far = { id: "far", code: "39", kind: "control" as const, at: { x: 900, y: -40 } };
  return syntheticEvent("広い計画", [...COURSE_CONTROLS, far], TWO_COURSES.map((course) => (course.id === "course-a" ? { ...course, controls: [...course.controls.slice(0, -1), "far", course.controls.at(-1)!] } : course)));
}

async function waitReport(pane: Page): Promise<void> {
  await expect.poll(() => pane.evaluate(() => window.omstrEditorTesting!.report() !== null)).toBe(true);
}

async function rowKinds(pane: Page): Promise<string[]> {
  return pane.getByTestId("finding-row").evaluateAll((rows) => rows.map((row) => (row as HTMLElement).dataset.target ?? ""));
}

test.describe("所見の入口", () => {
  test("TheFindingsCountOpensTheFindingsPageWithoutLeavingTheStage", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "findings-count", wideProject());
    try {
      await enterStage(pane, 2);
      await waitReport(pane);
      const report = (await pane.evaluate(() => window.omstrEditorTesting!.report()))!;
      await expect(pane.getByTestId("top-findings")).toContainText("検査");
      if (report.warnings > 0) await expect(pane.getByTestId("top-findings")).toContainText(`警告 ${report.warnings}`);
      await pane.getByTestId("top-findings").click();
      await drawn(pane);
      const state = await mapState(pane);
      expect(state.page.name).toBe("findings");
      expect(state.stage).toBe(2);
      await expect(pane.getByTestId("top-findings")).toHaveAttribute("aria-pressed", "true");
      await expect(pane.getByTestId("outline-findings")).toHaveAttribute("aria-current", "page");
      expect((await rowKinds(pane)).length).toBeGreaterThan(0);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-findings-page.png`) });
    } finally {
      await projects.close();
    }
  });

  test("EachFindingOpensThePageOfItsTarget", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "findings-targets", wideProject());
    try {
      await waitReport(pane);
      await pane.getByTestId("top-findings").click();
      await drawn(pane);
      const kinds = [...new Set(await rowKinds(pane))];
      expect(kinds).toContain("printArea");
      expect(kinds).toContain("control");
      for (const kind of kinds) {
        await pane.getByTestId("outline-findings").click();
        await drawn(pane);
        await pane.getByTestId("page-scroll").evaluate((scroller) => {
          scroller.scrollTop = 40;
        });
        await pane.locator(`[data-testid=finding-row][data-target=${kind}]`).first().click();
        await drawn(pane);
        const state = await mapState(pane);
        expect({ kind, page: state.page.name, stage: state.stage }).toEqual({ kind, ...SWIFT_PAGE_OF_TARGET[kind] });
        expect(await pane.getByTestId("page-scroll").evaluate((scroller) => scroller.scrollTop)).toBe(0);
        if (kind === "printArea") await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-findings-print-area.png`) });
      }
    } finally {
      await projects.close();
    }
  });
});
