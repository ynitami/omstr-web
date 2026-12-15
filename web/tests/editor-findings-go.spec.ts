import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test } from "@playwright/test";
import { screensDir } from "./support/environment.ts";
import { sampleProjectPath } from "./support/projects.ts";
import { drawn, enterStage, launchWithProject, mapState, mapView, syntheticEvent, type ControlSpec } from "./support/mapPage.ts";
import { checkedState, chooseCourse, forkedRelayCourses, openFindingsPage, relayWithTeams, rowWithHeading, sharedControlEvent } from "./support/findingsScenes.ts";

const OUTPUT_STAGE = 4;

function markerEvent() {
  const controls: ControlSpec[] = [
    { id: "control-s1", code: "S1", kind: "start", at: { x: 0, y: 0 } },
    { id: "control-31", code: "31", at: { x: 40, y: 0 } },
    { id: "control-f1", code: "F1", kind: "finish", at: { x: 80, y: 0 } },
  ];
  return syntheticEvent("Markers", controls, [{ id: "course-a", name: "A", controls: ["control-s1", "control-31", "control-f1"] }], {
    specialSymbols: [{ angleDegrees: 0, id: "special-708", points: [{ x: 60, y: -20 }, { x: 60, y: 20 }], symbol: "outOfBoundsBoundary" }],
  });
}

test.describe("所見から行き先へ", () => {
  test("AControlFindingSaysWhereItGoesAndSelectsTheControlInStage2", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "go-control", sharedControlEvent());
    try {
      await chooseCourse(pane, "B");
      await enterStage(pane, OUTPUT_STAGE);
      await checkedState(pane);
      await openFindingsPage(pane);
      const row = await rowWithHeading(pane, "警告・31");
      await expect(row.getByTestId("finding-courses")).toHaveText("コース A・B で");
      await expect(row.getByTestId("finding-destination")).toHaveText("段階 2 で直す →");
      await row.click();
      await drawn(pane);
      const state = await mapState(pane);
      expect(state.stage).toBe(2);
      expect(state.course).toBe("B");
      expect(state.selection).toMatchObject({ kind: "control", id: "B-31" });
      expect(state.card?.kind).toBe("selection");
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-findings-go-control.png`) });
    } finally {
      await projects.close();
    }
  });

  test("ALegFindingSelectsTheLegAndBringsItIntoView", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "go-leg", markerEvent());
    try {
      await chooseCourse(pane, "course-a");
      await checkedState(pane);
      await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 400, y: 400 }, 6));
      await drawn(pane);
      await openFindingsPage(pane);
      const row = pane.locator('[data-testid=finding-row][data-target="leg"]');
      await expect(row).toHaveCount(1);
      await expect(row.getByTestId("finding-heading")).toHaveText("警告・31→F1");
      await expect(row.getByTestId("finding-destination")).toHaveText("段階 2 で直す →");
      await row.click();
      await drawn(pane);
      const state = await mapState(pane);
      expect(state.stage).toBe(2);
      expect(state.selection).toMatchObject({ kind: "leg", fromCode: "31", toCode: "F1" });
      expect(state.card).not.toBeNull();
      const centre = (await mapView(pane)).centre;
      expect(Math.hypot(centre.x - 60, centre.y)).toBeLessThan(0.5);
    } finally {
      await projects.close();
    }
  });

  test("AFindingOfAnotherCourseNamesThatCourseAndSwitchesToIt", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "go-other-course", sharedControlEvent());
    try {
      await chooseCourse(pane, null);
      await enterStage(pane, OUTPUT_STAGE);
      await checkedState(pane);
      await openFindingsPage(pane);
      const row = await rowWithHeading(pane, "警告・31");
      await expect(row.getByTestId("finding-destination")).toHaveText("コース A に替えて直す →");
      await row.click();
      await drawn(pane);
      const state = await mapState(pane);
      expect(state.course).toBe("A");
      expect(state.stage).toBe(2);
      expect(state.selection).toMatchObject({ kind: "control", id: "A-31" });
    } finally {
      await projects.close();
    }
  });

  test("AForkFindingOpensTheTreeAtThatFork", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "go-fork", forkedRelayCourses([["relay", "リレー", ["45", "47"]]]));
    try {
      await chooseCourse(pane, "relay");
      await enterStage(pane, OUTPUT_STAGE);
      await checkedState(pane);
      await openFindingsPage(pane);
      const rows = pane.locator('[data-testid=finding-row][data-target="fork"]');
      await expect(rows.first()).toBeVisible();
      for (const label of await rows.getByTestId("finding-destination").allTextContents()) expect(label).toBe("段階 2 で見る →");
      const row = rows.first();
      await row.click();
      await drawn(pane);
      const state = await mapState(pane);
      expect(state.stage).toBe(2);
      expect(state.page.name).toBe("forks");
      await expect(pane.locator("[data-testid^=tree-focused-]")).toHaveCount(1);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-findings-go-fork.png`) });
      await enterStage(pane, OUTPUT_STAGE);
      const after = await mapState(pane);
      expect(after.forks!.tree.filter((node) => node.kind === "box" && node.focused)).toEqual([]);
    } finally {
      await projects.close();
    }
  });

  test("ARelayClassFindingPicksThatClassInTheAssignmentPanel", async ({ playwright, browserName }) => {
    const project = relayWithTeams({ id: "omstr.course-checks", version: 2 });
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "go-relay-class", project);
    try {
      await chooseCourse(pane, "R");
      await enterStage(pane, 2);
      await checkedState(pane);
      await openFindingsPage(pane);
      const row = pane.locator('[data-testid=finding-row][data-target="relayClass"]').first();
      await expect(row.getByTestId("finding-destination")).toHaveText("割り当てを見る →");
      await row.click();
      await drawn(pane);
      const state = await mapState(pane);
      expect(state.stage).toBe(OUTPUT_STAGE);
      expect(state.course).toBe("R");
      expect(state.page.name).toBe("classes");
      await expect(pane.getByTestId("assignment-class")).toHaveValue("relay");
      await expect(pane.getByTestId("class-relay-Relay")).toBeVisible();
    } finally {
      await projects.close();
    }
  });

  test("AWhiteNoticeGoesToStage3AndSelectsTheHandEdit", async ({ playwright, browserName }) => {
    const sample = JSON.parse(readFileSync(sampleProjectPath("format-v9"), "utf8")) as { event: { courses: { id: string; mask?: { edits: { id: string; shape: unknown }[] } }[] } & Record<string, unknown>; formatVersion: number };
    const white = sample.event.courses.find((course) => course.id === "course-m")!.mask!.edits.find((edit) => edit.id === "edit-white")!;
    white.shape = { circle: { center: { x: 160, y: -125 }, radius: 60 } };
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "go-white", { ...sample, event: { ...sample.event, underlays: [], referenceUnderlayID: undefined } });
    try {
      await chooseCourse(pane, "course-b");
      await enterStage(pane, OUTPUT_STAGE);
      await checkedState(pane);
      await openFindingsPage(pane);
      const row = pane.locator('[data-testid=finding-row][data-target="maskEdit"]').first();
      await expect(row.getByTestId("finding-heading")).toHaveText(/^注意・白の手修正 \d+$/);
      await expect(row.getByTestId("finding-courses")).toHaveText("コース M で");
      await expect(row.getByTestId("finding-destination")).toHaveText("コース M に替えて直す →");
      await row.click();
      await drawn(pane);
      const state = await mapState(pane);
      expect(state.stage).toBe(3);
      expect(state.course).toBe("course-m");
      expect(state.page.name).toBe("white");
      const index = state.white!.edits.findIndex((edit) => edit.id === "edit-white");
      expect(state.white!.edits.filter((edit) => edit.selected).map((edit) => edit.id)).toEqual(["edit-white"]);
      await expect(pane.getByTestId(`mask-edit-${index + 1}`)).toHaveClass(/selected/);
      await expect(pane.getByTestId(`mask-edit-${index + 1}`)).toBeInViewport();
      const centre = (await mapView(pane)).centre;
      expect(centre.x).toBeCloseTo(160, 0);
      expect(centre.y).toBeCloseTo(-125, 0);
    } finally {
      await projects.close();
    }
  });
});
