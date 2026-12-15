import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { screensDir } from "./support/environment.ts";
import { drawn, launchWithProject, syntheticEvent, type ControlSpec, type Point } from "./support/mapPage.ts";
import { checkedState, chooseCourse } from "./support/findingsScenes.ts";

const CONTROLS: ControlSpec[] = [
  { id: "control-s1", code: "S1", kind: "start", at: { x: 0, y: 0 } },
  { id: "control-31", code: "31", at: { x: 40, y: 0 } },
  { id: "control-f1", code: "F1", kind: "finish", at: { x: 80, y: 0 } },
  { id: "control-f2", code: "F2", kind: "finish", at: { x: 20, y: 30 } },
];

const BOUNDARY = { angleDegrees: 0, id: "special-708", points: [{ x: 60, y: -20 }, { x: 60, y: 20 }], symbol: "outOfBoundsBoundary" };

function markerEvent() {
  return syntheticEvent(
    "Markers",
    CONTROLS,
    [
      { id: "course-a", name: "A", controls: ["control-s1", "control-31", "control-f1"] },
      { id: "course-b", name: "B", controls: ["control-s1", "control-31", "control-f2"] },
    ],
    { specialSymbols: [BOUNDARY] },
  );
}

async function markers(pane: Page): Promise<Point[]> {
  await drawn(pane);
  return pane.evaluate(() => window.omstrEditorTesting!.overlayAnchors("finding"));
}

async function ruleIds(pane: Page): Promise<string[]> {
  const report = await pane.evaluate(() => window.omstrEditorTesting!.report());
  return [...new Set((report?.lists.every_course ?? []).flatMap((merged) => merged.findings.map((finding) => finding.rule_id)))].sort();
}

test.describe("地図の所見の印", () => {
  test("MarksTheMapOnlyWhereALegMeetsAFeature", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "finding-markers", markerEvent());
    try {
      await chooseCourse(pane, "course-a");
      await checkedState(pane);
      expect(await ruleIds(pane)).toEqual(expect.arrayContaining(["forbidden-crossing", "missing-description"]));
      await expect.poll(async () => (await markers(pane)).length).toBe(1);
      const [marker] = await markers(pane);
      expect(Math.abs(marker.x - 60)).toBeLessThan(0.5);
      expect(Math.abs(marker.y)).toBeLessThan(0.5);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-finding-markers.png`) });

      await chooseCourse(pane, "course-b");
      await expect.poll(async () => (await markers(pane)).length).toBe(0);
      await chooseCourse(pane, null);
      await expect.poll(async () => (await markers(pane)).length).toBe(0);
      await chooseCourse(pane, "course-a");
      await expect.poll(async () => (await markers(pane)).length).toBe(1);
    } finally {
      await projects.close();
    }
  });
});
