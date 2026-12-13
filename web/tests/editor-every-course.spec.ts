import { readFileSync } from "node:fs";
import { expect, test, type Page } from "@playwright/test";
import { launchProjects, listItems, sampleProjectPath, samplePhoto } from "./support/projects.ts";
import { resolve } from "node:path";
import { repositoryRoot } from "./support/environment.ts";
import { canvasBox, chooseSlot, clickMap, committedProject, COURSE_CONTROLS, drawn, enterStage, importProject, launchWithProject, mapState, mapView, openInEditor, screenOf, syntheticEvent, TWO_COURSES, type CheckReport, type Point } from "./support/mapPage.ts";

const SAMPLE = JSON.parse(readFileSync(sampleProjectPath("format-v9"), "utf8")) as { event: { underlays: { id: string }[]; georeferencing: unknown } };
const PHOTO = SAMPLE.event.underlays.find((underlay) => underlay.id === "underlay-photo")!;

type SwiftFinding = { message: string; location: Point };
type SwiftScene = { name: string; event: { event: Record<string, unknown>; formatVersion: number }; features: { toReference: { tx: number; ty: number } }[]; courses: { findings: SwiftFinding[] }[] };
type ReportRow = { text: string; destination: { location: [number, number] | null } };
type Transform = { a: number; b: number; c: number; d: number; tx: number; ty: number };

const SHIFTED_MAP = (JSON.parse(readFileSync(resolve(repositoryRoot, "fixtures/rules/findings.json"), "utf8")) as { scenes: SwiftScene[] }).scenes.find((scene) => scene.name === "crossing/shifted-map")!;
const CROSSING_MAP = resolve(repositoryRoot, "fixtures/rules/crossing-map.ocd");
const LOCATION_TOLERANCE_MM = 0.2;

async function rows(page: Page): Promise<ReportRow[] | null> {
  return page.evaluate(() => (window.omstrEditorTesting!.report() as unknown as { rows: ReportRow[] } | null)?.rows ?? null);
}

function matchesSwift(found: ReportRow[] | null): boolean {
  if (!found) return false;
  const swift = SHIFTED_MAP.courses.flatMap((course) => course.findings);
  if (found.length !== swift.length) return false;
  return swift.every((finding) =>
    found.some((row) => row.text === finding.message && row.destination.location !== null && Math.hypot(row.destination.location[0] - finding.location.x, row.destination.location[1] - finding.location.y) <= LOCATION_TOLERANCE_MM),
  );
}

async function addUnderlay(page: Page, path: string): Promise<void> {
  const before = (await mapState(page)).underlays.length;
  await page.getByTestId("underlay-file").setInputFiles({ name: path.split("/").pop()!, mimeType: "application/octet-stream", buffer: readFileSync(path) });
  await expect.poll(async () => (await mapState(page)).underlays.length).toBe(before + 1);
  await expect.poll(async () => (await mapState(page)).underlays.at(-1)!.status.kind).toBe("loaded");
  await drawn(page);
}

async function clickAt(page: Page, map: Point): Promise<void> {
  await page.evaluate((centre) => window.omstrEditorTesting!.setViewport({ x: centre.x + 3, y: centre.y - 2 }, 6), map);
  await drawn(page);
  const view = await mapView(page);
  const box = await canvasBox(page);
  const screen = screenOf(view, map);
  await page.mouse.click(box.left + screen.x, box.top + screen.y);
  await drawn(page);
}

function toUnderlay(t: Transform, p: Point): Point {
  const determinant = t.a * t.d - t.b * t.c;
  const x = p.x - t.tx;
  const y = p.y - t.ty;
  return { x: (t.d * x - t.c * y) / determinant, y: (-t.b * x + t.a * y) / determinant };
}

async function report(page: Page): Promise<CheckReport | null> {
  return page.evaluate(() => window.omstrEditorTesting!.report());
}

async function checked(page: Page): Promise<CheckReport> {
  await expect.poll(() => report(page)).not.toBeNull();
  return (await report(page))!;
}

async function badges(page: Page): Promise<Record<number, string>> {
  const shown: Record<number, string> = {};
  for (const stage of [1, 2, 3, 4, 5]) {
    const badge = page.getByTestId(`stage-badge-${stage}`);
    if ((await badge.count()) > 0) shown[stage] = (await badge.textContent()) ?? "";
  }
  return shown;
}

async function placeControl(page: Page, at: { x: number; y: number }): Promise<void> {
  await clickMap(page, at);
  await drawn(page);
}

test.describe("全コースの検査", () => {
  test("TheRailCountsWarningsOfEveryCourseOnceAndTicksFinishedStages", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-check-counts");
    try {
      const shown = await checked(pane);
      expect(shown.findings).toBe(2);
      expect(shown.stages.map((stage) => [stage.number, stage.warnings, stage.complete])).toEqual([
        [1, 0, false],
        [2, 2, false],
        [3, 0, null],
        [4, 0, true],
      ]);
      expect(await badges(pane)).toEqual({ 2: "2", 4: "✓" });
    } finally {
      await projects.close();
    }
  });

  test("TheMapStageIsTickedOnlyWithAGeoreferencedReferenceUnderlay", async ({ playwright, browserName }) => {
    const projects = await launchProjects(playwright, browserName, "map-check-georeference");
    const page = projects.page;
    const photo = { "underlay-photo": readFileSync(samplePhoto) };
    try {
      await importProject(page, "plain", syntheticEvent("Plain", COURSE_CONTROLS, TWO_COURSES));
      await importProject(page, "unplaced", syntheticEvent("Unplaced", COURSE_CONTROLS, TWO_COURSES, { underlays: [PHOTO], referenceUnderlayID: "underlay-photo", georeferencing: { manualPoints: [], mode: "manual" } }), photo);
      await importProject(page, "placed", syntheticEvent("Placed", COURSE_CONTROLS, TWO_COURSES, { underlays: [PHOTO], referenceUnderlayID: "underlay-photo", georeferencing: SAMPLE.event.georeferencing }), photo);
      const expected: Record<string, Record<number, string>> = { plain: { 2: "2", 4: "✓" }, unplaced: { 2: "2", 4: "✓" }, placed: { 1: "✓", 2: "2", 4: "✓" } };
      for (const [name, shown] of Object.entries(expected)) {
        const names = await listItems(page).evaluateAll((items) => items.map((item) => item.textContent ?? ""));
        await openInEditor(page, names.findIndex((text) => text.includes(name)));
        await checked(page);
        expect(await badges(page), name).toEqual(shown);
        await page.getByTestId("back-to-list").click();
        await page.waitForURL(/\/projects/);
        await expect(page.locator("body")).toHaveAttribute("data-ready", "true");
      }
    } finally {
      await projects.close();
    }
  });

  test("AnEditReplacesTheCountWithTheEditedEvent", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-check-stale");
    try {
      await checked(pane);
      await enterStage(pane, 2);
      await chooseSlot(pane, "control");
      await pane.evaluate(() => window.omstrEditorTesting!.holdNextCheck({ inWorkerMs: 0, beforeShowingMs: 2500 }));
      await placeControl(pane, { x: 60, y: -35 });
      await placeControl(pane, { x: 20, y: -40 });
      await expect.poll(async () => (await report(pane))?.stages[1].warnings).toBe(4);
      await pane.waitForTimeout(3000);
      expect((await report(pane))!.stages[1].warnings).toBe(4);
      expect(await badges(pane)).toEqual({ 2: "4", 4: "✓" });
    } finally {
      await projects.close();
    }
  });

  test("WhileCheckingNoCountIsShown", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-check-pending");
    try {
      await checked(pane);
      await enterStage(pane, 2);
      await chooseSlot(pane, "control");
      await pane.evaluate(() => window.omstrEditorTesting!.holdNextCheck({ inWorkerMs: 3000, beforeShowingMs: 0 }));
      await placeControl(pane, { x: 60, y: -35 });
      expect(await report(pane)).toBeNull();
      expect(await badges(pane)).toEqual({});
      await expect(pane.getByTestId("outline").locator("[data-checked=false]")).toHaveCount(4);
      expect((await checked(pane)).stages[1].warnings).toBe(3);
    } finally {
      await projects.close();
    }
  });

  test("ClosingTheDocumentStopsItsCheckOfEveryCourse", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-check-leave");
    try {
      await checked(pane);
      await enterStage(pane, 2);
      await chooseSlot(pane, "control");
      await pane.evaluate(() => window.omstrEditorTesting!.holdNextCheck({ inWorkerMs: 10000, beforeShowingMs: 0 }));
      await placeControl(pane, { x: 60, y: -35 });
      expect(await pane.evaluate(() => window.omstrEditorTesting!.liveWorkers())).toBe(1);
      await pane.getByTestId("back-to-list").click();
      await pane.waitForURL(/\/projects/);
      expect(await pane.evaluate(() => sessionStorage.getItem("omstr-editor-left-with-workers"))).toBe("0");
    } finally {
      await projects.close();
    }
  });

  test("TheCheckMeasuresWithTheJapaneseFonts", async ({ playwright, browserName }) => {
    const sheet = { drawsCutLines: false, drawsTitle: true, id: "sheet-title", name: "題", paper: { orientation: "landscape", size: "a4" }, titlePosition: { x: 200, y: 20 }, windows: [{ course: "course-a", id: "window-a", paperCenter: { x: 90, y: 105 }, rotationDegrees: 0, shape: "circle" }] };
    const courses = [{ ...TWO_COURSES[0], name: "日本語のとても長いコースの名前は紙の右の端から外へはみ出す" }, TWO_COURSES[1]];
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-check-title", syntheticEvent("Title", COURSE_CONTROLS, courses, { sheets: [sheet] }));
    try {
      const shown = await checked(pane);
      expect({ findings: shown.findings, sheetNotices: shown.sheetNotices }).toEqual({ findings: 2, sheetNotices: 1 });
    } finally {
      await projects.close();
    }
  });
  test("TheCheckCountsUnderlayFeaturesAfterRegistration", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-check-features", { ...SHIFTED_MAP.event, event: { ...SHIFTED_MAP.event.event, name: "map-check-features" } });
    try {
      expect((await checked(pane)).findings).toBe(0);
      await addUnderlay(pane, samplePhoto);
      await addUnderlay(pane, CROSSING_MAP);
      const placed = (JSON.parse(await committedProject(pane)) as { event: { underlays: { toReference: Transform }[] } }).event.underlays[1].toReference;
      await expect.poll(async () => (await report(pane))?.findings ?? -1).toBeGreaterThan(-1);
      expect(matchesSwift(await rows(pane))).toBe(false);
      const shift = SHIFTED_MAP.features[0].toReference;
      for (const at of [{ x: -20, y: 10 }, { x: 15, y: -12 }]) {
        await clickAt(pane, at);
        const underlay = toUnderlay(placed, at);
        await clickAt(pane, { x: underlay.x + shift.tx, y: underlay.y + shift.ty });
      }
      await pane.getByTestId("registration-apply").click();
      await expect.poll(async () => matchesSwift(await rows(pane)), { timeout: 15_000 }).toBe(true);
    } finally {
      await projects.close();
    }
  });
});
