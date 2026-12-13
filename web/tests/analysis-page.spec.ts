import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { expect, test } from "@playwright/test";
import { analysisUrl, editorUrl, projectsUrl } from "../src/routes.ts";
import {
  addGpx,
  analysisDrawn,
  analysisRoot,
  chooseCandidate,
  confirmSequenceWithout,
  expectResult,
  expected,
  importAnalysisProject,
  judgedTrackPoints,
  openAnalysis,
  overlayKinds,
  pendingRows,
  runGpx,
  sequenceCodes,
  shownCandidates,
  storedPlan,
  storedRunIds,
  storedRunJson,
  trackLegs,
  waitAnalysisReady,
} from "./support/analysisPage.ts";
import { webRoot } from "./support/environment.ts";
import { collectPageProblems } from "./support/pageProblems.ts";
import { launchProjects, readOpfsFile, skipWithoutOpfs } from "./support/projects.ts";

const UNKNOWN_PROJECT = "0b8f2d4e-6a1c-4f3e-9d2b-7c5a1e0f9b3d";

const legsOf = (sequence: string[]) => sequence.slice(1).map((to, index) => `${sequence[index]}-${to}`);

function sourceFilesUnder(directory: string): string[] {
  return readdirSync(directory).flatMap((name) => {
    const path = join(directory, name);
    return statSync(path).isDirectory() ? sourceFilesUnder(path) : [path];
  });
}

test.describe("走りを振り返る", () => {
  test("合成の企画に GPX を足して並びを確かめ、候補を選ぶと区間の表とミスの行が出て、選ぶまで軌跡が描かれず、開き直しても戻る", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "analysis-flow");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const id = await importAnalysisProject(window.page);
      const page = await openAnalysis(window, id);
      const problems = collectPageProblems(page);
      await expect(page.getByTestId("contour-notice")).toHaveText("等高線の間隔 5 m で計算しています");
      await expect(analysisRoot(page)).toHaveAttribute("data-phase", "noRun");
      await expect(page.getByTestId("back-to-editor")).toHaveAttribute("href", editorUrl(id));
      await expect(page.getByTestId("back-to-list")).toHaveAttribute("href", projectsUrl());

      await addGpx(page, expected.courseId, `${expected.runName}.gpx`, runGpx);
      await expect(analysisRoot(page)).toHaveAttribute("data-phase", "sequence");
      const [runId] = await storedRunIds(page, id);
      expect(await storedRunIds(page, id)).toEqual([runId]);
      const storedTrack = await readOpfsFile(page, `omstr/projects/${id}/runs/${runId}/track.gpx`);
      expect(storedTrack && Buffer.from(storedTrack).equals(Buffer.from(runGpx))).toBe(true);
      expect(await storedRunJson(page, id, runId)).toMatchObject({ name: expected.runName, courseId: expected.courseId, sequence: null });

      const proposal = await sequenceCodes(page);
      expect(proposal.map((row) => row.code)).toEqual(expected.proposal.map((control) => control.code));
      expect(proposal.map((row) => row.how)).toEqual(expected.proposal.map((control) => (control.how === "known" ? "course" : control.how)));
      expect(proposal.every((row) => row.kept)).toBe(true);
      expect(await overlayKinds(page)).toContain("analysis-proposal");
      expect(await overlayKinds(page)).not.toContain("track");

      const box = (await page.getByTestId("map-canvas").boundingBox())!;
      await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
      await analysisDrawn(page);
      expect((await sequenceCodes(page)).map((row) => row.code)).toEqual(proposal.map((row) => row.code));

      await confirmSequenceWithout(page, expected.removed);
      const confirmed = await storedRunJson(page, id, runId);
      expect(confirmed.sequence?.map((control) => control.code)).toEqual(expected.sequence);
      expect(confirmed.sequence?.map((control) => control.code)).not.toContain(expected.removed);

      expect(await shownCandidates(page)).toEqual(expected.candidates);
      const beforeChoosing = await judgedTrackPoints(page);
      expect(beforeChoosing?.map((leg) => leg.legKey)).toEqual(legsOf(expected.sequence));
      expect(beforeChoosing?.every((leg) => !leg.planned && leg.track === 0 && leg.planLine === 0)).toBe(true);
      expect(await overlayKinds(page)).not.toContain("track");
      expect(await page.getByTestId("leg-table-row").count()).toBe(0);
      expect((await pendingRows(page)).map((row) => row.legKey).sort()).toEqual([...legsOf(expected.sequence)].sort());

      const { from, to, candidate } = expected.oneLeg;
      const legKey = `${from}-${to}`;
      await page.locator(`[data-testid=leg-row][data-leg-key="${legKey}"]`).click();
      await analysisDrawn(page);
      const shownKinds = await page.getByTestId("candidate").evaluateAll((boxes) => boxes.map((box) => (box as HTMLElement).dataset.kind));
      expect(shownKinds).toEqual(expected.candidates.find((leg) => leg.legKey === legKey)!.kinds.map((kind) => kind.kind));
      expect(await overlayKinds(page)).toContain("analysis-candidate");
      expect(await overlayKinds(page)).not.toContain("track");

      await page.locator(`[data-testid=candidate-choose][data-kind="${candidate}"]`).click();
      await expect(page.getByTestId("leg-table-row")).toHaveCount(1);
      await analysisDrawn(page);
      const plan = (await storedPlan(page, id))!;
      expect(plan.schema).toBe("omstr-plan/1");
      expect(plan.legs).toHaveLength(1);
      expect(plan.legs[0]).toMatchObject({ from, to, how: "chosen", candidate, when: "after", trackHidden: true });
      expect((plan.legs[0].points as unknown[]).length).toBeGreaterThanOrEqual(2);
      await expectResult(page, expected.oneLeg.result);
      expect(await trackLegs(page)).toEqual([legKey]);
      expect((await overlayKinds(page)).filter((kind) => kind === "track")).toHaveLength(1);
      const afterChoosing = await judgedTrackPoints(page);
      for (const leg of afterChoosing ?? []) {
        if (leg.legKey === legKey) expect(leg.track, leg.legKey).toBeGreaterThan(0);
        else expect([leg.planned, leg.track, leg.planLine], leg.legKey).toEqual([false, 0, 0]);
      }

      const otherLeg = legsOf(expected.sequence).find((key) => key !== legKey)!;
      await page.locator(`[data-testid=leg-row][data-leg-key="${otherLeg}"]`).click();
      expect(await overlayKinds(page)).toContain("analysis-candidate");
      expect(await overlayKinds(page)).not.toContain("track");

      await page.reload();
      await waitAnalysisReady(page);
      await expect(analysisRoot(page)).toHaveAttribute("data-phase", "legs");
      await expect(page.getByTestId("run-picker")).toHaveValue(runId);
      await expect(page.getByTestId("run-course")).toHaveValue(expected.courseId);
      await expectResult(page, expected.oneLeg.result);
      expect(await trackLegs(page)).toEqual([legKey]);
      expect(problems).toEqual([]);
    } finally {
      await window.close();
    }
  });

  test("全区間で最も走りやすい線を選ぶと、区間の表とミスの行が CLI の道と同じになり、プラン待ちが無くなる", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "analysis-every-leg");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const id = await importAnalysisProject(window.page);
      const page = await openAnalysis(window, id);
      await addGpx(page, expected.courseId, `${expected.runName}.gpx`, runGpx);
      await confirmSequenceWithout(page, expected.removed);
      for (const legKey of legsOf(expected.sequence)) await chooseCandidate(page, legKey, expected.everyLeg.candidate);
      await expectResult(page, expected.everyLeg.result);
      expect(((await storedPlan(page, id))?.legs ?? []).map((leg) => `${leg.from}-${leg.to}`)).toEqual(legsOf(expected.sequence));
    } finally {
      await window.close();
    }
  });

  test("読めない GPX はしまわずに理由を出す", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "analysis-bad-gpx");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const id = await importAnalysisProject(window.page);
      const page = await openAnalysis(window, id);
      await addGpx(page, expected.courseId, "壊れた.gpx", new TextEncoder().encode("not xml at all"));
      await expect(page.getByTestId("run-problem")).toContainText("この GPX を読めませんでした");
      await expect(analysisRoot(page)).toHaveAttribute("data-phase", "noRun");
      expect(await storedRunIds(page, id)).toEqual([]);
    } finally {
      await window.close();
    }
  });

  test("id が無い・形が違う・端末に無い企画は、何も開かずに理由と一覧へ戻るリンクを出す", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "analysis-missing");
    try {
      const cases = [
        { url: analysisUrl(""), reason: "URL にプロジェクトの id がありません。" },
        { url: analysisUrl("not-an-id"), reason: "URL のプロジェクトの id の形が違います。" },
        { url: analysisUrl(UNKNOWN_PROJECT), reason: "このブラウザの端末内に、この id のプロジェクトはありません。" },
      ];
      for (const { url, reason } of cases) {
        const page = await window.context.newPage();
        await page.goto(`${window.server.url}${url}`);
        await expect(page.locator("body")).toHaveAttribute("data-ready", "missing");
        await expect(page.getByTestId("analysis-missing-reason")).toHaveText(reason);
        await expect(page.getByTestId("analysis-missing-back")).toHaveAttribute("href", projectsUrl());
        await expect(analysisRoot(page)).toBeHidden();
        await page.close();
      }
    } finally {
      await window.close();
    }
  });

  test("分析のページの URL は routes.ts だけが組み、配信のビルドの入口に分析のページがある", () => {
    test.skip(test.info().project.name !== "chromium", "ブラウザを使わない検査なので一度だけ流す");
    const source = resolve(webRoot, "src");
    const naming = sourceFilesUnder(source).filter((path) => readFileSync(path, "utf8").includes("analysis.html"));
    expect(naming.map((path) => relative(source, path))).toEqual(["routes.ts"]);
    expect(readFileSync(resolve(webRoot, "vite.config.ts"), "utf8")).toMatch(/analysis: resolve\(webRoot, "analysis\.html"\)/);
  });
});
