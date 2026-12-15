import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { committedProject, controlPosition, drawn, dragMap, enterStage, mapState, mapView } from "./support/mapPage.ts";
import { launchOcad, OCAD_UNDERLAY, ocadProject, openPage, savedCourses, type OcadEvent } from "./support/mapSymbolsPage.ts";
import { screensDir } from "./support/environment.ts";

const CONTROL_31 = { x: 41.5, y: -20 };
const CONTROL_36 = { x: 80, y: -71.5 };
const BETWEEN = { x: 60, y: -55 };
const CIRCLES = [`underlay-${OCAD_UNDERLAY}-below-circles`, `underlay-${OCAD_UNDERLAY}-above-circles`];

function windowedA(event: OcadEvent): void {
  const course = event.courses.find((candidate) => candidate.name === "A")!;
  const mask = course.mask as { sections: { style: string }[] };
  for (const section of mask.sections) section.style = "window";
  course.symbolHiding = [{ underlay: OCAD_UNDERLAY, hiddenEverywhere: ["403.0"], hiddenInWhite: [] }];
}

async function layers(pane: Page) {
  await drawn(pane);
  await expect.poll(() => pane.evaluate(() => window.omstrEditorTesting!.buildingHiddenSymbols())).toBe(false);
  await drawn(pane);
  return pane.evaluate(() => window.omstrEditorTesting!.layers());
}

async function layerIds(pane: Page): Promise<string[]> {
  return (await layers(pane)).map((layer) => layer.id);
}

async function isYellow(pane: Page, point: { x: number; y: number }): Promise<boolean> {
  await layers(pane);
  const [r, g, b] = await pane.evaluate((at) => window.omstrEditorTesting!.mapPixel(at), point);
  return r >= 235 && g > 140 && b < g - 30;
}

async function setCircles(pane: Page, on: boolean): Promise<void> {
  await openPage(pane, "mapSymbols");
  const check = pane.getByTestId("whole-map-in-circles");
  if (on) await check.check();
  else await check.uncheck();
  await drawn(pane);
}

async function launchCircles(playwright: Parameters<typeof launchOcad>[0], browserName: string, label: string, edit: (event: OcadEvent) => void = () => {}) {
  const launched = await launchOcad(
    playwright,
    browserName,
    label,
    ocadProject((event) => {
      windowedA(event);
      edit(event);
    }),
  );
  await enterStage(launched.pane, 3);
  await launched.pane.getByTestId("course-picker").selectOption({ label: "A" });
  await drawn(launched.pane);
  return launched;
}

test.describe("円の中の地図", () => {
  test("TheCanvasShowsTheHiddenSymbolsInsideTheCirclesOnlyWhileTheSettingIsOn", async ({ playwright, browserName }) => {
    const { window, pane } = await launchCircles(playwright, browserName, "circles-canvas");
    try {
      expect(await layerIds(pane)).not.toContain(CIRCLES[0]);
      expect(await isYellow(pane, CONTROL_31)).toBe(false);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-circles-off.png`) });

      await setCircles(pane, true);
      const shown = await layers(pane);
      expect(shown.map((layer) => layer.id)).toEqual(expect.arrayContaining(CIRCLES));
      expect(shown.filter((layer) => CIRCLES.includes(layer.id)).map((layer) => layer.whitening)).toEqual(["outsideWhite", "outsideWhite"]);
      expect(await isYellow(pane, CONTROL_31)).toBe(true);
      expect(await isYellow(pane, CONTROL_36)).toBe(true);
      expect(await isYellow(pane, BETWEEN)).toBe(false);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-circles-on.png`) });

      await setCircles(pane, false);
      expect(await layerIds(pane)).not.toContain(CIRCLES[0]);
      expect(await isYellow(pane, CONTROL_31)).toBe(false);
    } finally {
      await window.close();
    }
  });

  test("TheCheckOnTheSymbolsPageTurnsItOnAndOneUndoTurnsItOff", async ({ playwright, browserName }) => {
    const { window, pane } = await launchCircles(playwright, browserName, "circles-check");
    try {
      await openPage(pane, "mapSymbols");
      await expect(pane.getByTestId("whole-map-in-circles-note")).toBeVisible();
      await pane.getByTestId("whole-map-in-circles").check();
      await drawn(pane);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-map-symbols-circles.png`) });
      expect((await savedCourses(pane)).find((course) => course.name === "A")?.drawsWholeMapInCircles).toBe(true);
      await pane.getByTestId("undo").click();
      await drawn(pane);
      const a = (await savedCourses(pane)).find((course) => course.name === "A")!;
      expect(a.drawsWholeMapInCircles).toBe(false);
      expect(a.symbolHiding?.[0]?.hiddenEverywhere).toEqual(["403.0"]);
    } finally {
      await window.close();
    }
  });

  test("CopyingTheHidingToAnotherCourseCopiesTheSetting", async ({ playwright, browserName }) => {
    const { window, pane } = await launchCircles(playwright, browserName, "circles-copy");
    try {
      await setCircles(pane, true);
      await pane.getByTestId("symbol-hiding-menu").click();
      await pane.getByTestId("symbol-hiding-copy").click();
      await pane.getByTestId("copy-target-RB").check();
      await pane.getByTestId("copy-hiding-confirm").click();
      await drawn(pane);
      const courses = await savedCourses(pane);
      const rb = courses.find((course) => course.name === "RB")!;
      expect(rb.drawsWholeMapInCircles).toBe(true);
      expect(rb.symbolHiding?.find((hiding) => hiding.underlay === OCAD_UNDERLAY)?.hiddenEverywhere).toEqual(["403.0"]);
      expect(courses.find((course) => course.name === "RA")!.drawsWholeMapInCircles).toBe(false);
    } finally {
      await window.close();
    }
  });

  test("TheCirclesLayerFollowsTheCourseAndTheStage", async ({ playwright, browserName }) => {
    const { window, pane } = await launchCircles(playwright, browserName, "circles-stages", (event) => {
      event.courses.find((course) => course.name === "RB")!.symbolHiding = [{ underlay: OCAD_UNDERLAY, hiddenEverywhere: ["403.0"], hiddenInWhite: [] }];
    });
    try {
      await setCircles(pane, true);
      for (const stage of [2, 4]) {
        await enterStage(pane, stage);
        expect(await layerIds(pane), `段階 ${stage}`).toEqual(expect.arrayContaining(CIRCLES));
      }
      await enterStage(pane, 1);
      expect(await layerIds(pane)).not.toContain(CIRCLES[0]);
      await enterStage(pane, 3);
      expect(await layerIds(pane)).toEqual(expect.arrayContaining(CIRCLES));
      await pane.getByTestId("hidden-symbols-badge").click();
      expect(await layerIds(pane)).not.toContain(CIRCLES[0]);
      await pane.getByTestId("hidden-symbols-badge").click();
      expect(await layerIds(pane)).toEqual(expect.arrayContaining(CIRCLES));

      await pane.getByTestId("course-picker").selectOption({ label: "RB" });
      await drawn(pane);
      expect((await mapState(pane)).course).toBe("RB");
      expect((await layerIds(pane)).filter((id) => id.endsWith("-circles"))).toEqual([]);

      await pane.getByTestId("course-picker").selectOption({ label: "A" });
      await drawn(pane);
      expect(await layerIds(pane)).toEqual(expect.arrayContaining(CIRCLES));
    } finally {
      await window.close();
    }
  });

  test("TheCirclesLayersSitBelowAndAbovePurpleUnderlaysAndKeepNorthLinesHidden", async ({ playwright, browserName }) => {
    const { window, pane } = await launchCircles(playwright, browserName, "circles-purple", (event) => {
      event.courses.find((course) => course.name === "A")!.omitsNorthLines = true;
    });
    try {
      await setCircles(pane, true);
      const shown = await layers(pane);
      const byId = new Map(shown.map((layer) => [layer.id, layer]));
      for (const side of ["below", "above"]) {
        const circles = byId.get(`underlay-${OCAD_UNDERLAY}-${side}-circles`)!;
        const underlay = byId.get(`underlay-${OCAD_UNDERLAY}-${side}`)!;
        expect(circles, side).toBeDefined();
        expect(circles.positions, side).toEqual(underlay.positions);
        expect(circles.whitening, side).toBe("outsideWhite");
        expect(circles.clips, side).toBe(true);
        expect(circles.scene, side).toContain(":insideCircles:");
        const codes = circles.scene!.split(":").at(-1)!.split(",");
        expect(codes, side).toEqual(expect.arrayContaining(["601.0", "601.1"]));
        expect(codes, side).not.toContain("403.0");
      }
      const ids = shown.map((layer) => layer.id);
      expect(ids.indexOf(`underlay-${OCAD_UNDERLAY}-below-circles`)).toBe(ids.indexOf(`underlay-${OCAD_UNDERLAY}-below`) + 1);
      expect(ids.indexOf(`underlay-${OCAD_UNDERLAY}-above-circles`)).toBe(ids.indexOf(`underlay-${OCAD_UNDERLAY}-above`) + 1);
    } finally {
      await window.close();
    }
  });

  test("TheCirclesLayerIsRedrawnWhenAControlMoves", async ({ playwright, browserName }) => {
    const { window, pane } = await launchCircles(playwright, browserName, "circles-move", (event) => {
      const mask = event.courses.find((candidate) => candidate.name === "A")!.mask as { whiteOpacityPercent: number; edits: unknown[] };
      mask.whiteOpacityPercent = 50;
      mask.edits = [{ id: "white-on-36", operation: "addWhite", isEnabled: true, shape: { circle: { center: { x: 80, y: -70 }, radius: 4 } } }];
    });
    try {
      await setCircles(pane, true);
      expect(await isYellow(pane, CONTROL_31)).toBe(true);
      expect(await isYellow(pane, CONTROL_36)).toBe(false);

      const before = (await layers(pane)).find((layer) => layer.id === CIRCLES[0])!.generation;
      await enterStage(pane, 2);
      await dragMap(pane, { x: 40, y: -20 }, { x: 46, y: -14 });
      await drawn(pane);
      const moved = controlPosition(await committedProject(pane), "31");
      const onePixel = 1 / (await mapView(pane)).pointsPerMm;
      expect(Math.abs(moved.x - 46)).toBeLessThanOrEqual(onePixel);
      expect(Math.abs(moved.y + 14)).toBeLessThanOrEqual(onePixel);
      const after = (await layers(pane)).find((layer) => layer.id === CIRCLES[0])!.generation;
      expect(after).toBeGreaterThan(before);
      expect(await isYellow(pane, { x: 47.5, y: -14 })).toBe(true);
      expect(await isYellow(pane, CONTROL_31)).toBe(false);
    } finally {
      await window.close();
    }
  });
});
