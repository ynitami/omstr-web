import { readFileSync } from "node:fs";
import { expect, type BrowserType, type Page } from "@playwright/test";
import { expectImported, importArchive, launchProjects, listItems, storedProjectJson, type ProjectsWindow } from "./projects.ts";
import { editorUrl, projectIdFromLocation } from "../../src/routes.ts";
import { manifestOf, storedZip } from "./zipFiles.ts";
import { sampleProjectPath } from "./projects.ts";

export type Point = { x: number; y: number };
export type CheckFinding = { rule_id: string; severity: string; course: string; location: Point; message: string };
export type CheckLists = { every_course: { findings: CheckFinding[] }[]; mask_notices: unknown[]; sheet_notices: unknown[]; split_notices: unknown[]; paper_notices: unknown[] };
export type CheckReport = { lists: CheckLists; stages: { number: number; warnings: number; complete: boolean | null }[] };
export type View = { centre: Point; pointsPerMm: number; cssWidth: number; cssHeight: number };
export type CanvasBox = { left: number; top: number; width: number; height: number; backingWidth: number; backingHeight: number };

type SampleEvent = Record<string, unknown>;

export type ControlSpec = { id: string; code: string; kind?: "start" | "control" | "finish"; at: Point };
export type CourseSpec = { id: string; name: string; controls: string[] };

export function syntheticEvent(name: string, controls: ControlSpec[], courses: CourseSpec[], extra: SampleEvent = {}): SampleEvent {
  const sample = JSON.parse(readFileSync(sampleProjectPath("format-v9"), "utf8")) as { event: SampleEvent; formatVersion: number };
  const event: SampleEvent = {
    ...sample.event,
    name,
    controls: controls.map((control) => ({ code: control.code, description: {}, id: control.id, kind: control.kind ?? "control", position: control.at, similarFeature: false })),
    courses: courses.map((course) => ({
      elements: course.controls.map((control, index) => ({ control: { circleGaps: [], controlID: control, id: `${course.id}-${index}` } })),
      id: course.id,
      kind: "individual",
      legs: [],
      name: course.name,
      omitsNorthLines: false,
      printScale: 10000,
      symbolHiding: [],
    })),
    underlays: [],
    forks: [],
    sheets: [],
    specialSymbols: [],
    classes: [],
    teams: [],
    competitors: [],
    assignments: { competitors: [], teamLegs: [] },
    custom: { colors: [], objects: [], symbols: [] },
    ...extra,
  };
  if (!("referenceUnderlayID" in extra)) delete event.referenceUnderlayID;
  return { event, formatVersion: sample.formatVersion };
}

export const COURSE_CONTROLS: ControlSpec[] = [
  { id: "control-s", code: "S1", kind: "start", at: { x: 0, y: 0 } },
  { id: "control-31", code: "31", at: { x: 40, y: -10 } },
  { id: "control-32", code: "32", at: { x: 80, y: 0 } },
  { id: "control-f", code: "F1", kind: "finish", at: { x: 100, y: -30 } },
];

export const TWO_COURSES: CourseSpec[] = [
  { id: "course-a", name: "A", controls: ["control-s", "control-31", "control-32", "control-f"] },
  { id: "course-b", name: "B", controls: ["control-s", "control-32", "control-f"] },
];

export function courseProject(name = "合成の計画"): SampleEvent {
  return syntheticEvent(name, COURSE_CONTROLS, TWO_COURSES);
}

export function forkedRelayEvent() {
  const kinds: [string, string][] = [["S1", "start"], ["31", "control"], ["32", "control"], ["33", "control"], ["F1", "finish"]];
  const controls = kinds.map(([code, kind], index) => ({ id: code, code, kind: kind as "start" | "control" | "finish", at: { x: 20 * index, y: -10 * (index % 2) } }));
  const placed = (id: string, tag: string) => ({ control: { circleGaps: [], controlID: id, id: `${id}-${tag}` } });
  const project = syntheticEvent("Relay", controls, [], {
    forks: [{ id: "fork", branches: [{ id: "left", elements: [placed("31", "left")] }, { id: "right", elements: [placed("32", "right")] }] }],
    classes: [{ id: "relay", name: "Relay", relayLegs: [{ courseID: "R" }, { courseID: "R" }] }],
  });
  const event = project.event as Record<string, unknown>;
  event.courses = [{
    elements: [placed("S1", "start"), { fork: "fork" }, placed("33", "after"), placed("F1", "finish")],
    id: "R",
    kind: "relayLeg",
    legs: [],
    name: "R",
    omitsNorthLines: false,
    printScale: 10000,
    symbolHiding: [],
  }];
  return project;
}

export function controlPosition(projectJson: string, id: string): Point {
  const controls = (JSON.parse(projectJson) as { event: { controls: { id: string; position: Point }[] } }).event.controls;
  return controls.find((control) => control.id === id)!.position;
}

export function controlIds(projectJson: string): string[] {
  return (JSON.parse(projectJson) as { event: { controls: { id: string }[] } }).event.controls.map((control) => control.id);
}

export function photoUnderlay(id: string) {
  return {
    correspondences: [],
    display: { dimPercent: 0, grayscale: false },
    id,
    kind: "image",
    northLineSymbols: { automatic: {} },
    pixelsPerMillimetre: 11.811023622047244,
    purpleBlend: "multiply",
    relativePath: `${id}.jpg`,
    toReference: { a: 1, b: 0, c: 0, d: 1, tx: -20, ty: 20 },
  };
}

export function projectWithSheets(): SampleEvent {
  const sample = JSON.parse(readFileSync(sampleProjectPath("format-v9"), "utf8")) as { event: { sheets: unknown[] } };
  return syntheticEvent("紙のある計画", COURSE_CONTROLS, TWO_COURSES, { sheets: sample.event.sheets });
}

export function archiveOf(project: SampleEvent, maps: Record<string, Uint8Array> = {}): Buffer {
  const entries: [string, Uint8Array | string][] = [["project.json", JSON.stringify(project)]];
  const names: Record<string, string> = {};
  for (const [id, bytes] of Object.entries(maps)) {
    names[id] = `maps/${id}${id.includes("photo") ? ".jpg" : ".ocd"}`;
    entries.push([names[id], bytes]);
  }
  entries.push(["manifest.json", manifestOf(names)]);
  return storedZip(entries);
}

export async function importProject(page: Page, fileName: string, project: SampleEvent, maps: Record<string, Uint8Array> = {}): Promise<void> {
  await importArchive(page, { name: `${fileName}.zip`, buffer: archiveOf(project, maps) });
  await expectImported(page);
}

export async function launchWithProject(playwright: { webkit: BrowserType; chromium: BrowserType; firefox: BrowserType }, browserName: string, label: string, project: SampleEvent = courseProject()): Promise<{ window: ProjectsWindow; pane: Page }> {
  const window = await launchProjects(playwright, browserName, label);
  await importProject(window.page, label, project);
  const pane = await openInEditor(window.page, 0);
  return { window, pane };
}

export async function openInEditor(page: Page, index: number): Promise<Page> {
  await listItems(page).nth(index).getByTestId("edit-project").click();
  await page.waitForURL(/\/editor/);
  await waitEditorReady(page);
  return page;
}

export async function waitEditorReady(page: Page): Promise<void> {
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true");
  await drawn(page);
}

export type PaperPictureKey = { document: number; sheet: string; pixelsPerMillimetre: number; underlays: [string, number][] };
export type PaperPictureRecord = { key: PaperPictureKey; builtMs: number; timings: { pdfMs: number; rasterMs: number }; wasmMemoryBytes: number; width: number; height: number };

export async function drawn(page: Page): Promise<number> {
  return page.evaluate(() => window.omstrEditorTesting!.drawn());
}

export async function closeCard(page: Page): Promise<void> {
  const card = page.getByTestId("map-card");
  if (!(await card.isVisible())) return;
  await card.getByTestId("card-close").click();
  await drawn(page);
}

export async function moveCardOffTheMap(page: Page): Promise<void> {
  const card = page.getByTestId("map-card");
  if (!(await card.isVisible())) return;
  const header = (await card.getByTestId("card-title").boundingBox())!;
  const grip = { x: header.x + 10, y: header.y + header.height / 2 };
  await page.mouse.move(grip.x, grip.y);
  await page.mouse.down();
  await page.mouse.move(grip.x, page.viewportSize()!.height - 2, { steps: 4 });
  await page.mouse.up();
  await drawn(page);
}

export async function mapState(page: Page) {
  return page.evaluate(() => window.omstrEditorTesting!.state());
}

export async function mapView(page: Page): Promise<View> {
  return page.evaluate(() => window.omstrEditorTesting!.view());
}

export async function canvasBox(page: Page): Promise<CanvasBox> {
  return page.evaluate(() => window.omstrEditorTesting!.canvasBox());
}

export async function committedProject(page: Page): Promise<string> {
  return page.evaluate(() => window.omstrEditorTesting!.committedProject());
}

export function screenOf(view: View, point: Point): Point {
  return { x: view.cssWidth / 2 + (point.x - view.centre.x) * view.pointsPerMm, y: view.cssHeight / 2 - (point.y - view.centre.y) * view.pointsPerMm };
}

export function pageOfIn(view: View, box: CanvasBox, point: Point): Point {
  const screen = screenOf(view, point);
  return { x: box.left + screen.x, y: box.top + screen.y };
}

export async function pageOf(page: Page, point: Point): Promise<Point> {
  return pageOfIn(await mapView(page), await canvasBox(page), point);
}

export async function clickMap(page: Page, point: Point, options: { modifiers?: ("Shift" | "Alt" | "Control" | "Meta")[]; button?: "left" | "right"; clickCount?: number } = {}): Promise<void> {
  const at = await pageOf(page, point);
  await page.mouse.move(at.x, at.y);
  for (const key of options.modifiers ?? []) await page.keyboard.down(key);
  await page.mouse.click(at.x, at.y, { button: options.button, clickCount: options.clickCount });
  for (const key of options.modifiers ?? []) await page.keyboard.up(key);
  await drawn(page);
}

export async function dragMap(page: Page, from: Point, to: Point, steps = 8): Promise<void> {
  const start = await pageOf(page, from);
  const end = await pageOf(page, to);
  await page.mouse.move(start.x, start.y);
  await page.mouse.down();
  await page.mouse.move(end.x, end.y, { steps });
  await page.mouse.up();
  await drawn(page);
}

export async function placeUnderlayFile(page: Page, file: { name: string; mimeType: string; buffer: Buffer }): Promise<void> {
  const asks = (await mapState(page)).underlays.every((row: { reference: boolean }) => !row.reference) && /\.(pdf|png|jpe?g|tiff?)$/i.test(file.name);
  await page.getByTestId("underlay-file").setInputFiles(file);
  if (!asks) return;
  await expect(page.getByTestId("paper-map-dialog")).toBeVisible();
  await page.getByTestId("paper-map-place").click();
  await expect(page.getByTestId("paper-map-dialog")).toBeHidden();
}

export async function enterStage(page: Page, stage: number): Promise<void> {
  await page.getByTestId(`stage-row-${stage}`).click();
  await drawn(page);
}

export async function chooseSlot(page: Page, slot: string): Promise<void> {
  await page.locator(`[data-testid=dock-slot][data-slot=${slot}]`).click();
  await drawn(page);
}

declare global {
  interface Window {
    omstrEditorTesting?: {
      state(): import("../../src/editor/wasmTypes.ts").EditorStateJson;
      view(): View;
      canvasBox(): CanvasBox;
      screenPointOf(point: Point): Point;
      hitTest(point: Point): import("../../src/editor/wasmTypes.ts").HitTestJson;
      committedProject(): string;
      revision(): number;
      geographicPosition(code: string): number[];
      underlayWork(): { loads: number; relinks: number };
      dockTable(stage: number, paper: boolean): import("../../src/editor/wasmTypes.ts").DockSlotJson[];
      white(): { white: import("../../src/canvas/mapRenderer.ts").WhiteJson; triangles: number[] };
      layers(): { id: string; generation: number; whitening: string; scene: string | null; positions: [number, number] | null; clips: boolean }[];
      mapPixel(point: Point): number[];
      mapStrip(centre: Point, width: number, height: number): number[][];
      buildingHiddenSymbols(): boolean;
      mapSymbols(search?: string, showsUnused?: boolean, opened?: string[]): import("../../src/editor/wasmTypes.ts").MapSymbolsPageJson | null;
      setViewport(centre: Point, pointsPerMm: number): void;
      labelWidth(label: string): number;
      fitRect(): number[];
      frames(): number;
      drawn(): Promise<number>;
      report(): CheckReport | null;
      saveNow(): Promise<void>;
      holdNextCheck(hold: { inWorkerMs: number; beforeShowingMs: number }): void;
      liveWorkers(): number;
      loadedUnderlays(): string[];
      hoverAt(): Point | null;
      overlayKinds(): string[];
      overlayAnchors(kind: string): Point[];
      overlayMarks(kind: string): { anchor: Point; from: Point; to: Point }[];
      overlayPoints(kind: string): Point[];
      overlayItemPoints(kind: string): Point[][];
      overlayScreenPaths(kind: string): { anchor: Point; points: Point[] }[];
      show(course: string | null, overview: boolean): void;
    };
    omstrEditorProbe?: {
      startedWorkerTasks(task: string): number;
      mainThreadPdfWrites(): number;
      paperPicture(): { shown: PaperPictureKey | null; building: boolean; built: PaperPictureRecord[] };
      holdNextPaperPicture(ms: number): void;
      windowTags(): { text: string; selected: boolean }[];
      refusedWhileSourced(): string[];
      paintedClips(): number;
      frameCosts(): Record<string, number>;
      frameWorks(): number[];
      resetFrameCosts(): void;
      cardWork(): { pointFetches: number; placements: number };
      drawnAgainstRebuilt(): { drawn: unknown[]; rebuilt: unknown[] } | null;
      layersAgainstRebuilt(): { drawn: string[]; differing: string[] };
      plusesAgainstRebuilt(): { kept: number[][]; rebuilt: number[][] };
      traceBendCounts(from: string, to: string, points: Point[], mapPerPoint: number): number[];
    };
  }
}

export type StoredEvent = { name: string; controls: { id: string; code: string; position: Point }[]; courses: { id: string; name: string }[] };

export function projectIdOf(page: Page): string {
  const id = projectIdFromLocation(new URL(page.url()));
  if (!id) throw new Error(`no project id in ${page.url()}`);
  return id;
}

export async function storedEvent(page: Page, id: string): Promise<StoredEvent> {
  return (JSON.parse(new TextDecoder().decode(await storedProjectJson(page, id))) as { event: StoredEvent }).event;
}

export async function waitSaved(page: Page): Promise<void> {
  await expect(page.getByTestId("save-state")).toHaveText("保存済み");
}

export async function openAnotherPane(window: ProjectsWindow, id: string): Promise<Page> {
  const page = await window.context.newPage();
  await page.goto(`${window.server.url}${editorUrl(id)}`);
  await waitEditorReady(page);
  return page;
}
