import { expect, test, type Page } from "@playwright/test";
import { clickMap, committedProject, drawn, enterStage, launchWithProject, mapState, mapView, pageOf, syntheticEvent, type Point } from "./support/mapPage.ts";

const SWIFT_COURSE = syntheticEvent(
  "緯度経度の計画",
  [
    { id: "control-s", code: "S1", kind: "start", at: { x: 10, y: -10 } },
    { id: "control-31", code: "31", at: { x: 40, y: -20 } },
    { id: "control-32", code: "32", at: { x: 70, y: -20 } },
    { id: "control-f", code: "F1", kind: "finish", at: { x: 90, y: -60 } },
  ],
  [{ id: "course-a", name: "A", controls: ["control-s", "control-31", "control-32", "control-f"] }],
  { georeferencing: { mode: "automatic", manualPoints: [] } },
);

const PASTED: [Point, string][] = [
  [{ x: 10, y: -10 }, "35.000000, 139.000000"],
  [{ x: 90, y: -10 }, "35.000000，139.008773"],
  [{ x: 10, y: -70 }, "34.994600, 139.000000"],
];

const COORDINATE_REFUSAL = "緯度と経度を「35.6812, 139.7671」の形で入れてください";

async function openGeoreferencePage(pane: Page): Promise<void> {
  await enterStage(pane, 1);
  await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 50, y: -40 }, 6));
  await pane.getByTestId("page-menu").selectOption("georeference");
  await drawn(pane);
}

async function setCentre(pane: Page, centre: Point, pointsPerMm: number): Promise<void> {
  await pane.evaluate(([at, scale]) => window.omstrEditorTesting!.setViewport(at, scale), [centre, pointsPerMm] as const);
  await drawn(pane);
}

async function putOnWholePixels(pane: Page, point: Point): Promise<void> {
  for (let attempt = 0; attempt < 4; attempt++) {
    const view = await mapView(pane);
    const step = 1 / view.pointsPerMm;
    const before = await pageOf(pane, point);
    const off = { x: Math.round(before.x) - before.x, y: Math.round(before.y) - before.y };
    if (Math.abs(off.x) < 1e-6 && Math.abs(off.y) < 1e-6) return;
    await setCentre(pane, { x: view.centre.x + step, y: view.centre.y + step }, view.pointsPerMm);
    const after = await pageOf(pane, point);
    const pixelsPerStep = { x: after.x - before.x, y: after.y - before.y };
    await setCentre(pane, { x: view.centre.x + (off.x / pixelsPerStep.x) * step, y: view.centre.y + (off.y / pixelsPerStep.y) * step }, view.pointsPerMm);
  }
  const aligned = await pageOf(pane, point);
  expect(Math.abs(aligned.x - Math.round(aligned.x))).toBeLessThan(1e-6);
  expect(Math.abs(aligned.y - Math.round(aligned.y))).toBeLessThan(1e-6);
}

async function pointCount(pane: Page): Promise<number> {
  return (JSON.parse(await committedProject(pane)) as { event: { georeferencing: { manualPoints: unknown[] } } }).event.georeferencing.manualPoints.length;
}

async function mode(pane: Page): Promise<string> {
  return (JSON.parse(await committedProject(pane)) as { event: { georeferencing: { mode: string } } }).event.georeferencing.mode;
}

async function pending(pane: Page): Promise<[number, number] | null> {
  return (await mapState(pane)).georeference.pending;
}

async function addPoint(pane: Page, text: string): Promise<void> {
  await pane.getByTestId("georeference-coordinate").fill(text);
  await pane.getByTestId("georeference-coordinate").press("Enter");
  await drawn(pane);
}

async function press(pane: Page, key: string): Promise<void> {
  await pane.getByTestId("map-canvas").focus();
  await pane.keyboard.press(key);
  await drawn(pane);
}

test.describe("緯度経度のページ", () => {
  test("RegistersLatitudeAndLongitudeByClickingAndPasting", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "georeference-points", SWIFT_COURSE);
    try {
      await openGeoreferencePage(pane);
      await pane.getByTestId("georeference-manual").click();
      await drawn(pane);
      expect(await mode(pane)).toBe("manual");
      await expect(pane.getByTestId("georeference-manual")).toHaveAttribute("aria-pressed", "true");
      expect((await mapState(pane)).georeference.placing).toBe(false);
      await expect(pane.getByTestId("georeference-coordinate")).toHaveCount(0);

      await pane.getByTestId("georeference-add").click();
      await drawn(pane);
      await expect(pane.getByTestId("georeference-pending")).toHaveText("地図で点を置いてください");
      await expect(pane.getByTestId("georeference-add-point")).toBeDisabled();

      for (const [point, text] of PASTED) {
        await putOnWholePixels(pane, point);
        await clickMap(pane, point);
        const placed = await pending(pane);
        expect(placed).not.toBeNull();
        expect(Math.hypot(placed![0] - point.x, placed![1] - point.y)).toBeLessThanOrEqual(1e-6);
        await expect(pane.getByTestId("georeference-pending")).toHaveText("地図で置いた点");
        await addPoint(pane, text);
        expect(await pending(pane)).toBeNull();
      }
      expect(await pointCount(pane)).toBe(3);
      await expect(pane.getByTestId("georeference-coordinate-2")).toHaveText("35.000000, 139.008773");
      for (const index of [1, 2, 3]) await expect(pane.getByTestId(`georeference-residual-${index}`)).toHaveText(/^残差 \d+\.\d m$/);
      const status = (await pane.getByTestId("georeference-status").textContent())!;
      expect(status).toContain("3 点で合わせています。残差 RMS");
      const rms = Number(/残差 RMS ([\d.]+) m/.exec(status)![1]);
      expect(rms).toBeGreaterThan(0);
      expect(rms).toBeLessThan(10);
      const [latitude, longitude] = await pane.evaluate(() => window.omstrEditorTesting!.geographicPosition("S1"));
      expect(Math.abs(latitude - 35.0)).toBeLessThanOrEqual(0.00005);
      expect(Math.abs(longitude - 139.0)).toBeLessThanOrEqual(0.00005);

      await clickMap(pane, { x: 50, y: -50 });
      await addPoint(pane, "not a coordinate");
      await expect(pane.getByTestId("page-message")).toContainText(COORDINATE_REFUSAL);
      await expect(pane.getByTestId("georeference-coordinate")).toHaveValue("not a coordinate");
      expect(await pointCount(pane)).toBe(3);

      await press(pane, "ControlOrMeta+z");
      expect(await pointCount(pane)).toBe(2);
      await press(pane, "ControlOrMeta+Shift+z");
      expect(await pointCount(pane)).toBe(3);
      await pane.getByTestId("georeference-automatic").click();
      await drawn(pane);
      expect(await mode(pane)).toBe("automatic");
      await press(pane, "ControlOrMeta+z");
      expect(await mode(pane)).toBe("manual");
    } finally {
      await projects.close();
    }
  });

  test("GeoreferencePageShowsTheLatitudeAndLongitude", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "georeference-remove", SWIFT_COURSE);
    try {
      await openGeoreferencePage(pane);
      await expect(pane.getByTestId("georeference-status")).toHaveText(/手動の位置合わせ/);
      await pane.getByTestId("georeference-manual").click();
      await drawn(pane);
      await expect(pane.getByTestId("georeference-status")).toHaveText("手動の位置合わせには 2 点以上が要ります（いま 0 点）");
      await pane.getByTestId("georeference-add").click();
      await drawn(pane);
      await pane.getByTestId("georeference-coordinate").fill("35.0, 139.0");
      await pane.getByTestId("georeference-coordinate").press("Enter");
      await drawn(pane);
      expect(await pointCount(pane)).toBe(0);
      for (const [point, text] of PASTED.slice(0, 2)) {
        await clickMap(pane, point);
        await addPoint(pane, text);
      }
      await expect(pane.getByTestId("georeference-status")).toHaveText("2 点で合わせています。3 点以上で残差を出します");
      await expect(pane.getByTestId("georeference-residual-1")).toHaveText("");
      await pane.getByTestId("georeference-menu-1").click();
      await pane.getByTestId("georeference-remove-1").click();
      await drawn(pane);
      expect(await pointCount(pane)).toBe(1);
      await expect(pane.getByTestId("georeference-coordinate-1")).toHaveText("35.000000, 139.008773");
      expect((await mapState(pane)).undo.name).toBe("位置合わせの点を消す");
    } finally {
      await projects.close();
    }
  });
});
