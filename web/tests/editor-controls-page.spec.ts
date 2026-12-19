import { expect, test, type Page } from "@playwright/test";
import { decodePng } from "./support/png.ts";
import { canvasBox, clickMap, COURSE_CONTROLS, courseProject, drawn, enterStage, launchWithProject, mapState, mapView, pageOf, type Point } from "./support/mapPage.ts";

const CONTROL_31 = COURSE_CONTROLS[1].at;
const CONTROL_32 = COURSE_CONTROLS[2].at;

async function openControls(pane: Page, course = "course-a"): Promise<void> {
  await enterStage(pane, 2);
  await pane.getByTestId("course-picker").selectOption(course);
  await drawn(pane);
  expect((await mapState(pane)).page.name).toBe("controls");
}

async function checked(pane: Page): Promise<void> {
  await expect.poll(() => pane.evaluate(() => window.omstrEditorTesting!.report() !== null)).toBe(true);
  await drawn(pane);
}

function changedPixels(before: Buffer, after: Buffer): number {
  const plain = decodePng(before);
  const selected = decodePng(after);
  let changed = 0;
  for (let y = 0; y < Math.min(plain.height, selected.height); y += 2) {
    for (let x = 0; x < Math.min(plain.width, selected.width); x += 2) {
      const at = (y * plain.width + x) * 4;
      const other = (y * selected.width + x) * 4;
      if ([0, 1, 2, 3].some((channel) => plain.data[at + channel] !== selected.data[other + channel])) changed += 1;
    }
  }
  return changed;
}

async function expectShownBesideTheCard(pane: Page, at: Point): Promise<void> {
  const shown = await pageOf(pane, at);
  const canvas = await canvasBox(pane);
  const card = (await pane.getByTestId("map-card").boundingBox())!;
  expect(shown.x).toBeGreaterThan(canvas.left);
  expect(shown.x).toBeLessThan(canvas.left + canvas.width);
  expect(shown.y).toBeGreaterThan(canvas.top);
  expect(shown.y).toBeLessThan(canvas.top + canvas.height);
  const covered = shown.x >= card.x && shown.x <= card.x + card.width && shown.y >= card.y && shown.y <= card.y + card.height;
  expect(covered).toBe(false);
}

test.describe("コントロールのページ", () => {
  test("TheControlsPageListsTheCourseWithItsLength", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "controls-list");
    try {
      await openControls(pane);
      const rows = (await mapState(pane)).controls.rows;
      expect(rows.map((row) => row.mark)).toEqual(["S", "1", "2", "F"]);
      expect(rows.map((row) => row.code)).toEqual(["S1", "31", "32", "F1"]);
      expect(rows[0].legMetres).toBeNull();
      expect(rows.slice(1).every((row) => row.legMetres !== null && row.legMetres > 0)).toBe(true);
      const length = rows.slice(1).reduce((total, row) => total + row.legMetres!, 0);
      await expect(pane.getByTestId("control-list-summary")).toHaveText(`${Math.round(length)} m・2 個`);
      await expect(pane.getByTestId("control-list").locator(".control-row")).toHaveCount(4);
      await expect(pane.getByTestId("control-row-course-a-1").locator(".code")).toHaveText("31");
      await expect(pane.getByTestId("control-row-course-a-1").locator(".leg")).toHaveText(`${Math.round(rows[1].legMetres!)} m`);
      await pane.getByTestId("course-picker").selectOption("course-b");
      await drawn(pane);
      expect((await mapState(pane)).controls.rows.map((row) => row.code)).toEqual(["S1", "32", "F1"]);
      await expect(pane.getByTestId("control-list-summary")).toContainText("・1 個");
    } finally {
      await projects.close();
    }
  });

  test("ClickingARowSelectsThatControlAndBringsItIntoView", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "controls-row-click");
    try {
      await openControls(pane);
      for (const [id, at] of [["course-a-2", CONTROL_32], ["course-a-1", CONTROL_31], ["course-a-1", CONTROL_31]] as const) {
        await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 600, y: -600 }, 6));
        await drawn(pane);
        await pane.getByTestId(`control-row-${id}`).click();
        await drawn(pane);
        const state = await mapState(pane);
        expect(state.selection).toMatchObject({ kind: "control", id });
        const view = await mapView(pane);
        expect(view.pointsPerMm).toBe(6);
        await expectShownBesideTheCard(pane, at);
        expect(state.controls.rows.filter((row) => row.selected).map((row) => row.id)).toEqual([id]);
      }
    } finally {
      await projects.close();
    }
  });

  test("PickingAControlOnTheMapMarksItsRow", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "controls-pick");
    try {
      await openControls(pane);
      await clickMap(pane, CONTROL_31);
      expect((await mapState(pane)).controls.rows.filter((row) => row.selected).map((row) => row.code)).toEqual(["31"]);
      await expect(pane.getByTestId("control-row-course-a-1")).toHaveAttribute("aria-pressed", "true");
      await expect(pane.getByTestId("control-row-course-a-2")).toHaveAttribute("aria-pressed", "false");
    } finally {
      await projects.close();
    }
  });

  test("TheSelectedRowStandsOutFromTheOthers", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "controls-selected-row");
    try {
      await openControls(pane);
      const row = pane.getByTestId("control-row-course-a-1");
      await pane.mouse.move(0, 0);
      const plain = await row.screenshot();
      await clickMap(pane, CONTROL_31);
      await pane.mouse.move(0, 0);
      await expect(row).toHaveAttribute("data-selected", "true");
      const selected = await row.screenshot();
      expect(changedPixels(plain, selected)).toBeGreaterThan(500);
    } finally {
      await projects.close();
    }
  });

  test("ARowWithoutAFeatureCarriesTheWarning", async ({ playwright, browserName }) => {
    const project = courseProject("定義の足りない計画");
    const controls = (project.event as { controls: { id: string; description: Record<string, string> }[] }).controls;
    controls.find((control) => control.id === "control-31")!.description = { feature: "1.7" };
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "controls-warning", project);
    try {
      await openControls(pane);
      await checked(pane);
      const rows = (await mapState(pane)).controls.rows;
      expect(rows.find((row) => row.code === "31")!.warns).toBe(false);
      expect(rows.find((row) => row.code === "32")!.warns).toBe(true);
      await expect(pane.getByTestId("control-row-course-a-2").locator('[data-warns="true"]')).toHaveText("!");
      await expect(pane.getByTestId("control-row-course-a-1").locator('[data-warns="true"]')).toHaveCount(0);
      await expect(pane.getByTestId("control-row-course-a-1").locator('[data-column="D"] svg[data-symbol-picture="1.7"]')).toHaveCount(1);
    } finally {
      await projects.close();
    }
  });

  test("ControlsOutsideTheCourseAreShownFromTheControlsPageOnly", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "controls-pool");
    try {
      await openControls(pane, "course-b");
      await expect(pane.getByTestId("show-pool-controls")).toBeChecked();
      await clickMap(pane, CONTROL_31);
      expect((await mapState(pane)).selection).toMatchObject({ kind: "poolControl", code: "31" });
      await pane.getByTestId("show-pool-controls").uncheck();
      await drawn(pane);
      expect((await mapState(pane)).controls.showsPoolControls).toBe(false);
      await clickMap(pane, CONTROL_31);
      expect((await mapState(pane)).selection).toBeNull();
      for (const page of ["courseSettings", "splits", "underlays"]) {
        await pane.getByTestId("page-menu").selectOption(page);
        await drawn(pane);
        await expect(pane.getByTestId("show-pool-controls"), page).toHaveCount(0);
      }
      await pane.getByTestId("page-menu").selectOption("controls");
      await drawn(pane);
      await expect(pane.getByTestId("show-pool-controls")).not.toBeChecked();
      await pane.getByTestId("show-pool-controls").check();
      await drawn(pane);
      expect((await mapState(pane)).controls.showsPoolControls).toBe(true);
    } finally {
      await projects.close();
    }
  });
});
