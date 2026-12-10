import { readFileSync } from "node:fs";
import { expect, test, type Page } from "@playwright/test";
import { launchProjects, samplePhoto } from "./support/projects.ts";
import { chooseSlot, clickMap, COURSE_CONTROLS, drawn, mapState, enterStage, importProject, launchWithProject, openInEditor, photoUnderlay, syntheticEvent, TWO_COURSES } from "./support/mapPage.ts";

async function shownDock(page: Page) {
  return page.getByTestId("dock-slot").evaluateAll((buttons) => buttons.map((button) => ({ name: (button as HTMLElement).dataset.slot, title: button.getAttribute("title"), label: button.textContent })));
}

test.describe("台と段階の行", () => {
  test("EachStagesDockShowsTheToolsRustLists", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-dock-table");
    try {
      for (const stage of [1, 2, 3, 4]) {
        await enterStage(pane, stage);
        const listed = await pane.evaluate((number) => window.omstrEditorTesting!.dockTable(number, false), stage);
        expect(listed.length, `段階 ${stage}`).toBeGreaterThan(0);
        expect(await shownDock(pane), `段階 ${stage}`).toEqual(listed.map((slot) => ({ name: slot.name, title: slot.title, label: slot.label })));
        await expect(pane.getByTestId(`stage-row-${stage}`)).toHaveAttribute("aria-current", "true");
      }
    } finally {
      await projects.close();
    }
  });

  test("EnteringAStageBringsBackTheToolLastUsedThere", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-stage-tool");
    try {
      const slot = async () => (await mapState(pane)).tool.slot;
      await enterStage(pane, 2);
      expect(await slot()).toBe("select");
      await chooseSlot(pane, "control");
      await enterStage(pane, 3);
      expect(await slot()).toBe("select");
      await chooseSlot(pane, "special");
      const special = (await mapState(pane)).tool;
      await enterStage(pane, 2);
      expect(await slot()).toBe("control");
      await enterStage(pane, 3);
      expect((await mapState(pane)).tool).toEqual(special);
      await enterStage(pane, 4);
      expect(await slot()).toBe("select");
    } finally {
      await projects.close();
    }
  });

  test("ChoosingAToolMovesToItsStageAndChoosingSelectStaysPut", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-tool-stage");
    try {
      for (const stage of [1, 2, 3, 4]) {
        await enterStage(pane, stage);
        for (const slot of (await mapState(pane)).dock.map((entry) => entry.name)) {
          await chooseSlot(pane, slot);
          expect((await mapState(pane)).stage, `${stage} ${slot}`).toBe(stage);
          await chooseSlot(pane, "select");
          expect((await mapState(pane)).stage, `${stage} select`).toBe(stage);
        }
      }
    } finally {
      await projects.close();
    }
  });

  test("ChangingStageClosesTheSelectionAndKeepsTheCourse", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-stage-change");
    try {
      await enterStage(pane, 2);
      await pane.getByTestId("course-picker").selectOption("course-b");
      await drawn(pane);
      await clickMap(pane, { x: 80, y: 0 });
      expect((await mapState(pane)).selection).not.toBeNull();
      await enterStage(pane, 3);
      const kept = await mapState(pane);
      expect(kept.selection).toBeNull();
      expect(kept.course).toBe("course-b");
      await chooseSlot(pane, "special");
      await clickMap(pane, { x: 10, y: -40 });
      expect((await mapState(pane)).pendingPoints).toBe(1);
      await enterStage(pane, 2);
      const dropped = await mapState(pane);
      expect(dropped.pendingPoints).toBe(0);
      expect(dropped.course).toBe("course-b");
    } finally {
      await projects.close();
    }
  });

  test("OpeningStartsOnTheMapStageWithoutUnderlaysAndOnTheCourseStageWithThem", async ({ playwright, browserName }) => {
    const projects = await launchProjects(playwright, browserName, "map-opening-stage");
    try {
      await importProject(projects.page, "without", syntheticEvent("Empty", [], []));
      await importProject(projects.page, "with", syntheticEvent("下絵あり", COURSE_CONTROLS, TWO_COURSES, { underlays: [photoUnderlay("underlay-photo")] }), { "underlay-photo": readFileSync(samplePhoto) });
      const names = await projects.page.getByTestId("project-list").locator("li").evaluateAll((items) => items.map((item) => item.textContent ?? ""));
      const withIndex = names.findIndex((name) => name.includes("with") && !name.includes("without"));
      const withoutIndex = names.findIndex((name) => name.includes("without"));
      await openInEditor(projects.page, withoutIndex);
      expect((await mapState(projects.page)).stage).toBe(1);
      await projects.page.getByTestId("back-to-list").click();
      await projects.page.waitForURL(/\/projects/);
      await expect(projects.page.locator("body")).toHaveAttribute("data-ready", "true");
      await openInEditor(projects.page, withIndex);
      expect((await mapState(projects.page)).stage).toBe(2);
    } finally {
      await projects.close();
    }
  });

  test("TheStageRowsShowTheBadgesAndMarkTheCurrentStage", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-stage-rows");
    try {
      await expect(pane.getByTestId("stage-badge-2")).toHaveText("2");
      await expect(pane.getByTestId("stage-badge-4")).toHaveText("✓");
      await expect(pane.getByTestId("stage-badge-1")).toHaveCount(0);
      await expect(pane.getByTestId("stage-badge-3")).toHaveCount(0);
      const current = () => pane.getByTestId("outline").locator("[aria-current=true]").evaluateAll((rows) => rows.map((row) => (row as HTMLElement).dataset.testid));
      expect(await current()).toEqual(["stage-row-1"]);
      await enterStage(pane, 4);
      expect(await current()).toEqual(["stage-row-4"]);
    } finally {
      await projects.close();
    }
  });

  test("AStageRowPressedWhileThePageRedrawsStillEntersTheStage", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-stage-row-redraw");
    try {
      const row = (await pane.getByTestId("stage-row-2").boundingBox())!;
      await pane.mouse.move(row.x + row.width / 2, row.y + row.height / 2);
      await pane.mouse.down();
      const course = (await mapState(pane)).course;
      await pane.evaluate((shown) => window.omstrEditorTesting!.show(shown, false), course);
      await pane.mouse.up();
      await drawn(pane);
      expect((await mapState(pane)).stage).toBe(2);
    } finally {
      await projects.close();
    }
  });
});
