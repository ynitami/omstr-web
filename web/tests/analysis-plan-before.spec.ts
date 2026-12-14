import { expect, test, type Page } from "@playwright/test";
import {
  addGpx,
  analysisRoot,
  candidatePoints,
  chooseCandidate,
  clickMap,
  confirmSequenceWithout,
  controlAt,
  expectEditing,
  expected,
  fixtureProject,
  importAnalysisProject,
  openAnalysis,
  overlayKinds,
  pendingLegs,
  plannedLegs,
  runGpx,
  selectLeg,
  showOverview,
  storedPlan,
  waitAnalysisIdle,
  type MapPoint,
} from "./support/analysisPage.ts";
import { collectPageProblems } from "./support/pageProblems.ts";
import { launchProjects, readOpfsFile, skipWithoutOpfs, testing } from "./support/projects.ts";

const EXPECTED_TOLERANCE_S = 1;
const DRAWN_LEG = { from: "62", to: "63", placed: { x: 176, y: 15 } };
const IMPORT_UNREADABLE = "このファイルをプラン（omstr-plan/1）として読めませんでした";

function keyOf(from: string, to: string): string {
  return `${from}-${to}`;
}

async function planText(page: Page, id: string): Promise<string | null> {
  const bytes = await readOpfsFile(page, `omstr/projects/${id}/plan.json`);
  return bytes ? new TextDecoder().decode(bytes) : null;
}

async function storedLeg(page: Page, id: string, from: string, to: string): Promise<Record<string, unknown>> {
  const leg = (await storedPlan(page, id))?.legs.find((candidate) => candidate.from === from && candidate.to === to);
  expect(leg, `plan.json の区間 ${from}-${to}`).toBeDefined();
  return leg!;
}

async function startPlanning(page: Page, courseId: string): Promise<void> {
  await page.getByTestId("plan-course").selectOption(courseId);
  await page.getByTestId("start-plan").click();
  await expect(analysisRoot(page)).toHaveAttribute("data-phase", "plan");
  await waitAnalysisIdle(page);
}

async function decide(page: Page): Promise<void> {
  await page.getByTestId("decide-line").click();
  await expectEditing(page, "");
  await waitAnalysisIdle(page);
}

async function planLegRowKeys(page: Page): Promise<string[]> {
  return page.getByTestId("leg-row").evaluateAll((rows) => rows.map((row) => (row as HTMLElement).dataset.legKey!));
}

async function importPlanFile(page: Page, name: string, text: string): Promise<void> {
  await page.getByTestId("plan-file").setInputFiles({ name, mimeType: "application/json", buffer: Buffer.from(text, "utf8") });
  await waitAnalysisIdle(page);
}

function courseLegKeys(): string[] {
  const codes = expected.sequence;
  return codes.slice(1).map((code, index) => keyOf(codes[index], code));
}

test.describe("走る前のプランとファイルの読み込み", () => {
  test("走りを選ばずに走る前のプランを作ると、選んだ線と描いた線が when: before・trackHidden: true で入り、走りを開くとその区間がプランのある区間として判定に出る", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "analysis-plan-before");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const id = await importAnalysisProject(window.page);
      const page = await openAnalysis(window, id);
      const problems = collectPageProblems(page);
      await expect(analysisRoot(page)).toHaveAttribute("data-phase", "noRun");
      await expect(page.getByTestId("plan-start")).toBeVisible();

      await startPlanning(page, expected.courseId);
      await expect(page.getByTestId("plan-state")).toBeVisible();
      expect(await planLegRowKeys(page)).toEqual(courseLegKeys());
      await expect(page.getByTestId("results")).toBeHidden();

      const { from, to, candidate } = expected.oneLeg;
      const chosenKey = keyOf(from, to);
      const offeredPoints = await candidatePoints(page, chosenKey, candidate);
      await chooseCandidate(page, chosenKey, candidate);
      const chosen = await storedLeg(page, id, from, to);
      expect(chosen).toMatchObject({ how: "chosen", candidate, when: "before", trackHidden: true });
      expect("shape" in chosen).toBe(false);
      const chosenPoints = chosen.points as MapPoint[];
      expect(chosenPoints).toEqual(offeredPoints);
      expect(chosenPoints[0]).toEqual(controlAt(from));
      expect(chosenPoints.at(-1)).toEqual(controlAt(to));
      await expect(page.getByTestId("leg-detail")).toContainText("（走る前に決めた）");
      await showOverview(page);
      const chosenRow = page.locator(`[data-testid=leg-row][data-leg-key="${chosenKey}"]`);
      await expect(chosenRow).toHaveAttribute("data-planned", "true");
      await expect(chosenRow).toHaveAttribute("data-when", "before");
      await expect(chosenRow).toContainText("線を決めた");
      const plannedKinds = await overlayKinds(page);
      expect(plannedKinds).toContain("analysis-plan-line");
      expect(plannedKinds).not.toContain("track");

      const drawnKey = keyOf(DRAWN_LEG.from, DRAWN_LEG.to);
      await selectLeg(page, drawnKey);
      await page.getByTestId("draw-line").click();
      await expectEditing(page, "draw");
      await clickMap(page, DRAWN_LEG.placed);
      await decide(page);
      const drawn = await storedLeg(page, id, DRAWN_LEG.from, DRAWN_LEG.to);
      expect(drawn).toMatchObject({ how: "drawn", when: "before", trackHidden: true });
      expect("candidate" in drawn).toBe(false);
      const drawnPoints = drawn.points as MapPoint[];
      expect(drawnPoints[0]).toEqual(controlAt(DRAWN_LEG.from));
      expect(drawnPoints.at(-1)).toEqual(controlAt(DRAWN_LEG.to));
      const plan = await storedPlan(page, id);
      expect(plan?.legs.map((leg) => keyOf(String(leg.from), String(leg.to)))).toEqual([chosenKey, drawnKey]);

      await addGpx(page, expected.courseId, `${expected.runName}.gpx`, runGpx);
      await expect(analysisRoot(page)).toHaveAttribute("data-phase", "sequence");
      await confirmSequenceWithout(page, expected.removed);
      const table = await plannedLegs(page);
      expect(table.map((row) => row.legKey)).toEqual([chosenKey, drawnKey]);
      expect(table.map((row) => [row.how, row.when])).toEqual([
        ["chosen", "before"],
        ["drawn", "before"],
      ]);
      expect(table[0].candidate).toBe(candidate);
      expect(table[1].lineLabel).toBe("自分で描いた線");
      const easiest = expected.oneLeg.result.legs.find((leg) => leg.legKey === chosenKey)!;
      expect(Math.abs(table[0].expectedS! - easiest.expectedS), `走る前に選んだ線の見込み ${table[0].expectedS} と ${easiest.expectedS}`).toBeLessThanOrEqual(EXPECTED_TOLERANCE_S);
      await selectLeg(page, chosenKey);
      await expect(page.getByTestId("leg-heading")).toHaveText(`区間 1: ${from}→${to}`);
      await expect(page.getByTestId("leg-detail")).toContainText("（走る前に決めた）");
      const pending = (await pendingLegs(page)).map((row) => row.legKey);
      expect(pending).not.toContain(chosenKey);
      expect(pending).not.toContain(drawnKey);
      expect(pending.sort()).toEqual(courseLegKeys().filter((key) => key !== chosenKey && key !== drawnKey).sort());
      expect(problems).toEqual([]);
    } finally {
      await window.close();
    }
  });

  test("OCAD の下絵の無い企画でも、走る前のプランで区間を自分で描いて決められる", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "analysis-plan-before-no-ocad");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const project = fixtureProject();
      Object.assign(project.event.underlays[0], { kind: "image", relativePath: "map.png", pixelsPerMillimetre: 11.811023622047244 });
      const id = await importAnalysisProject(window.page, project, false);
      const page = await openAnalysis(window, id);
      await startPlanning(page, expected.courseId);
      expect(await planLegRowKeys(page)).toEqual(courseLegKeys());
      const drawnKey = keyOf(DRAWN_LEG.from, DRAWN_LEG.to);
      await selectLeg(page, drawnKey);
      await expect(page.getByTestId("leg-detail")).toContainText("この区間には候補のルートを出せません。");
      await expect(page.getByTestId("candidate")).toHaveCount(0);
      await page.getByTestId("draw-line").click();
      await expectEditing(page, "draw");
      await clickMap(page, DRAWN_LEG.placed);
      await decide(page);
      expect(await storedLeg(page, id, DRAWN_LEG.from, DRAWN_LEG.to)).toMatchObject({ how: "drawn", when: "before", trackHidden: true });
      await showOverview(page);
      await expect(page.locator(`[data-testid=leg-row][data-leg-key="${drawnKey}"]`)).toHaveAttribute("data-planned", "true");
    } finally {
      await window.close();
    }
  });

  test("プランのファイルを読み込むと、同じ区間は置き換え、ほかは足して数を出し、sequence を捨てる。読めないファイルは日本語の文を出して plan.json を変えない", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "analysis-plan-import");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const id = await importAnalysisProject(window.page);
      const [s2, c61, c62] = [controlAt("S2"), controlAt("61"), controlAt("62")];
      const bend = { x: 112.5, y: -8 };
      const kept = { from: "63", to: "64", how: "chosen", candidate: "easiest", when: "after", trackHidden: true, points: [controlAt("63"), controlAt("64")] };
      const devicePlan = `${JSON.stringify(
        { schema: "omstr-plan/1", legs: [{ from: "S2", to: "61", how: "chosen", candidate: "easiest", when: "after", trackHidden: true, points: [s2, c61] }, kept] },
        null,
        2,
      )}\n`;
      await testing(window.page, "writePlan", id, devicePlan);
      const replacing = { from: "S2", to: "61", how: "drawn", when: "before", trackHidden: true, points: [s2, bend, c61], shape: { start: s2, segments: [{ end: bend }, { end: c61 }] } };
      const adding = { from: "61", to: "62", how: "chosen", candidate: "paths", when: "before", trackHidden: false, points: [c61, { x: 150, y: 3 }, c62] };
      const file = JSON.stringify({ schema: "omstr-plan/1", sequence: [{ code: "S2" }, { code: "61" }, { code: "62" }], legs: [replacing, adding] });

      const page = await openAnalysis(window, id);
      const problems = collectPageProblems(page);
      await startPlanning(page, expected.courseId);
      await expect(page.locator('[data-testid=leg-row][data-leg-key="61-62"]')).toHaveAttribute("data-planned", "false");

      await importPlanFile(page, "plan.json", file);
      await expect(page.getByTestId("plan-message")).toHaveText("1 区間を置き換え、1 区間を足しました。");
      await expect(page.getByTestId("plan-message")).toHaveAttribute("data-kind", "done");
      const merged = await storedPlan(page, id);
      expect(merged).toEqual({ schema: "omstr-plan/1", legs: [replacing, kept, adding] });
      expect(merged && "sequence" in merged).toBe(false);
      await expect(page.locator('[data-testid=leg-row][data-leg-key="61-62"]')).toHaveAttribute("data-planned", "true");
      await expect(page.locator('[data-testid=leg-row][data-leg-key="S2-61"]')).toHaveAttribute("data-when", "before");
      await selectLeg(page, "S2-61");
      await expect(page.getByTestId("leg-detail")).toContainText("決めた線: 自分で描いた線（走る前に決めた）");

      const before = await planText(page, id);
      await importPlanFile(page, "other.json", JSON.stringify({ schema: "omstr-plan/2", legs: [] }));
      await expect(page.getByTestId("plan-message")).toContainText(IMPORT_UNREADABLE);
      await expect(page.getByTestId("plan-message")).toHaveAttribute("data-kind", "problem");
      expect(await planText(page, id)).toBe(before);

      await importPlanFile(page, "broken.json", "これは JSON ではない");
      await expect(page.getByTestId("plan-message")).toContainText(IMPORT_UNREADABLE);
      expect(await planText(page, id)).toBe(before);
      await expect(page.getByTestId("run-problem")).toHaveText("");
      expect(problems).toEqual([]);
    } finally {
      await window.close();
    }
  });
});
