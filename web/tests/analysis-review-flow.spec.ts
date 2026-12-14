import { expect, test, type Page } from "@playwright/test";
import {
  addGpx,
  analysisRoot,
  chooseCandidate,
  clickMap,
  confirmSequenceWithout,
  controlAt,
  dragMap,
  expectLegMistakes,
  expected,
  importAnalysisProject,
  legRows,
  mapCentre,
  mapLabels,
  mistakeRows,
  openAnalysis,
  overlayKinds,
  runGpx,
  selectLeg,
  showOverview,
  trackLegs,
  waitAnalysisIdle,
} from "./support/analysisPage.ts";
import { collectPageProblems } from "./support/pageProblems.ts";
import { launchProjects, skipWithoutOpfs, type ProjectsWindow } from "./support/projects.ts";

const PROPOSAL_LABELS = ["S", "1(61)", "2(62)", "3(63)", "4(64)", "5(u1)", "6(65)", "F"];
const COURSE_LABELS = ["S", "1(61)", "2(62)", "3(63)", "4(64)", "5(65)", "F"];
const LEG_NAMES = ["区間 1: S2→61", "区間 2: 61→62", "区間 3: 62→63", "区間 4: 63→64", "区間 5: 64→65", "区間 6: 65→F2"];
const FORKED_COURSE = "forked";
const FORKED_LEG_KEYS = ["S-31", "31-41", "41-32", "31-42", "42-32", "32-F"];
const FORKED_CODES = ["S", "31", "41", "42", "32", "F"];
const JUDGING_WORDS = ["見込み", "遅れ", "プラン待ち"];
const ELAPSED = /\d+:\d\d/;

type Opened = { window: ProjectsWindow; page: Page; id: string };

function courseLegKeys(): string[] {
  const codes = expected.sequence;
  return codes.slice(1).map((code, index) => `${codes[index]}-${code}`);
}

async function openRun(playwright: Parameters<typeof launchProjects>[0], browserName: string, label: string): Promise<Opened> {
  const window = await launchProjects(playwright, browserName, label);
  await skipWithoutOpfs(window.page, browserName);
  const id = await importAnalysisProject(window.page);
  const page = await openAnalysis(window, id);
  await addGpx(page, expected.courseId, `${expected.runName}.gpx`, runGpx);
  await expect(analysisRoot(page)).toHaveAttribute("data-phase", "sequence");
  return { window, page, id };
}

async function expectNoJudgingWords(page: Page, where: string): Promise<void> {
  const text = await page.locator("body").innerText();
  for (const word of JUDGING_WORDS) expect(text, `${where}に「${word}」が無い`).not.toContain(word);
}

async function overviewView(page: Page): Promise<{ centre: { x: number; y: number }; pointsPerMm: number }> {
  return page.evaluate(() => {
    const { centre, pointsPerMm } = window.omstrAnalysisTesting!.view();
    return { centre, pointsPerMm };
  });
}

test.describe("振り返りの流れ", () => {
  test("並びの確認と全体の地図に、スタートを S・フィニッシュを F とした「順番(記号)」の文字が描かれ、外した点は数えない", async ({ playwright, browserName }) => {
    const { window, page } = await openRun(playwright, browserName, "analysis-flow-labels");
    try {
      const problems = collectPageProblems(page);
      expect(await mapLabels(page)).toEqual(PROPOSAL_LABELS);
      await page.locator(`[data-testid=sequence-row][data-code="${expected.removed}"] [data-testid=sequence-keep]`).uncheck();
      expect(await mapLabels(page)).toEqual(COURSE_LABELS);
      await confirmSequenceWithout(page, expected.removed);
      await expect(page.getByTestId("leg-overview")).toBeVisible();
      expect(await mapLabels(page)).toEqual(COURSE_LABELS);
      await selectLeg(page, courseLegKeys()[2]);
      expect(await mapLabels(page)).toEqual(COURSE_LABELS);
      expect(problems).toEqual([]);
    } finally {
      await window.close();
    }
  });

  test("全体の区間の一覧はコースの順に、区間の名前と区間タイムと線を決めたかどうかだけを書き、見込み・遅れ・プラン待ちの文字が画面のどこにも無い", async ({ playwright, browserName }) => {
    const { window, page } = await openRun(playwright, browserName, "analysis-flow-overview");
    try {
      await confirmSequenceWithout(page, expected.removed);
      await expect(page.getByTestId("leg-detail")).toBeHidden();
      const rows = await legRows(page);
      expect(rows.map((row) => row.legKey)).toEqual(courseLegKeys());
      expect(rows.map((row) => row.order)).toEqual(courseLegKeys().map((_, index) => index + 1));
      for (const [index, row] of rows.entries()) {
        expect(row.timeS, `${row.legKey} の区間タイム`).toBeGreaterThan(0);
        const parts = await page.locator(`[data-testid=leg-row][data-leg-key="${row.legKey}"] > span`).allTextContents();
        expect(parts).toHaveLength(3);
        expect(parts[0]).toBe(LEG_NAMES[index]);
        expect(parts[1]).toMatch(ELAPSED);
        expect(parts[2]).toBe("線はまだ");
      }
      await expect(page.getByTestId("total-time")).toHaveText(/^全体のタイム \d+:\d\d$/);
      await expectNoJudgingWords(page, "全体");
      expect(await trackLegs(page)).toEqual([]);

      const { from, to, candidate } = expected.oneLeg;
      await chooseCandidate(page, `${from}-${to}`, candidate);
      await expectNoJudgingWords(page, "線を決めた区間");
      await showOverview(page);
      await expectNoJudgingWords(page, "線を決めたあとの全体");
    } finally {
      await window.close();
    }
  });

  test("区間を選んでも線を決めるまで軌跡が描かれず、決めると描かれ、区間タイムとミスが 4 つの見出しの下に出て、直す・選び直すボタンが残る", async ({ playwright, browserName }) => {
    const { window, page } = await openRun(playwright, browserName, "analysis-flow-overlay");
    try {
      const problems = collectPageProblems(page);
      await confirmSequenceWithout(page, expected.removed);
      const { from, to, candidate, result } = expected.oneLeg;
      const legKey = `${from}-${to}`;
      await selectLeg(page, legKey);
      await expect(page.getByTestId("leg-overview")).toBeHidden();
      await expect(page.getByTestId("leg-heading")).toHaveText(LEG_NAMES[0]);
      await expect(page.getByTestId("leg-time")).toHaveText(/^区間タイム \d+:\d\d$/);
      const boxes = page.getByTestId("candidate");
      expect(await boxes.count()).toBeGreaterThan(0);
      for (const box of await boxes.all()) {
        await expect(box.getByTestId("candidate-choose").first()).toHaveText(/^そのまま選ぶ/);
        await expect(box.getByTestId("candidate-edit")).toHaveText("直す");
      }
      await expect(page.getByTestId("draw-line")).toBeVisible();
      expect(await trackLegs(page)).toEqual([]);
      expect(await overlayKinds(page)).not.toContain("track");
      await expect(page.getByTestId("mistake-group")).toHaveCount(0);

      await page.locator(`[data-testid=candidate-choose][data-kind="${candidate}"]`).click();
      await waitAnalysisIdle(page);
      expect(await trackLegs(page)).toEqual([legKey]);
      expect(await overlayKinds(page)).toContain("track");
      await expect(page.getByTestId("leg-time")).toHaveText(/^区間タイム \d+:\d\d$/);
      await expectLegMistakes(page, legKey, result.mistakes);
      const rows = await mistakeRows(page);
      expect(rows.length).toBeGreaterThan(0);
      for (const row of rows) expect(row.cells[0]).toBe(LEG_NAMES[0]);
      await expect(page.getByTestId("edit-plan-line")).toBeVisible();
      await expect(page.getByTestId("rechoose")).toBeVisible();

      await page.getByTestId("rechoose").click();
      expect(await overlayKinds(page)).toContain("analysis-candidate");
      expect(await trackLegs(page)).toEqual([]);
      await page.getByTestId("cancel-choosing").click();
      expect(await trackLegs(page)).toEqual([legKey]);
      expect(problems).toEqual([]);
    } finally {
      await window.close();
    }
  });

  test("区間の場面から全体へ戻ると、コース全体に戻って決めた区間の行が決めたことを示し、決めた区間だけ軌跡を描く", async ({ playwright, browserName }) => {
    const { window, page } = await openRun(playwright, browserName, "analysis-flow-back");
    try {
      await confirmSequenceWithout(page, expected.removed);
      const fitted = await overviewView(page);
      const { from, to, candidate } = expected.oneLeg;
      const legKey = `${from}-${to}`;
      await chooseCandidate(page, legKey, candidate);
      expect((await overviewView(page)).pointsPerMm).toBeGreaterThan(fitted.pointsPerMm);

      await page.getByTestId("back-to-overview").click();
      await expect(page.getByTestId("leg-overview")).toBeVisible();
      await expect(page.getByTestId("leg-detail")).toBeHidden();
      const back = await overviewView(page);
      expect(back.pointsPerMm).toBeCloseTo(fitted.pointsPerMm, 6);
      expect(back.centre.x).toBeCloseTo(fitted.centre.x, 6);
      expect(back.centre.y).toBeCloseTo(fitted.centre.y, 6);
      const rows = await legRows(page);
      for (const row of rows) {
        expect(row.planned, row.legKey).toBe(row.legKey === legKey);
        expect(row.text, row.legKey).toContain(row.legKey === legKey ? "線を決めた" : "線はまだ");
      }
      expect(await trackLegs(page)).toEqual([legKey]);
      expect(await mapLabels(page)).toEqual(COURSE_LABELS);
    } finally {
      await window.close();
    }
  });

  test("地図を動かしてから並びを決めると、全体の地図をコース全体に合わせる", async ({ playwright, browserName }) => {
    const { window, page } = await openRun(playwright, browserName, "analysis-flow-fit-after-sequence");
    try {
      const proposed = await overviewView(page);
      await dragMap(page, controlAt("63"), controlAt("61"));
      const moved = await overviewView(page);
      expect(Math.hypot(moved.centre.x - proposed.centre.x, moved.centre.y - proposed.centre.y), "地図を動かした").toBeGreaterThan(1);
      await confirmSequenceWithout(page, expected.removed);
      await expect(page.getByTestId("leg-overview")).toBeVisible();
      const confirmed = await overviewView(page);
      await selectLeg(page, courseLegKeys()[2]);
      await showOverview(page);
      const course = await overviewView(page);
      expect(confirmed.pointsPerMm).toBeCloseTo(course.pointsPerMm, 6);
      expect(confirmed.centre.x).toBeCloseTo(course.centre.x, 6);
      expect(confirmed.centre.y).toBeCloseTo(course.centre.y, 6);
    } finally {
      await window.close();
    }
  });

  test("全体の地図で区間を押すと、その区間に寄って候補のルートを出す", async ({ playwright, browserName }) => {
    const { window, page } = await openRun(playwright, browserName, "analysis-flow-map-pick");
    try {
      await confirmSequenceWithout(page, expected.removed);
      const before = await mapCentre(page);
      const [from, to] = [controlAt("61"), controlAt("62")];
      await clickMap(page, { x: (from.x + to.x) / 2, y: (from.y + to.y) / 2 });
      await expect(page.getByTestId("leg-heading")).toHaveText(LEG_NAMES[1]);
      await expect(page.getByTestId("candidate").first()).toBeVisible();
      expect(await overlayKinds(page)).toContain("analysis-candidate");
      const after = await mapCentre(page);
      expect(Math.hypot(after.x - before.x, after.y - before.y), "区間に寄った").toBeGreaterThan(1);
    } finally {
      await window.close();
    }
  });

  test("分岐のあるコースの走る前のプランは、区間が 1 本につながらないので番号を振らず、区間の名前を「記号→記号」、地図の文字を記号だけにする", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "analysis-flow-plan-forked");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const id = await importAnalysisProject(window.page);
      const page = await openAnalysis(window, id);
      const problems = collectPageProblems(page);
      await page.getByTestId("plan-course").selectOption(FORKED_COURSE);
      await page.getByTestId("start-plan").click();
      await expect(analysisRoot(page)).toHaveAttribute("data-phase", "plan");
      await waitAnalysisIdle(page);
      const rows = await legRows(page);
      expect(rows.map((row) => row.legKey).sort()).toEqual([...FORKED_LEG_KEYS].sort());
      for (const row of rows) {
        expect(row.order, row.legKey).toBeNull();
        const [from, to] = row.legKey.split("-");
        const parts = await page.locator(`[data-testid=leg-row][data-leg-key="${row.legKey}"] > span`).allTextContents();
        expect(parts).toEqual([`${from}→${to}`, "線はまだ"]);
      }
      expect((await mapLabels(page)).sort()).toEqual([...FORKED_CODES].sort());
      await selectLeg(page, "31-42");
      await expect(page.getByTestId("leg-heading")).toHaveText("31→42");
      expect((await mapLabels(page)).sort()).toEqual([...FORKED_CODES].sort());
      expect(problems).toEqual([]);
    } finally {
      await window.close();
    }
  });

  test("走る前のプランも、同じ番号の文字と区間の名前で全体と線を決める場面を使う", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "analysis-flow-plan-before");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const id = await importAnalysisProject(window.page);
      const page = await openAnalysis(window, id);
      await page.getByTestId("plan-course").selectOption(expected.courseId);
      await page.getByTestId("start-plan").click();
      await expect(analysisRoot(page)).toHaveAttribute("data-phase", "plan");
      await waitAnalysisIdle(page);
      expect(await mapLabels(page)).toEqual(COURSE_LABELS);
      const rows = await legRows(page);
      expect(rows.map((row) => row.legKey)).toEqual(courseLegKeys());
      for (const [index, row] of rows.entries()) {
        const parts = await page.locator(`[data-testid=leg-row][data-leg-key="${row.legKey}"] > span`).allTextContents();
        expect(parts).toEqual([LEG_NAMES[index], "線はまだ"]);
      }
      await expectNoJudgingWords(page, "走る前のプランの全体");

      const { from, to, candidate } = expected.oneLeg;
      const legKey = `${from}-${to}`;
      await selectLeg(page, legKey);
      await expect(page.getByTestId("leg-heading")).toHaveText(LEG_NAMES[0]);
      await expect(page.getByTestId("leg-time")).toHaveCount(0);
      await expect(page.getByTestId("candidate-edit").first()).toBeVisible();
      await expect(page.getByTestId("draw-line")).toBeVisible();
      expect(await mapLabels(page)).toEqual(COURSE_LABELS);
      await page.locator(`[data-testid=candidate-choose][data-kind="${candidate}"]`).click();
      await waitAnalysisIdle(page);
      await expect(page.getByTestId("edit-plan-line")).toBeVisible();
      await expect(page.getByTestId("rechoose")).toBeVisible();
      await page.getByTestId("back-to-overview").click();
      const chosen = page.locator(`[data-testid=leg-row][data-leg-key="${legKey}"]`);
      await expect(chosen).toHaveAttribute("data-planned", "true");
      await expect(chosen).toContainText("線を決めた");
      await expectNoJudgingWords(page, "走る前のプランを決めたあとの全体");
    } finally {
      await window.close();
    }
  });
});
