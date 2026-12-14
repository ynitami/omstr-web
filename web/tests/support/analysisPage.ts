import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, type Locator, type Page } from "@playwright/test";
import { analysisUrl } from "../../src/routes.ts";
import { repositoryRoot } from "./environment.ts";
import { acceptDialogs, expectImported, importArchive, opfsSnapshot, projectIds, readOpfsFile, type ProjectsWindow } from "./projects.ts";
import { manifestOf, storedZip } from "./zipFiles.ts";

export const analysisFixtures = resolve(repositoryRoot, "fixtures/track/analysis");

export type ExpectedLeg = { legKey: string; candidate: string | null; planned: boolean; timeS: number; expectedS: number; delayS: number };
export type ExpectedMistake = { legKey: string; kind: string; detail: string | null; fromS: number; toS: number; estimatedLossS: number };
export type ExpectedPending = { legKey: string; timeS: number; expectedS: number; delayS: number };
export type ExpectedResult = { legs: ExpectedLeg[]; mistakes: ExpectedMistake[]; pending: ExpectedPending[] };
export type ExpectedCandidates = { legKey: string; kinds: { kind: string; sameAs: string[] }[] }[];

export type MapPoint = { x: number; y: number };

export type AnalysisExpectation = {
  courseId: string;
  runName: string;
  proposal: { code: string; how: string }[];
  removed: string;
  sequence: string[];
  candidates: ExpectedCandidates;
  oneLeg: { from: string; to: string; candidate: string; result: ExpectedResult };
  everyLeg: { candidate: string; result: ExpectedResult };
  drawnLeg: { from: string; to: string; placed: MapPoint[]; result: ExpectedResult };
};

export type EditingShape = {
  legKey: string;
  mode: "edit" | "draw";
  placed: number;
  changed: boolean;
  selectedBend: number | null;
  anchors: { x: number; y: number; end: boolean; smooth: boolean }[];
  handles: { segment: number; end: "start" | "end"; x: number; y: number }[];
  points: number;
};

export const expected = JSON.parse(readFileSync(resolve(analysisFixtures, "expected.json"), "utf8")) as AnalysisExpectation;
export const runGpx = new Uint8Array(readFileSync(resolve(analysisFixtures, "run.gpx")));
export const syntheticOcd = new Uint8Array(readFileSync(resolve(repositoryRoot, "fixtures/track/mapped/synthetic.ocd")));

export type FixtureProject = { event: Record<string, unknown> & { underlays: Record<string, unknown>[] }; formatVersion: number };

export function fixtureProject(): FixtureProject {
  return JSON.parse(readFileSync(resolve(analysisFixtures, "project.json"), "utf8")) as FixtureProject;
}

export function analysisArchive(project: FixtureProject = fixtureProject(), withMap = true): Buffer {
  return storedZip([
    ["project.json", JSON.stringify(project)],
    ["manifest.json", manifestOf(withMap ? { map: "maps/map.ocd" } : {})],
    ...(withMap ? [["maps/map.ocd", syntheticOcd] as [string, Uint8Array]] : []),
  ]);
}

export async function importAnalysisProject(page: Page, project?: FixtureProject, withMap = true): Promise<string> {
  await acceptDialogs(page);
  const before = await projectIds(page);
  await importArchive(page, { name: "分析.omstrz", buffer: analysisArchive(project, withMap) });
  await expectImported(page);
  const added = (await projectIds(page)).filter((id) => !before.includes(id));
  expect(added).toHaveLength(1);
  return added[0];
}

export function analysisRoot(page: Page): Locator {
  return page.getByTestId("analysis");
}

export async function analysisDrawn(page: Page): Promise<number> {
  return page.evaluate(() => window.omstrAnalysisTesting!.drawn());
}

export async function shownCandidates(page: Page): Promise<ExpectedCandidates | null> {
  return page.evaluate(() => window.omstrAnalysisTesting!.candidates());
}

export async function judgedTrackPoints(page: Page): Promise<{ legKey: string; planned: boolean; track: number; planLine: number }[] | null> {
  return page.evaluate(() => window.omstrAnalysisTesting!.judgedTrackPoints());
}

export async function overlayKinds(page: Page): Promise<string[]> {
  await analysisDrawn(page);
  return page.evaluate(() => window.omstrAnalysisTesting!.overlayKinds());
}

export async function trackLegs(page: Page): Promise<string[]> {
  await analysisDrawn(page);
  return page.evaluate(() => window.omstrAnalysisTesting!.trackLegs());
}

export async function waitAnalysisIdle(page: Page): Promise<void> {
  await expect(analysisRoot(page)).toHaveAttribute("data-busy", "false");
  await analysisDrawn(page);
}

export async function waitAnalysisReady(page: Page): Promise<void> {
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true");
  await waitAnalysisIdle(page);
}

export async function openAnalysis(window: ProjectsWindow, id: string): Promise<Page> {
  const page = await window.context.newPage();
  await page.goto(`${window.server.url}${analysisUrl(id)}`);
  await waitAnalysisReady(page);
  return page;
}

export async function addGpx(page: Page, courseId: string, fileName: string, bytes: Uint8Array): Promise<void> {
  await page.getByTestId("run-course").selectOption(courseId);
  await page.getByTestId("run-gpx").setInputFiles({ name: fileName, mimeType: "application/gpx+xml", buffer: Buffer.from(bytes) });
  await waitAnalysisIdle(page);
}

export async function sequenceCodes(page: Page): Promise<{ code: string; how: string; kept: boolean }[]> {
  return page.getByTestId("sequence-row").evaluateAll((rows) =>
    rows.map((row) => ({ code: (row as HTMLElement).dataset.code!, how: (row as HTMLElement).dataset.how!, kept: (row as HTMLElement).dataset.kept === "true" })),
  );
}

export async function confirmSequenceWithout(page: Page, removed: string): Promise<void> {
  await page.locator(`[data-testid=sequence-row][data-code="${removed}"] [data-testid=sequence-keep]`).uncheck();
  await page.getByTestId("confirm-sequence").click();
  await expect(analysisRoot(page)).toHaveAttribute("data-phase", "legs");
  await waitAnalysisIdle(page);
}

export async function chooseCandidate(page: Page, legKey: string, kind: string): Promise<void> {
  await page.locator(`[data-testid=leg-row][data-leg-key="${legKey}"]`).click();
  await analysisDrawn(page);
  await page.locator(`[data-testid=candidate-choose][data-kind="${kind}"]`).click();
  await waitAnalysisIdle(page);
}

const numberOf = (text: string | undefined) => (text === undefined || text === "" ? null : Number(text));

export async function legTable(page: Page): Promise<{ legKey: string; candidate: string | null; lineLabel: string; how: string; when: string; timeS: number | null; expectedS: number | null; delayS: number | null }[]> {
  const rows = await page.getByTestId("leg-table-row").evaluateAll((rows) => rows.map((row) => Object.fromEntries(Object.entries((row as HTMLElement).dataset))));
  return rows.map((row) => ({
    legKey: row.legKey!,
    candidate: row.candidate ? row.candidate : null,
    lineLabel: row.lineLabel ?? "",
    how: row.how ?? "",
    when: row.when ?? "",
    timeS: numberOf(row.timeS),
    expectedS: numberOf(row.expectedS),
    delayS: numberOf(row.delayS),
  }));
}

export async function mistakeRows(page: Page): Promise<{ legKey: string; kind: string; detail: string; fromS: number | null; toS: number | null; lossS: number | null }[]> {
  const rows = await page.getByTestId("mistake-row").evaluateAll((rows) => rows.map((row) => Object.fromEntries(Object.entries((row as HTMLElement).dataset))));
  return rows.map((row) => ({ legKey: row.legKey!, kind: row.kind!, detail: row.detail!, fromS: numberOf(row.fromS), toS: numberOf(row.toS), lossS: numberOf(row.lossS) }));
}

export async function pendingRows(page: Page): Promise<{ legKey: string; timeS: number | null; expectedS: number | null; delayS: number | null }[]> {
  const rows = await page.getByTestId("pending-row").evaluateAll((rows) => rows.map((row) => Object.fromEntries(Object.entries((row as HTMLElement).dataset))));
  return rows.map((row) => ({ legKey: row.legKey!, timeS: numberOf(row.timeS), expectedS: numberOf(row.expectedS), delayS: numberOf(row.delayS) }));
}

export function expectTenth(actual: number | null, wanted: number, label: string): void {
  expect(actual, label).not.toBeNull();
  expect(Math.abs(actual! - wanted), `${label}: ${actual} と ${wanted}`).toBeLessThanOrEqual(0.05 + 1e-9);
}

export async function expectResult(page: Page, result: ExpectedResult): Promise<void> {
  const planned = result.legs.filter((leg) => leg.planned);
  const table = await legTable(page);
  expect(table.map((row) => row.legKey)).toEqual(planned.map((leg) => leg.legKey));
  for (const [index, leg] of planned.entries()) {
    expect(table[index].candidate).toBe(leg.candidate);
    expectTenth(table[index].timeS, leg.timeS, `${leg.legKey} の区間タイム`);
    expectTenth(table[index].expectedS, leg.expectedS, `${leg.legKey} のプランの見込み`);
    expectTenth(table[index].delayS, leg.delayS, `${leg.legKey} の遅れ`);
  }
  const mistakes = await mistakeRows(page);
  expect(mistakes.map((row) => [row.legKey, row.kind, row.detail])).toEqual(result.mistakes.map((mistake) => [mistake.legKey, mistake.kind, mistake.detail ?? ""]));
  for (const [index, mistake] of result.mistakes.entries()) {
    expectTenth(mistakes[index].fromS, mistake.fromS, `ミス ${index} の始まり`);
    expectTenth(mistakes[index].toS, mistake.toS, `ミス ${index} の終わり`);
    expectTenth(mistakes[index].lossS, mistake.estimatedLossS, `ミス ${index} の推定の損`);
  }
  const pending = await pendingRows(page);
  expect(pending.map((row) => row.legKey)).toEqual(result.pending.map((leg) => leg.legKey));
  for (const [index, leg] of result.pending.entries()) {
    expectTenth(pending[index].timeS, leg.timeS, `プラン待ち ${leg.legKey} の区間タイム`);
    expectTenth(pending[index].expectedS, leg.expectedS, `プラン待ち ${leg.legKey} の見込み`);
    expectTenth(pending[index].delayS, leg.delayS, `プラン待ち ${leg.legKey} の遅れ`);
  }
}

export async function selectLeg(page: Page, legKey: string): Promise<void> {
  await page.locator(`[data-testid=leg-row][data-leg-key="${legKey}"]`).click();
  await analysisDrawn(page);
}

export async function candidatePointCount(page: Page, legKey: string, kind: string): Promise<number | null> {
  return page.evaluate(({ legKey, kind }) => window.omstrAnalysisTesting!.candidatePointCount(legKey, kind), { legKey, kind });
}

export async function candidatePoints(page: Page, legKey: string, kind: string): Promise<MapPoint[] | null> {
  return page.evaluate(({ legKey, kind }) => window.omstrAnalysisTesting!.candidatePoints(legKey, kind), { legKey, kind });
}

export async function editingShape(page: Page): Promise<EditingShape | null> {
  return page.evaluate(() => window.omstrAnalysisTesting!.editingShape());
}

export async function expectEditing(page: Page, mode: "edit" | "draw" | ""): Promise<void> {
  await expect(analysisRoot(page)).toHaveAttribute("data-editing", mode);
  await analysisDrawn(page);
}

export async function mapCentre(page: Page): Promise<MapPoint> {
  return page.evaluate(() => window.omstrAnalysisTesting!.view().centre);
}

const VISIBLE_MARGIN_PX = 16;
const ZOOM_OUT_STEPS = 6;

async function pagePointOf(page: Page, point: MapPoint): Promise<{ at: MapPoint; inside: boolean; centre: MapPoint }> {
  return page.evaluate(
    ({ point, margin }) => {
      const testing = window.omstrAnalysisTesting!;
      const box = testing.canvasBox();
      const screen = testing.screenPointOf(point);
      const inside = screen.x >= margin && screen.y >= margin && screen.x <= box.width - margin && screen.y <= box.height - margin;
      return { at: { x: box.left + screen.x, y: box.top + screen.y }, inside, centre: { x: box.left + box.width / 2, y: box.top + box.height / 2 } };
    },
    { point, margin: VISIBLE_MARGIN_PX },
  );
}

export async function showOnMap(page: Page, points: MapPoint[]): Promise<void> {
  for (let step = 0; step < ZOOM_OUT_STEPS; step++) {
    const placed = await Promise.all(points.map((point) => pagePointOf(page, point)));
    if (placed.every((one) => one.inside)) return;
    await page.mouse.move(placed[0].centre.x, placed[0].centre.y);
    await page.mouse.wheel(0, 200);
    await analysisDrawn(page);
  }
  const placed = await Promise.all(points.map((point) => pagePointOf(page, point)));
  expect(placed.every((one) => one.inside), "地図の点が画面に入る").toBe(true);
}

export async function pagePoint(page: Page, point: MapPoint): Promise<MapPoint> {
  return (await pagePointOf(page, point)).at;
}

export async function clickMap(page: Page, point: MapPoint): Promise<void> {
  await showOnMap(page, [point]);
  const at = await pagePoint(page, point);
  await page.mouse.click(at.x, at.y);
  await analysisDrawn(page);
}

const DRAG_STEPS = 12;

export async function dragMap(page: Page, from: MapPoint, to: MapPoint, options: { alt?: boolean } = {}): Promise<void> {
  await showOnMap(page, [from, to]);
  const [start, end] = [await pagePoint(page, from), await pagePoint(page, to)];
  await dragScreen(page, start, end, options);
}

export async function dragScreen(page: Page, start: MapPoint, end: MapPoint, options: { alt?: boolean } = {}): Promise<void> {
  await page.mouse.move(start.x, start.y);
  if (options.alt) await page.keyboard.down("Alt");
  await page.mouse.down();
  await page.mouse.move(end.x, end.y, { steps: DRAG_STEPS });
  await page.mouse.up();
  if (options.alt) await page.keyboard.up("Alt");
  await analysisDrawn(page);
}

export function expectNear(actual: MapPoint, wanted: MapPoint, toleranceMm: number, label: string): void {
  const distance = Math.hypot(actual.x - wanted.x, actual.y - wanted.y);
  expect(distance, `${label}: (${actual.x}, ${actual.y}) と (${wanted.x}, ${wanted.y})`).toBeLessThanOrEqual(toleranceMm);
}

export function controlAt(code: string, project: FixtureProject = fixtureProject()): MapPoint {
  const controls = project.event.controls as { code: string; position: MapPoint }[];
  const control = controls.find((candidate) => candidate.code === code);
  expect(control, `コントロール ${code}`).toBeDefined();
  return control!.position;
}

export async function storedRunIds(page: Page, projectId: string): Promise<string[]> {
  const prefix = `omstr/projects/${projectId}/runs/`;
  return Object.keys(await opfsSnapshot(page))
    .filter((path) => path.startsWith(prefix) && path.endsWith("/run.json"))
    .map((path) => path.slice(prefix.length, -"/run.json".length))
    .sort();
}

export async function storedRunJson(page: Page, projectId: string, runId: string): Promise<{ name: string; courseId: string; sequence: { code: string; map: unknown; how: unknown }[] | null }> {
  return JSON.parse(new TextDecoder().decode((await readOpfsFile(page, `omstr/projects/${projectId}/runs/${runId}/run.json`))!));
}

export async function storedPlan(page: Page, projectId: string): Promise<{ schema: string; legs: Record<string, unknown>[] } | null> {
  const bytes = await readOpfsFile(page, `omstr/projects/${projectId}/plan.json`);
  return bytes ? JSON.parse(new TextDecoder().decode(bytes)) : null;
}

declare global {
  interface Window {
    omstrAnalysisTesting?: {
      view(): { centre: { x: number; y: number }; pointsPerMm: number; cssWidth: number; cssHeight: number };
      canvasBox(): { left: number; top: number; width: number; height: number };
      screenPointOf(point: { x: number; y: number }): { x: number; y: number };
      overlayKinds(): string[];
      trackLegs(): string[];
      candidates(): ExpectedCandidates | null;
      judgedTrackPoints(): { legKey: string; planned: boolean; track: number; planLine: number }[] | null;
      candidatePointCount(legKey: string, kind: string): number | null;
      candidatePoints(legKey: string, kind: string): { x: number; y: number }[] | null;
      editingShape(): EditingShape | null;
      drawn(): Promise<number>;
    };
  }
}
