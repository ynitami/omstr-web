import { expect, test, type Page } from "@playwright/test";
import {
  addGpx,
  analysisRoot,
  chooseCandidate,
  clickMap,
  confirmSequenceWithout,
  controlAt,
  dragMap,
  expected,
  farGpx,
  importAnalysisProject,
  judgedAlignment,
  judgedPassages,
  legRows,
  missedGpx,
  offsetCorrection,
  openAnalysis,
  overlayKinds,
  pagePoint,
  passageCorrection,
  runGpx,
  selectLeg,
  sequenceCodes,
  sequenceElapsed,
  shiftedGpx,
  showOnMap,
  showOverview,
  storedPlan,
  storedRunIds,
  storedRunJson,
  trackLegs,
  waitAnalysisIdle,
  waitAnalysisReady,
  zoomInAt,
  type ExpectedPassage,
  type JudgedPassage,
  type MapPoint,
  type StoredRunJson,
} from "./support/analysisPage.ts";
import { collectPageProblems } from "./support/pageProblems.ts";
import { launchProjects, skipWithoutOpfs, writeOpfsFiles, type ProjectsWindow } from "./support/projects.ts";

const PASSAGE_TOLERANCE_S = 1;
const ELAPSED = /^\d+:\d\d$/;
const NO_PASSAGE = "通過が取れていません";
const MISSED_LABEL = "取れなかった";
const OFFSET_NOTE = "線を 1 つ決めると、ずれを直せます。";
const DRAG_STEP_MM = 3;
const PLANNED_LEG = `${expected.oneLeg.from}-${expected.oneLeg.to}`;

type Opened = { window: ProjectsWindow; page: Page; id: string; runId: string };

function seconds(time: string): number {
  return Date.parse(time) / 1000;
}

function direction(metres: number, positive: string, negative: string): string | null {
  const whole = Math.round(Math.abs(metres));
  return whole === 0 ? null : `${metres > 0 ? positive : negative}に ${whole} m`;
}

function offsetWords(source: "estimated" | "manual" | "none", rightM: number, upM: number): string {
  const parts = [direction(rightM, "右", "左"), direction(upM, "上", "下")].filter((part): part is string => part !== null);
  const amount = parts.length === 0 ? "ずれなし" : parts.join("・");
  if (source === "manual") return `手で直した: ${amount}`;
  return source === "none" || parts.length === 0 ? "ずれなし" : `自動: ${amount}`;
}

function courseLegKeys(): string[] {
  const codes = expected.sequence;
  return codes.slice(1).map((code, index) => `${codes[index]}-${code}`);
}

function firstCandidateOf(legKey: string): string {
  const leg = expected.candidates.find((candidate) => candidate.legKey === legKey);
  expect(leg, `${legKey} の候補`).toBeDefined();
  return leg!.kinds[0].kind;
}

function runJsonPath(id: string, runId: string): string {
  return `omstr/projects/${id}/runs/${runId}/run.json`;
}

async function writeRunJson(page: Page, id: string, runId: string, json: Record<string, unknown>): Promise<void> {
  await writeOpfsFiles(page, { [runJsonPath(id, runId)]: new TextEncoder().encode(`${JSON.stringify(json, null, 2)}\n`) });
}

async function reopen(page: Page): Promise<void> {
  await page.reload();
  await waitAnalysisReady(page);
}

async function openWith(playwright: Parameters<typeof launchProjects>[0], browserName: string, label: string, gpx: Uint8Array, fileName: string): Promise<Opened> {
  const window = await launchProjects(playwright, browserName, label);
  await skipWithoutOpfs(window.page, browserName);
  const id = await importAnalysisProject(window.page);
  const page = await openAnalysis(window, id);
  await addGpx(page, expected.courseId, fileName, gpx);
  await expect(analysisRoot(page)).toHaveAttribute("data-phase", "sequence");
  const [runId] = await storedRunIds(page, id);
  return { window, page, id, runId };
}

async function openConfirmed(playwright: Parameters<typeof launchProjects>[0], browserName: string, label: string, gpx: Uint8Array = runGpx, fileName = `${expected.runName}.gpx`): Promise<Opened> {
  const opened = await openWith(playwright, browserName, label, gpx, fileName);
  await confirmSequenceWithout(opened.page, expected.removed);
  return opened;
}

async function expectEditingMode(page: Page, mode: "offset" | "passage" | ""): Promise<void> {
  await expect(analysisRoot(page)).toHaveAttribute("data-editing", mode);
  await waitAnalysisIdle(page);
}

function expectPassagesNear(actual: JudgedPassage[], wanted: ExpectedPassage[], label: string): void {
  expect(actual.map((passage) => passage.code), label).toEqual(wanted.map((passage) => passage.code));
  for (const [index, passage] of wanted.entries()) {
    const time = actual[index].time;
    expect(time, `${label}: ${passage.code} の通過`).not.toBeNull();
    expect(Math.abs(seconds(time!) - seconds(passage.time)), `${label}: ${passage.code} の ${time} と ${passage.time}`).toBeLessThanOrEqual(PASSAGE_TOLERANCE_S);
  }
}

function isOff(actual: JudgedPassage[], wanted: ExpectedPassage[]): boolean {
  return wanted.some((passage, index) => actual[index]?.time == null || Math.abs(seconds(actual[index].time) - seconds(passage.time)) > PASSAGE_TOLERANCE_S);
}

async function rowOf(page: Page, legKey: string): Promise<{ from: string; to: string; time: string; marks: string[] }> {
  const row = page.locator(`[data-testid=leg-row][data-leg-key="${legKey}"]`);
  return {
    from: (await row.getAttribute("data-from-passage")) ?? "",
    to: (await row.getAttribute("data-to-passage")) ?? "",
    time: (await row.locator(".time").textContent()) ?? "",
    marks: await row.getByTestId("passage-mark").allTextContents(),
  };
}

async function enterOffsetEditing(page: Page): Promise<void> {
  await showOverview(page);
  await page.getByTestId("edit-offset").click();
  await expectEditingMode(page, "offset");
}

async function dragTrackBy(page: Page, dragMm: MapPoint, metresPerMm: number): Promise<void> {
  const start = (await offsetCorrection(page))!.dragMm;
  const goal = { x: start.x + dragMm.x, y: start.y + dragMm.y };
  for (;;) {
    const correction = await offsetCorrection(page);
    expect(correction?.tracks.length, "掴む軌跡").toBeGreaterThan(0);
    const left = { x: goal.x - correction!.dragMm.x, y: goal.y - correction!.dragMm.y };
    const length = Math.hypot(left.x, left.y);
    if (length * metresPerMm <= 0.5) return;
    const scale = Math.min(1, DRAG_STEP_MM / length);
    const grab = correction!.tracks[0].grab;
    await zoomInAt(page, grab, metresPerMm * 1.5);
    await dragMap(page, grab, { x: grab.x + left.x * scale, y: grab.y + left.y * scale });
    if (scale === 1) return;
  }
}

async function stored(page: Page, opened: Opened): Promise<StoredRunJson> {
  return storedRunJson(page, opened.id, opened.runId);
}

async function enterPassageEditing(page: Page, index: number): Promise<void> {
  await page.locator(`[data-testid=edit-passage][data-index="${index}"]`).click();
  await expectEditingMode(page, "passage");
}

async function clickWindowPointNear(page: Page, target: MapPoint): Promise<{ x: number; y: number; time: string }> {
  const correction = await passageCorrection(page);
  expect(correction?.points.length, "通過を直す軌跡の点").toBeGreaterThan(1);
  const nearest = correction!.points.reduce((best, point) => (Math.hypot(point.x - target.x, point.y - target.y) < Math.hypot(best.x - target.x, best.y - target.y) ? point : best));
  await clickMap(page, nearest);
  return nearest;
}

test.describe("ずれと通過の手直し", () => {
  test("自動の推定の上限より大きく平行移動した GPX は通過が外れ、軌跡を戻す向きにドラッグして決めると元の GPX の通過に 1 秒以内で戻り、自動に戻すと offset が消える", async ({ playwright, browserName }) => {
    const opened = await openConfirmed(playwright, browserName, "analysis-corrections-shifted", shiftedGpx, "shifted.gpx");
    const { page, window } = opened;
    try {
      const problems = collectPageProblems(page);
      const automatic = await judgedPassages(page);
      expect(isOff(automatic, expected.runPassages.passages), "自動のずれでは通過が取れないか時刻が外れる").toBe(true);
      const suspect = automatic.filter((passage) => passage.source === "detected" && passage.suspect);
      for (const passage of suspect) {
        const legKey = courseLegKeys()[passage.index - 1] ?? courseLegKeys()[passage.index];
        expect((await rowOf(page, legKey)).marks, `${passage.code} の疑わしい通過の印`).toContain(`${passage.code} の通過: 疑わしい`);
      }
      const alignment = await judgedAlignment(page);
      expect(alignment?.source).toBe("estimated");
      await expect(page.getByTestId("offset-state")).toHaveText(offsetWords("estimated", alignment!.rightM, alignment!.upM));

      await chooseCandidate(page, PLANNED_LEG, expected.oneLeg.candidate);
      await enterOffsetEditing(page);
      const correction = (await offsetCorrection(page))!;
      expect(correction.start).toEqual({ source: "estimated", rightM: alignment!.rightM, upM: alignment!.upM });
      expect(correction.dragMm).toEqual({ x: 0, y: 0 });
      await expect(page.getByTestId("automatic-offset")).toBeDisabled();

      const target = { rightM: expected.runPassages.offsetM.rightM - expected.shifted.shiftM.rightM, upM: expected.runPassages.offsetM.upM - expected.shifted.shiftM.upM };
      const dragMm = { x: (target.rightM - correction.start.rightM) / correction.metresPerMm, y: (target.upM - correction.start.upM) / correction.metresPerMm };
      await dragTrackBy(page, dragMm, correction.metresPerMm);
      const dragged = (await offsetCorrection(page))!;
      expect(Math.hypot(dragged.dragMm.x - dragMm.x, dragged.dragMm.y - dragMm.y) * correction.metresPerMm, "動かした量（m）").toBeLessThanOrEqual(1);

      await page.getByTestId("decide-offset").click();
      await expectEditingMode(page, "");
      expectPassagesNear(await judgedPassages(page), expected.runPassages.passages, "ずれを直したあと");
      const saved = (await stored(page, opened)).offset;
      expect(saved, "run.json の offset").toBeDefined();
      expect(Math.hypot(saved!.rightM - target.rightM, saved!.upM - target.upM)).toBeLessThanOrEqual(1);
      await expect(page.getByTestId("offset-state")).toHaveText(offsetWords("manual", saved!.rightM, saved!.upM));

      await enterOffsetEditing(page);
      expect((await offsetCorrection(page))!.start).toEqual(correction.start);
      await page.getByTestId("automatic-offset").click();
      await expectEditingMode(page, "");
      expect(await stored(page, opened)).not.toHaveProperty("offset");
      expect((await judgedAlignment(page))?.source).toBe("estimated");
      await expect(page.getByTestId("offset-state")).toHaveText(offsetWords("estimated", alignment!.rightM, alignment!.upM));
      expect(problems).toEqual([]);
    } finally {
      await window.close();
    }
  });

  test("ずれを直す場面で「やめる」と何も書かずに全体へ戻る", async ({ playwright, browserName }) => {
    const opened = await openConfirmed(playwright, browserName, "analysis-corrections-offset-cancel");
    const { page, window } = opened;
    try {
      await chooseCandidate(page, PLANNED_LEG, expected.oneLeg.candidate);
      const before = await stored(page, opened);
      await enterOffsetEditing(page);
      const correction = (await offsetCorrection(page))!;
      await dragTrackBy(page, { x: 1, y: -1 }, correction.metresPerMm);
      expect((await offsetCorrection(page))!.dragMm).not.toEqual({ x: 0, y: 0 });
      await page.getByTestId("cancel-offset").click();
      await expectEditingMode(page, "");
      await expect(page.getByTestId("leg-overview")).toBeVisible();
      expect(await stored(page, opened)).toEqual(before);
      const { offsetM } = expected.runPassages;
      await expect(page.getByTestId("offset-state")).toHaveText(offsetWords("estimated", offsetM.rightM, offsetM.upM));
    } finally {
      await window.close();
    }
  });

  test("線を決めた区間が無いとずれを直す場面に入れず、入ったら線を決めた区間の軌跡だけを描く", async ({ playwright, browserName }) => {
    const opened = await openConfirmed(playwright, browserName, "analysis-corrections-offset-tracks");
    const { page, window } = opened;
    try {
      const { offsetM } = expected.runPassages;
      await expect(page.getByTestId("offset-state")).toHaveText(offsetWords("estimated", offsetM.rightM, offsetM.upM));
      await expect(page.getByTestId("edit-offset")).toBeDisabled();
      await expect(page.getByTestId("offset-note")).toHaveText(OFFSET_NOTE);
      await page.getByTestId("edit-offset").click({ force: true });
      await expectEditingMode(page, "");
      expect(await trackLegs(page)).toEqual([]);

      await chooseCandidate(page, PLANNED_LEG, expected.oneLeg.candidate);
      await showOverview(page);
      await expect(page.getByTestId("edit-offset")).toBeEnabled();
      await expect(page.getByTestId("offset-note")).toBeHidden();
      await enterOffsetEditing(page);
      expect((await offsetCorrection(page))!.tracks.map((track) => track.legKey)).toEqual([PLANNED_LEG]);
      expect(await trackLegs(page)).toEqual([PLANNED_LEG]);
      expect((await overlayKinds(page)).filter((kind) => kind === "track")).toHaveLength(1);
      await page.getByTestId("cancel-offset").click();
      await expectEditingMode(page, "");
    } finally {
      await window.close();
    }
  });

  test("円に入らない GPX は通過が取れていないと書き、通過を直す場面で軌跡の点を押すとその時刻が passages に入って区間タイムが出て、自動に戻すと消える", async ({ playwright, browserName }) => {
    const opened = await openWith(playwright, browserName, "analysis-corrections-missed", missedGpx, "missed.gpx");
    const { page, window, id, runId } = opened;
    try {
      const problems = collectPageProblems(page);
      const added = await stored(page, opened);
      await writeRunJson(page, id, runId, { ...added, sequence: expected.sequence.map((code) => ({ code, map: null, how: null })) });
      await reopen(page);
      await expect(analysisRoot(page)).toHaveAttribute("data-phase", "legs");

      const { code, index } = expected.missed;
      const keys = courseLegKeys();
      const [before, after] = [keys[index - 1], keys[index]];
      const missingMark = `${code} の通過: 取れていません`;
      expect(await rowOf(page, before)).toEqual({ from: "detected", to: "missing", time: NO_PASSAGE, marks: [missingMark] });
      expect(await rowOf(page, after)).toEqual({ from: "missing", to: "detected", time: NO_PASSAGE, marks: [missingMark] });
      for (const key of keys.filter((key) => key !== before && key !== after)) expect((await rowOf(page, key)).time, key).toMatch(ELAPSED);

      await selectLeg(page, before);
      await expect(page.getByTestId("leg-time")).toHaveText(`区間タイム ${NO_PASSAGE}`);
      const notice = page.locator(`[data-testid=passage-notice][data-index="${index}"]`);
      await expect(notice).toHaveText(`通過を直すと、前後 2 区間（区間 ${index}: ${expected.sequence[index - 1]}→${code} と 区間 ${index + 1}: ${code}→${expected.sequence[index + 1]}）の軌跡が見えます。見たあとに線を決めると「軌跡を見て決めた」になります。`);
      await enterPassageEditing(page, index);
      expect(await trackLegs(page)).toEqual([before, after]);
      await expect(page.getByTestId("automatic-passage")).toBeDisabled();

      await page.getByTestId("cancel-passage").click();
      await expectEditingMode(page, "");
      await expect(page.getByTestId("leg-heading")).toHaveText(`区間 ${index}: ${expected.sequence[index - 1]}→${code}`);
      expect(await stored(page, opened)).not.toHaveProperty("passages");

      await enterPassageEditing(page, index);
      const picked = await clickWindowPointNear(page, controlAt(code));
      await expectEditingMode(page, "");
      await expect(page.getByTestId("leg-heading")).toHaveText(`区間 ${index}: ${expected.sequence[index - 1]}→${code}`);
      expect((await stored(page, opened)).passages).toEqual([{ index, time: picked.time }]);
      await expect(page.getByTestId("leg-time")).toHaveText(/^区間タイム \d+:\d\d$/);
      const fixed = (await judgedPassages(page))[index];
      expect([fixed.source, fixed.time]).toEqual(["manual", picked.time]);
      await showOverview(page);
      const manualMark = `${code} の通過: 手で直した`;
      expect(await rowOf(page, before)).toMatchObject({ to: "manual", marks: [manualMark] });
      expect((await rowOf(page, before)).time).toMatch(ELAPSED);
      expect((await rowOf(page, after)).time).toMatch(ELAPSED);

      await selectLeg(page, before);
      await enterPassageEditing(page, index);
      await expect(page.getByTestId("automatic-passage")).toBeEnabled();
      await page.getByTestId("automatic-passage").click();
      await expectEditingMode(page, "");
      expect(await stored(page, opened)).not.toHaveProperty("passages");
      await showOverview(page);
      expect((await rowOf(page, before)).time).toBe(NO_PASSAGE);
      expect(problems).toEqual([]);
    } finally {
      await window.close();
    }
  });

  test("円に入らない GPX の並びの案は、入らなかったコントロールを「取れなかった」の印つきでコースの順に入れ、そのまま確かめるとその通過が取れていないと出て通過を直す場面に届き、外すこともできる", async ({ playwright, browserName }) => {
    const opened = await openWith(playwright, browserName, "analysis-corrections-missed-proposal", missedGpx, "missed.gpx");
    const { page, window } = opened;
    try {
      const problems = collectPageProblems(page);
      const { code, index } = expected.missed;
      const proposalHow = (how: string) => (how === "known" ? "course" : how);
      expect(await sequenceCodes(page)).toEqual(expected.proposal.map((control) => ({ code: control.code, how: control.code === code ? "missed" : proposalHow(control.how), kept: true })));
      const missedRow = page.locator(`[data-testid=sequence-row][data-code="${code}"]`);
      await expect(missedRow.locator(".how")).toHaveText(MISSED_LABEL);
      expect(await missedRow.getAttribute("data-elapsed-s")).toBeNull();

      await missedRow.getByTestId("sequence-keep").uncheck();
      await expect(missedRow).toHaveAttribute("data-kept", "false");
      await missedRow.getByTestId("sequence-keep").check();
      await page.getByTestId("confirm-sequence").click();
      await expect(analysisRoot(page)).toHaveAttribute("data-phase", "legs");
      await waitAnalysisIdle(page);

      const sequence = (await stored(page, opened)).sequence!;
      expect(sequence.map((control) => control.code)).toEqual(expected.proposal.map((control) => control.code));
      expect(sequence[index]).toEqual({ code, map: null, how: null });
      const passage = (await judgedPassages(page))[index];
      expect([passage.code, passage.source, passage.time]).toEqual([code, "missing", null]);
      const [before, after] = [`${expected.sequence[index - 1]}-${code}`, `${code}-${expected.sequence[index + 1]}`];
      const missingMark = `${code} の通過: 取れていません`;
      expect(await rowOf(page, before)).toEqual({ from: "detected", to: "missing", time: NO_PASSAGE, marks: [missingMark] });
      expect(await rowOf(page, after)).toEqual({ from: "missing", to: "detected", time: NO_PASSAGE, marks: [missingMark] });

      await selectLeg(page, before);
      await expect(page.getByTestId("leg-time")).toHaveText(`区間タイム ${NO_PASSAGE}`);
      await enterPassageEditing(page, index);
      expect(await trackLegs(page)).toEqual([before, after]);
      await page.getByTestId("cancel-passage").click();
      await expectEditingMode(page, "");
      expect(problems).toEqual([]);
    } finally {
      await window.close();
    }
  });

  test("円に入らない GPX の並びの案で「取れなかった」コントロールを外して確かめると、そのコントロールは並びに入らない", async ({ playwright, browserName }) => {
    const opened = await openWith(playwright, browserName, "analysis-corrections-missed-dropped", missedGpx, "missed.gpx");
    const { page, window } = opened;
    try {
      const { code } = expected.missed;
      await page.locator(`[data-testid=sequence-row][data-code="${code}"] [data-testid=sequence-keep]`).uncheck();
      await confirmSequenceWithout(page, expected.removed);
      const sequence = (await stored(page, opened)).sequence!;
      expect(sequence.map((control) => control.code)).toEqual(expected.sequence.filter((control) => control !== code));
      expect((await judgedPassages(page)).map((passage) => passage.code)).toEqual(expected.sequence.filter((control) => control !== code));
    } finally {
      await window.close();
    }
  });

  test("通過を直す場面に入った前後の区間は、あとで線を決めると軌跡を見て決めた（trackHidden: false）になり、地図のコントロールからも入れる", async ({ playwright, browserName }) => {
    const opened = await openConfirmed(playwright, browserName, "analysis-corrections-seen");
    const { page, window, id } = opened;
    try {
      const keys = courseLegKeys();
      const index = 2;
      const [before, after, away] = [keys[index - 1], keys[index], keys[index + 2]];
      await selectLeg(page, before);
      await enterPassageEditing(page, index);
      expect(await trackLegs(page)).toEqual([before, after]);
      await page.getByTestId("cancel-passage").click();
      await expectEditingMode(page, "");
      for (const legKey of [before, after, away]) await chooseCandidate(page, legKey, firstCandidateOf(legKey));
      const legs = (await storedPlan(page, id))!.legs;
      const hidden = (legKey: string) => legs.find((leg) => `${leg.from as string}-${leg.to as string}` === legKey)?.trackHidden;
      expect([hidden(before), hidden(after), hidden(away)]).toEqual([false, false, true]);

      await showOverview(page);
      const control = expected.sequence[index + 2];
      await clickMap(page, controlAt(control));
      await expect(page.getByTestId("correction")).toBeVisible();
      await expect(page.getByTestId("leg-detail")).toBeHidden();
      await expect(page.getByTestId("control-heading")).toHaveText(`${control} の通過`);
      await expect(page.getByTestId("passage-state")).toHaveText(`${control} の通過: 取れています`);
      await expect(page.getByTestId("passage-notice")).toContainText(`前後 2 区間（区間 ${index + 2}: `);
      await enterPassageEditing(page, index + 2);
      expect(await trackLegs(page)).toEqual([keys[index + 1], keys[index + 2]]);
      await page.getByTestId("cancel-passage").click();
      await expectEditingMode(page, "");
      await expect(page.getByTestId("control-heading")).toHaveText(`${control} の通過`);
      await page.getByTestId("back-to-overview").click();
      await expect(page.getByTestId("leg-overview")).toBeVisible();
    } finally {
      await window.close();
    }
  });

  test("並びを確かめ直すと手で直した通過が消え、ずれは残り、やめると何も変えない", async ({ playwright, browserName }) => {
    const opened = await openConfirmed(playwright, browserName, "analysis-corrections-review");
    const { page, window, id, runId } = opened;
    try {
      const confirmed = await stored(page, opened);
      const fixed = expected.runPassages.passages[2];
      const offset = { rightM: 9, upM: 7 };
      const seen = courseLegKeys().slice(0, 2);
      await writeRunJson(page, id, runId, { ...confirmed, offset, passages: [{ index: fixed.index, time: fixed.time }], trackSeenLegs: seen });
      await reopen(page);
      await expect(analysisRoot(page)).toHaveAttribute("data-phase", "legs");
      await expect(page.getByTestId("offset-state")).toHaveText("手で直した: 右に 9 m・上に 7 m");
      expect((await rowOf(page, courseLegKeys()[1])).marks).toEqual([`${fixed.code} の通過: 手で直した`]);
      const written = await stored(page, opened);

      await page.getByTestId("review-sequence").click();
      await waitAnalysisIdle(page);
      await expect(analysisRoot(page)).toHaveAttribute("data-phase", "sequence");
      await page.getByTestId("cancel-review").click();
      await expect(analysisRoot(page)).toHaveAttribute("data-phase", "legs");
      expect(await stored(page, opened)).toEqual(written);

      await page.getByTestId("review-sequence").click();
      await waitAnalysisIdle(page);
      await confirmSequenceWithout(page, expected.removed);
      const reviewed = await stored(page, opened);
      expect(written.trackSeenLegs).toEqual(seen);
      expect(reviewed).not.toHaveProperty("passages");
      expect(reviewed).not.toHaveProperty("trackSeenLegs");
      expect(reviewed.offset).toEqual(offset);
      await expect(page.getByTestId("offset-state")).toHaveText("手で直した: 右に 9 m・上に 7 m");
      expect((await rowOf(page, courseLegKeys()[1])).marks).toEqual([]);
    } finally {
      await window.close();
    }
  });

  test("offset と passages の無い前の形の run.json が読め、null は自動として読み、形の違う欄の走りは読めない走りになる", async ({ playwright, browserName }) => {
    const opened = await openConfirmed(playwright, browserName, "analysis-corrections-old-run");
    const { page, window, id, runId } = opened;
    try {
      const confirmed = await stored(page, opened);
      const old = { runVersion: confirmed.runVersion, name: confirmed.name, courseId: confirmed.courseId, addedAt: confirmed.addedAt, sequence: confirmed.sequence };
      const { offsetM } = expected.runPassages;
      for (const json of [old, { ...old, offset: null }, { ...old, passages: null }, { ...old, trackSeenLegs: null }]) {
        await writeRunJson(page, id, runId, json);
        await reopen(page);
        await expect(analysisRoot(page)).toHaveAttribute("data-phase", "legs");
        await expect(page.getByTestId("runs-note")).toHaveText("");
        await expect(page.getByTestId("offset-state")).toHaveText(offsetWords("estimated", offsetM.rightM, offsetM.upM));
        expect((await legRows(page)).map((row) => row.legKey)).toEqual(courseLegKeys());
      }
      for (const json of [{ ...old, offset: { rightM: "5", upM: 0 } }, { ...old, passages: [{ index: -1, time: "2026-11-12T01:18:59Z" }] }, { ...old, trackSeenLegs: [1] }]) {
        await writeRunJson(page, id, runId, json);
        await reopen(page);
        await expect(page.getByTestId("runs-note")).toHaveText("読めない走りが 1 本あります。");
      }
    } finally {
      await window.close();
    }
  });
});

test.describe("隣が取れていない通過と、通過が外れた区間のずれ", () => {
  test("隣の通過が欠けたコントロールで通過を直す場面に入ると、描いた区間がすべて知らせに出て、あとで線を決めるとその区間はどれも trackHidden: false になる", async ({ playwright, browserName }) => {
    const opened = await openConfirmed(playwright, browserName, "analysis-corrections-wide-window", missedGpx, "missed.gpx");
    const { page, window, id } = opened;
    try {
      expect((await stored(page, opened)).sequence).toEqual(expected.sequence.map((code) => ({ code, map: null, how: null })));

      const keys = courseLegKeys();
      const missed = expected.missed.index;
      const index = missed - 1;
      const reached = [keys[index - 1], keys[index], keys[index + 1]];
      const names = reached.map((legKey) => `区間 ${keys.indexOf(legKey) + 1}: ${legKey.replace("-", "→")}`);
      await selectLeg(page, keys[index - 1]);
      const notice = page.locator(`[data-testid=passage-notice][data-index="${index}"]`);
      await expect(notice).toHaveText(`通過を直すと、前後 3 区間（${names[0]}、${names[1]} と ${names[2]}）の軌跡が見えます。見たあとに線を決めると「軌跡を見て決めた」になります。`);
      await enterPassageEditing(page, index);
      expect((await passageCorrection(page))!.legKeys).toEqual(reached);
      expect(await trackLegs(page)).toEqual(reached);
      await page.getByTestId("cancel-passage").click();
      await expectEditingMode(page, "");

      const away = keys[keys.length - 1];
      for (const legKey of [...reached, away]) await chooseCandidate(page, legKey, firstCandidateOf(legKey));
      const legs = (await storedPlan(page, id))!.legs;
      const hidden = (legKey: string) => legs.find((leg) => `${leg.from as string}-${leg.to as string}` === legKey)?.trackHidden;
      expect(reached.map(hidden), "見た区間").toEqual([false, false, false]);
      expect(hidden(away), "見ていない区間").toBe(true);
    } finally {
      await window.close();
    }
  });

  test("線を決めた区間の通過まで外れるほどずらした走りでも、ずれを直す場面に軌跡が描かれ、ドラッグして決めると通過が戻る", async ({ playwright, browserName }) => {
    const opened = await openConfirmed(playwright, browserName, "analysis-corrections-far");
    const { page, window, id } = opened;
    try {
      const problems = collectPageProblems(page);
      await chooseCandidate(page, PLANNED_LEG, expected.oneLeg.candidate);
      const before = await storedRunIds(page, id);
      await addGpx(page, expected.courseId, expected.far.gpx, farGpx);
      await expect(analysisRoot(page)).toHaveAttribute("data-phase", "sequence");
      const farId = (await storedRunIds(page, id)).find((runId) => !before.includes(runId))!;
      const far = { ...opened, runId: farId };
      await writeRunJson(page, id, farId, { ...(await stored(page, far)), sequence: expected.sequence.map((code) => ({ code, map: null, how: null })) });
      await reopen(page);
      await expect(analysisRoot(page)).toHaveAttribute("data-phase", "legs");
      await expect(page.getByTestId("run-problem")).toHaveText("");
      await expect(page.getByTestId("untimed-notice")).toBeVisible();
      expect((await judgedPassages(page)).map((passage) => passage.code)).toEqual(expected.sequence);
      const farAlignment = (await judgedAlignment(page))!;
      await expect(page.getByTestId("offset-state")).toHaveText(offsetWords(farAlignment.source, farAlignment.rightM, farAlignment.upM));
      await expect(page.getByTestId("edit-offset")).toBeEnabled();
      await expect(page.getByTestId("offset-note")).toBeHidden();

      await page.getByTestId("edit-offset").click();
      await expectEditingMode(page, "offset");
      const correction = (await offsetCorrection(page))!;
      expect(correction.start).toEqual({ source: "none", rightM: 0, upM: 0 });
      expect(correction.tracks.map((track) => track.legKey)).toEqual([PLANNED_LEG]);
      expect(correction.tracks[0].count).toBeGreaterThan(1);
      expect(await trackLegs(page)).toEqual([PLANNED_LEG]);

      const target = { rightM: expected.runPassages.offsetM.rightM - expected.far.shiftM.rightM, upM: expected.runPassages.offsetM.upM - expected.far.shiftM.upM };
      const dragMm = { x: (target.rightM - correction.start.rightM) / correction.metresPerMm, y: (target.upM - correction.start.upM) / correction.metresPerMm };
      await dragTrackBy(page, dragMm, correction.metresPerMm);
      const dragged = (await offsetCorrection(page))!;
      expect(Math.hypot(dragged.dragMm.x - dragMm.x, dragged.dragMm.y - dragMm.y) * correction.metresPerMm, "動かした量（m）").toBeLessThanOrEqual(1);

      await page.getByTestId("decide-offset").click();
      await expectEditingMode(page, "");
      await expect(page.getByTestId("run-problem")).toHaveText("");
      await expect(page.getByTestId("untimed-notice")).toBeHidden();
      expectPassagesNear(await judgedPassages(page), expected.runPassages.passages, "ずれを直したあと");
      const saved = (await stored(page, far)).offset;
      expect(saved, "run.json の offset").toBeDefined();
      expect(Math.hypot(saved!.rightM - target.rightM, saved!.upM - target.upM)).toBeLessThanOrEqual(1);
      expect(problems).toEqual([]);
    } finally {
      await window.close();
    }
  });
});

test.describe("ずれと通過の手直しの地図", () => {
  test("ずれを直す間は区間を押しても選ばない", async ({ playwright, browserName }) => {
    const opened = await openConfirmed(playwright, browserName, "analysis-corrections-no-pick");
    const { page, window } = opened;
    try {
      await chooseCandidate(page, PLANNED_LEG, expected.oneLeg.candidate);
      await enterOffsetEditing(page);
      const [from, to] = [controlAt(expected.sequence[3]), controlAt(expected.sequence[4])];
      const middle = { x: (from.x + to.x) / 2, y: (from.y + to.y) / 2 };
      await showOnMap(page, [middle]);
      const at = await pagePoint(page, middle);
      await page.mouse.click(at.x, at.y);
      await waitAnalysisIdle(page);
      await expect(analysisRoot(page)).toHaveAttribute("data-editing", "offset");
      await expect(page.getByTestId("leg-detail")).toBeHidden();
    } finally {
      await window.close();
    }
  });
});

test.describe("並びの案のずれ、区間タイムの出ない走り、見た区間の残し方", () => {
  test("手でずれを直したあと並びを確かめ直すと、手のずれを当てた並びの案になる", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "analysis-corrections-review-offset");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const id = await importAnalysisProject(window.page);
      const page = await openAnalysis(window, id);
      await addGpx(page, expected.courseId, `${expected.runName}.gpx`, runGpx);
      await expect(analysisRoot(page)).toHaveAttribute("data-phase", "sequence");
      const original = await sequenceElapsed(page);
      const [originalId] = await storedRunIds(page, id);

      await addGpx(page, expected.courseId, "shifted.gpx", shiftedGpx);
      await expect(analysisRoot(page)).toHaveAttribute("data-phase", "sequence");
      const automatic = await sequenceElapsed(page);
      const near = (proposal: typeof original) =>
        proposal.length === original.length &&
        proposal.every((control, index) => {
          const [time, originalTime] = [control.elapsedS, original[index].elapsedS];
          return control.code === original[index].code && control.how === original[index].how && time !== null && originalTime !== null && Math.abs(time - originalTime) <= PASSAGE_TOLERANCE_S;
        });
      expect(near(automatic), "自動のずれでは案の時刻が外れる").toBe(false);
      await confirmSequenceWithout(page, expected.removed);
      const shiftedId = (await storedRunIds(page, id)).find((runId) => runId !== originalId)!;
      const shifted = { window, page, id, runId: shiftedId };

      const target = { rightM: expected.runPassages.offsetM.rightM - expected.shifted.shiftM.rightM, upM: expected.runPassages.offsetM.upM - expected.shifted.shiftM.upM };
      await writeRunJson(page, id, shiftedId, { ...(await stored(page, shifted)), offset: target });
      await reopen(page);
      await expect(analysisRoot(page)).toHaveAttribute("data-phase", "legs");
      await expect(page.getByTestId("offset-state")).toHaveText(offsetWords("manual", target.rightM, target.upM));

      await page.getByTestId("review-sequence").click();
      await waitAnalysisIdle(page);
      await expect(analysisRoot(page)).toHaveAttribute("data-phase", "sequence");
      const reviewed = await sequenceElapsed(page);
      expect(near(reviewed), `手のずれを当てた案 ${JSON.stringify(reviewed)} と元の走りの案 ${JSON.stringify(original)}`).toBe(true);
    } finally {
      await window.close();
    }
  });

  test("区間タイムが 1 つも出ない走りでも、知らせと通過の一覧とずれの行を出し、一覧のコントロールから通過を直せる", async ({ playwright, browserName }) => {
    const opened = await openWith(playwright, browserName, "analysis-corrections-untimed", farGpx, expected.far.gpx);
    const { page, window, id, runId } = opened;
    try {
      const problems = collectPageProblems(page);
      await writeRunJson(page, id, runId, { ...(await stored(page, opened)), sequence: expected.sequence.map((code) => ({ code, map: null, how: null })) });
      await reopen(page);
      await expect(analysisRoot(page)).toHaveAttribute("data-phase", "legs");
      await expect(page.getByTestId("run-problem")).toHaveText("");
      await expect(page.getByTestId("untimed-notice")).toBeVisible();
      await expect(page.getByTestId("offset-row")).toBeVisible();
      const alignment = (await judgedAlignment(page))!;
      await expect(page.getByTestId("offset-state")).toHaveText(offsetWords(alignment.source, alignment.rightM, alignment.upM));
      for (const leg of await legRows(page)) expect(leg.timeS, leg.legKey).toBeNull();

      const passages = await judgedPassages(page);
      expect(passages.map((passage) => passage.code)).toEqual(expected.sequence);
      const rows = page.getByTestId("passage-row");
      await expect(rows).toHaveCount(expected.sequence.length);
      const stateOf = (passage: JudgedPassage) => (passage.source === "detected" ? (passage.suspect ? "suspect" : "detected") : passage.source);
      expect(await rows.evaluateAll((items) => items.map((item) => (item as HTMLElement).dataset.state))).toEqual(passages.map(stateOf));

      const { code, index } = expected.missed;
      await page.locator(`[data-testid=passage-row][data-index="${index}"]`).click();
      await expect(page.getByTestId("control-heading")).toHaveText(`${code} の通過`);
      await expect(page.locator(`[data-testid=passage-notice][data-index="${index}"]`)).toBeVisible();
      await enterPassageEditing(page, index);
      const correction = (await passageCorrection(page))!;
      expect(await trackLegs(page)).toEqual(correction.legKeys);
      const picked = await clickWindowPointNear(page, controlAt(code));
      await expectEditingMode(page, "");
      expect((await stored(page, opened)).passages).toEqual([{ index, time: picked.time }]);
      const fixed = (await judgedPassages(page))[index];
      expect([fixed.source, fixed.time]).toEqual(["manual", picked.time]);
      await expect(page.getByTestId("control-heading")).toHaveText(`${code} の通過`);
      await expect(page.getByTestId("passage-state")).toHaveText(`${code} の通過: 手で直した`);
      expect(problems).toEqual([]);
    } finally {
      await window.close();
    }
  });

  test("通過を直す場面で見た区間は run.json に残り、読み直してから線を決めても軌跡を見て決めた（trackHidden: false）になる", async ({ playwright, browserName }) => {
    const opened = await openConfirmed(playwright, browserName, "analysis-corrections-seen-reopened");
    const { page, window, id } = opened;
    try {
      const keys = courseLegKeys();
      const index = 2;
      const [before, after, away] = [keys[index - 1], keys[index], keys[index + 2]];
      await selectLeg(page, before);
      await enterPassageEditing(page, index);
      await page.getByTestId("cancel-passage").click();
      await expectEditingMode(page, "");
      expect((await stored(page, opened)).trackSeenLegs).toEqual([before, after]);

      await reopen(page);
      await expect(analysisRoot(page)).toHaveAttribute("data-phase", "legs");
      for (const legKey of [before, after, away]) await chooseCandidate(page, legKey, firstCandidateOf(legKey));
      const legs = (await storedPlan(page, id))!.legs;
      const hidden = (legKey: string) => legs.find((leg) => `${leg.from as string}-${leg.to as string}` === legKey)?.trackHidden;
      expect([hidden(before), hidden(after), hidden(away)]).toEqual([false, false, true]);
    } finally {
      await window.close();
    }
  });
});
