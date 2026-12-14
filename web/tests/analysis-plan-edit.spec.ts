import { expect, test, type Page } from "@playwright/test";
import {
  addGpx,
  analysisDrawn,
  candidatePointCount,
  candidatePoints,
  clickMap,
  confirmSequenceWithout,
  controlAt,
  dragMap,
  editingShape,
  expectEditing,
  expectNear,
  expectResult,
  expected,
  importAnalysisProject,
  legTable,
  mapCentre,
  openAnalysis,
  overlayKinds,
  runGpx,
  selectLeg,
  storedPlan,
  trackLegs,
  waitAnalysisIdle,
  type EditingShape,
  type MapPoint,
} from "./support/analysisPage.ts";
import { collectPageProblems } from "./support/pageProblems.ts";
import { launchProjects, readOpfsFile, skipWithoutOpfs, testing, type ProjectsWindow } from "./support/projects.ts";

const PLACING_TOLERANCE_MM = 0.15;
const DRAG_TOLERANCE_MM = 0.3;
const EXPECTED_TOLERANCE_S = 1;
const SHAPE_KINDS = ["analysis-shape-line", "analysis-shape-bend"];

type Opened = { window: ProjectsWindow; page: Page; id: string };

async function openConfirmedRun(playwright: Parameters<typeof launchProjects>[0], browserName: string, label: string, planJson?: string): Promise<Opened> {
  const window = await launchProjects(playwright, browserName, label);
  await skipWithoutOpfs(window.page, browserName);
  const id = await importAnalysisProject(window.page);
  if (planJson !== undefined) await testing(window.page, "writePlan", id, planJson);
  const page = await openAnalysis(window, id);
  await addGpx(page, expected.courseId, `${expected.runName}.gpx`, runGpx);
  await confirmSequenceWithout(page, expected.removed);
  return { window, page, id };
}

async function shapeNow(page: Page): Promise<EditingShape> {
  const shape = await editingShape(page);
  expect(shape, "直している形がある").not.toBeNull();
  return shape!;
}

function bendsOf(shape: EditingShape): MapPoint[] {
  return shape.anchors.filter((anchor) => !anchor.end).map(({ x, y }) => ({ x, y }));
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

async function decide(page: Page): Promise<void> {
  await page.getByTestId("decide-line").click();
  await expectEditing(page, "");
  await waitAnalysisIdle(page);
}

test.describe("プランを直す・描く", () => {
  test("自分で描いた線が how: drawn でプランに入り、区間の表の見込みが描いた線の値になって最も走りやすい線の値から変わる", async ({ playwright, browserName }) => {
    const { window, page, id } = await openConfirmedRun(playwright, browserName, "analysis-plan-drawn");
    try {
      const problems = collectPageProblems(page);
      const { from, to, placed, result } = expected.drawnLeg;
      const legKey = `${from}-${to}`;
      await selectLeg(page, legKey);
      await page.getByTestId("draw-line").click();
      await expectEditing(page, "draw");
      for (const point of placed) await clickMap(page, point);
      const shape = await shapeNow(page);
      expect(shape.placed).toBe(placed.length);
      const bends = bendsOf(shape);
      expect(bends).toHaveLength(placed.length);
      for (const [index, point] of placed.entries()) expectNear(bends[index], point, PLACING_TOLERANCE_MM, `置いた点 ${index}`);
      expect(shape.anchors.every((anchor) => !anchor.smooth)).toBe(true);
      expect(await overlayKinds(page)).not.toContain("track");

      await decide(page);
      const leg = await storedLeg(page, id, from, to);
      expect(leg).toMatchObject({ how: "drawn", when: "after", trackHidden: true });
      expect("candidate" in leg).toBe(false);
      expect(leg.shape).toBeTruthy();
      const points = leg.points as MapPoint[];
      expect(points[0]).toEqual(controlAt(from));
      expect(points.at(-1)).toEqual(controlAt(to));

      const row = page.locator(`[data-testid=leg-table-row][data-leg-key="${legKey}"]`);
      await expect(row).toHaveAttribute("data-line-label", "自分で描いた線");
      await expect(row).toHaveAttribute("data-how", "drawn");
      await expect(row).toHaveAttribute("data-when", "after");
      await expect(row.locator("td").nth(1)).toHaveText("自分で描いた線");
      const drawnRow = (await legTable(page)).find((candidate) => candidate.legKey === legKey)!;
      const wanted = result.legs.find((candidate) => candidate.legKey === legKey)!;
      const easiest = expected.oneLeg.result.legs.find((candidate) => candidate.legKey === legKey)!;
      expect(drawnRow.candidate).toBeNull();
      expect(Math.abs(drawnRow.expectedS! - wanted.expectedS), `描いた線の見込み ${drawnRow.expectedS} と ${wanted.expectedS}`).toBeLessThanOrEqual(EXPECTED_TOLERANCE_S);
      expect(Math.abs(drawnRow.expectedS! - easiest.expectedS), `描いた線の見込み ${drawnRow.expectedS} と最も走りやすい線の ${easiest.expectedS}`).toBeGreaterThan(EXPECTED_TOLERANCE_S);
      expect(problems).toEqual([]);
    } finally {
      await window.close();
    }
  });

  test("描く間は押すと点が増え、ドラッグでは点が増えずに地図が動き、1 つ戻すで最後の点が消え、別の区間に移ると描きかけを捨てる", async ({ playwright, browserName }) => {
    const { window, page, id } = await openConfirmedRun(playwright, browserName, "analysis-plan-drawing");
    try {
      const legKey = `${expected.drawnLeg.from}-${expected.drawnLeg.to}`;
      const first = { x: 110, y: -6 };
      const second = { x: 120, y: -6 };
      const planBefore = await planText(page, id);
      await selectLeg(page, legKey);
      await page.getByTestId("draw-line").click();
      await expectEditing(page, "draw");
      await expect(page.getByTestId("undo-point")).toBeDisabled();

      await clickMap(page, first);
      expect((await shapeNow(page)).placed).toBe(1);
      await expect(page.getByTestId("undo-point")).toBeEnabled();

      const centreBefore = await mapCentre(page);
      await dragMap(page, { x: 118, y: -14 }, { x: 124, y: -10 });
      const afterPan = await shapeNow(page);
      expect(afterPan.placed).toBe(1);
      expect(afterPan.mode).toBe("draw");
      expectNear(bendsOf(afterPan)[0], first, PLACING_TOLERANCE_MM, "動かしても置いた点はそのまま");
      const centreAfter = await mapCentre(page);
      expect(Math.hypot(centreAfter.x - centreBefore.x, centreAfter.y - centreBefore.y), "地図が動いた").toBeGreaterThan(1);

      await clickMap(page, second);
      const two = await shapeNow(page);
      expect(two.placed).toBe(2);
      expect(bendsOf(two)).toHaveLength(2);
      expectNear(bendsOf(two)[1], second, PLACING_TOLERANCE_MM, "2 つ目の点");
      const kinds = await overlayKinds(page);
      for (const kind of SHAPE_KINDS) expect(kinds).toContain(kind);
      expect(kinds).not.toContain("track");
      expect(await trackLegs(page)).toEqual([]);

      await page.getByTestId("undo-point").click();
      await analysisDrawn(page);
      const undone = await shapeNow(page);
      expect(undone.placed).toBe(1);
      expect(bendsOf(undone)).toHaveLength(1);
      expectNear(bendsOf(undone)[0], first, PLACING_TOLERANCE_MM, "残った点");

      const otherLeg = expected.sequence.slice(1).map((code, index) => `${expected.sequence[index]}-${code}`).find((key) => key !== legKey)!;
      await selectLeg(page, otherLeg);
      await expectEditing(page, "");
      expect(await editingShape(page)).toBeNull();
      await selectLeg(page, legKey);
      await expectEditing(page, "");
      expect(await editingShape(page)).toBeNull();
      await expect(page.getByTestId("draw-line")).toBeVisible();
      expect(await overlayKinds(page)).not.toContain("analysis-shape-line");
      expect(await planText(page, id)).toBe(planBefore);
    } finally {
      await window.close();
    }
  });

  test("描く間は線の上からドラッグしても線は曲がらずに地図が動き、置いた点はドラッグで動いて描くまま 1 つ戻すが使える", async ({ playwright, browserName }) => {
    const { window, page } = await openConfirmedRun(playwright, browserName, "analysis-plan-drawing-drag");
    try {
      const legKey = `${expected.drawnLeg.from}-${expected.drawnLeg.to}`;
      const first = { x: 110, y: -6 };
      const end = controlAt(expected.drawnLeg.to);
      const onLine = { x: (first.x + end.x) / 2, y: (first.y + end.y) / 2 };
      await selectLeg(page, legKey);
      await page.getByTestId("draw-line").click();
      await expectEditing(page, "draw");
      await clickMap(page, first);
      const placed = await shapeNow(page);
      expect(placed.placed).toBe(1);
      expect(placed.handles).toEqual([]);

      const centreBefore = await mapCentre(page);
      await dragMap(page, onLine, { x: onLine.x + 4, y: onLine.y + 6 });
      const afterLineDrag = await shapeNow(page);
      expect(afterLineDrag.mode).toBe("draw");
      expect(afterLineDrag.placed).toBe(1);
      expect(bendsOf(afterLineDrag)).toHaveLength(1);
      expectNear(bendsOf(afterLineDrag)[0], first, PLACING_TOLERANCE_MM, "線の上からのドラッグでも置いた点はそのまま");
      expect(afterLineDrag.handles).toEqual([]);
      await expectEditing(page, "draw");
      const centreAfter = await mapCentre(page);
      expect(Math.hypot(centreAfter.x - centreBefore.x, centreAfter.y - centreBefore.y), "地図が動いた").toBeGreaterThan(1);

      const moved = { x: first.x + 2, y: first.y - 4 };
      await dragMap(page, first, moved);
      const afterPointDrag = await shapeNow(page);
      expect(afterPointDrag.mode).toBe("draw");
      expect(afterPointDrag.placed).toBe(1);
      expect(bendsOf(afterPointDrag)).toHaveLength(1);
      expectNear(bendsOf(afterPointDrag)[0], moved, DRAG_TOLERANCE_MM, "ドラッグで動いた点");
      await expectEditing(page, "draw");
      await expect(page.getByTestId("undo-point")).toBeEnabled();

      await page.getByTestId("undo-point").click();
      await analysisDrawn(page);
      const undone = await shapeNow(page);
      expect(undone.mode).toBe("draw");
      expect(undone.placed).toBe(0);
      expect(bendsOf(undone)).toHaveLength(0);
    } finally {
      await window.close();
    }
  });

  test("候補を直す: そのまま決めると chosen で、曲げ点をドラッグして決めると元の候補を残した edited になる", async ({ playwright, browserName }) => {
    const { window, page, id } = await openConfirmedRun(playwright, browserName, "analysis-plan-edit-candidate");
    try {
      await selectLeg(page, "61-62");
      const straightPoints = await candidatePointCount(page, "61-62", "straight");
      const offeredStraight = await candidatePoints(page, "61-62", "straight");
      await page.locator('[data-testid=candidate-edit][data-kind="straight"]').click();
      await expectEditing(page, "edit");
      const fitted = await shapeNow(page);
      expect(straightPoints).not.toBeNull();
      expect(bendsOf(fitted).length).toBeLessThan(straightPoints!);
      expect(fitted.anchors[0]).toMatchObject(controlAt("61"));
      expect(fitted.anchors.at(-1)).toMatchObject(controlAt("62"));
      expect(await overlayKinds(page)).toContain("analysis-shape-line");
      await decide(page);
      const chosen = await storedLeg(page, id, "61", "62");
      expect(chosen).toMatchObject({ how: "chosen", candidate: "straight", when: "after" });
      expect("shape" in chosen).toBe(false);
      expect(chosen.points).toEqual(offeredStraight);

      await selectLeg(page, "63-64");
      const lowClimbPoints = await candidatePointCount(page, "63-64", "lowClimb");
      await page.locator('[data-testid=candidate-edit][data-kind="lowClimb"]').click();
      await expectEditing(page, "edit");
      const before = await shapeNow(page);
      expect(lowClimbPoints).not.toBeNull();
      expect(bendsOf(before).length).toBeGreaterThan(0);
      expect(bendsOf(before).length).toBeLessThan(lowClimbPoints!);
      expect(before.changed).toBe(false);
      const bend = bendsOf(before)[0];
      const moved = { x: bend.x, y: bend.y + 3 };
      await dragMap(page, bend, moved);
      const after = await shapeNow(page);
      expect(after.changed).toBe(true);
      expect(bendsOf(after)).toHaveLength(bendsOf(before).length);
      expectNear(bendsOf(after)[0], moved, DRAG_TOLERANCE_MM, "動かした曲げ点");
      await decide(page);
      const edited = await storedLeg(page, id, "63", "64");
      expect(edited).toMatchObject({ how: "edited", candidate: "lowClimb", when: "after" });
      const shape = edited.shape as { segments: { end: MapPoint }[] };
      expect(shape.segments.length).toBe(bendsOf(after).length + 1);
      expectNear(shape.segments[0].end, moved, DRAG_TOLERANCE_MM, "plan.json の曲げ点");
      const row = page.locator('[data-testid=leg-table-row][data-leg-key="63-64"]');
      await expect(row).toHaveAttribute("data-how", "edited");
      await expect(row.locator("td").nth(1)).toHaveText(/を直した線$/);
    } finally {
      await window.close();
    }
  });

  test("線のドラッグで曲げ点が増え、消すと Delete で減り、なめらかと角で方向線が出入りし、方向線の端は Alt の有無で反対側が動くか決まり、端の点は動かない", async ({ playwright, browserName }) => {
    const { window, page, id } = await openConfirmedRun(playwright, browserName, "analysis-plan-handles");
    try {
      const { from, to } = expected.drawnLeg;
      const legKey = `${from}-${to}`;
      const placed = [
        { x: 110, y: -6 },
        { x: 120, y: -6 },
      ];
      await selectLeg(page, legKey);
      await page.getByTestId("draw-line").click();
      await expectEditing(page, "draw");
      for (const point of placed) await clickMap(page, point);
      expect(bendsOf(await shapeNow(page))).toHaveLength(2);
      await decide(page);
      expect(await storedLeg(page, id, from, to)).toMatchObject({ how: "drawn" });

      await page.getByTestId("edit-plan-line").click();
      await expectEditing(page, "edit");
      const reopened = await shapeNow(page);
      expect(reopened.changed).toBe(false);
      expect(reopened.anchors[0]).toMatchObject(controlAt(from));
      expect(reopened.anchors.at(-1)).toMatchObject(controlAt(to));
      const reopenedBends = bendsOf(reopened);
      expect(reopenedBends).toHaveLength(placed.length);
      for (const [index, point] of placed.entries()) expectNear(reopenedBends[index], point, PLACING_TOLERANCE_MM, `決めた線の曲げ点 ${index}`);

      const pulled = { x: 115, y: -10 };
      await dragMap(page, { x: 115, y: -6 }, pulled);
      await expectEditing(page, "edit");
      const three = bendsOf(await shapeNow(page));
      expect(three).toHaveLength(3);
      expectNear(three[1], pulled, DRAG_TOLERANCE_MM, "線から引いた曲げ点");
      await expect(page.getByTestId("undo-point")).toHaveCount(0);

      await clickMap(page, three[0]);
      expect((await shapeNow(page)).selectedBend).toBe(0);
      await page.getByTestId("remove-bend").click();
      await analysisDrawn(page);
      const two = bendsOf(await shapeNow(page));
      expect(two).toHaveLength(2);
      expectNear(two[0], three[1], 1e-9, "消したあとの 1 つ目");

      await clickMap(page, two[1]);
      expect((await shapeNow(page)).selectedBend).toBe(1);
      await page.keyboard.press("Delete");
      await analysisDrawn(page);
      const one = bendsOf(await shapeNow(page));
      expect(one).toHaveLength(1);
      expectNear(one[0], three[1], 1e-9, "Delete のあとに残った曲げ点");

      await clickMap(page, one[0]);
      const toggle = page.getByTestId("toggle-smooth");
      await expect(toggle).toHaveText("なめらか");
      expect((await shapeNow(page)).handles).toEqual([]);
      await toggle.click();
      await analysisDrawn(page);
      await expect(toggle).toHaveText("角");
      const smooth = await shapeNow(page);
      expect(smooth.anchors[1].smooth).toBe(true);
      expect(smooth.handles).toHaveLength(2);
      await toggle.click();
      await analysisDrawn(page);
      await expect(toggle).toHaveText("なめらか");
      expect((await shapeNow(page)).handles).toEqual([]);
      await toggle.click();
      await analysisDrawn(page);
      const handled = await shapeNow(page);
      expect(handled.handles).toHaveLength(2);

      const bend = handled.anchors[1];
      const grabbed = handled.handles.find((handle) => handle.segment === 1 && handle.end === "start")!;
      const opposite = handled.handles.find((handle) => handle.segment === 0 && handle.end === "end")!;
      expect(grabbed).toBeDefined();
      expect(opposite).toBeDefined();
      const pulledHandle = { x: grabbed.x + 2, y: grabbed.y - 3 };
      await dragMap(page, grabbed, pulledHandle);
      const mirrored = await shapeNow(page);
      const grabbedAfter = mirrored.handles.find((handle) => handle.segment === 1 && handle.end === "start")!;
      const oppositeAfter = mirrored.handles.find((handle) => handle.segment === 0 && handle.end === "end")!;
      expectNear(grabbedAfter, pulledHandle, DRAG_TOLERANCE_MM, "Alt なしで動かした方向線の端");
      expect(Math.hypot(oppositeAfter.x - opposite.x, oppositeAfter.y - opposite.y), "Alt なしでは反対側も動く").toBeGreaterThan(0.5);
      const cross = (grabbedAfter.x - bend.x) * (oppositeAfter.y - bend.y) - (grabbedAfter.y - bend.y) * (oppositeAfter.x - bend.x);
      const dot = (grabbedAfter.x - bend.x) * (oppositeAfter.x - bend.x) + (grabbedAfter.y - bend.y) * (oppositeAfter.y - bend.y);
      expect(Math.abs(cross), "反対側は一直線のまま").toBeLessThan(1e-6);
      expect(dot, "反対側は逆の向き").toBeLessThan(0);

      const alone = { x: grabbedAfter.x - 2, y: grabbedAfter.y + 4 };
      await dragMap(page, grabbedAfter, alone, { alt: true });
      const separated = await shapeNow(page);
      const grabbedAlone = separated.handles.find((handle) => handle.segment === 1 && handle.end === "start")!;
      const oppositeAlone = separated.handles.find((handle) => handle.segment === 0 && handle.end === "end")!;
      expectNear(grabbedAlone, alone, DRAG_TOLERANCE_MM, "Alt つきで動かした方向線の端");
      expectNear(oppositeAlone, oppositeAfter, 1e-9, "Alt つきでは反対側は動かない");

      const ends = separated.anchors.filter((anchor) => anchor.end);
      const centreBefore = await mapCentre(page);
      await dragMap(page, ends[0], { x: ends[0].x + 3, y: ends[0].y + 3 });
      const unmoved = await shapeNow(page);
      expect(unmoved.anchors.filter((anchor) => anchor.end)).toEqual(ends);
      expect(bendsOf(unmoved)).toEqual(bendsOf(separated));
      const centreAfter = await mapCentre(page);
      expect(Math.hypot(centreAfter.x - centreBefore.x, centreAfter.y - centreBefore.y), "端を掴んだドラッグは地図を動かす").toBeGreaterThan(1);
    } finally {
      await window.close();
    }
  });

  test("形の無い古いプランは判定が今までどおり出て、線を直す間は軌跡を出さずに当てはめた形を描き、決めると折れ線と軌跡に戻る", async ({ playwright, browserName }) => {
    const { from, to } = expected.oneLeg;
    const legKey = `${from}-${to}`;
    const oldPlan = `${JSON.stringify(
      { schema: "omstr-plan/1", legs: [{ from, to, how: "chosen", candidate: "easiest", when: "after", trackHidden: true, points: [controlAt(from), controlAt(to)] }] },
      null,
      2,
    )}\n`;
    const { window, page, id } = await openConfirmedRun(playwright, browserName, "analysis-plan-old", oldPlan);
    try {
      await expectResult(page, expected.oneLeg.result);
      expect(await trackLegs(page)).toEqual([legKey]);

      await selectLeg(page, legKey);
      expect(await overlayKinds(page)).toContain("track");
      await page.getByTestId("edit-plan-line").click();
      await expectEditing(page, "edit");
      const kinds = await overlayKinds(page);
      expect(kinds).not.toContain("track");
      expect(kinds).not.toContain("analysis-plan-line");
      expect(kinds).toContain("analysis-shape-line");
      expect(await trackLegs(page)).toEqual([]);
      const shape = await shapeNow(page);
      expect(shape.anchors[0]).toMatchObject(controlAt(from));
      expect(shape.anchors.at(-1)).toMatchObject(controlAt(to));
      expect(bendsOf(shape).length).toBeLessThan(2);
      expect(shape.points).toBeGreaterThanOrEqual(2);

      await decide(page);
      expect(await planText(page, id)).toBe(oldPlan);
      const back = await overlayKinds(page);
      expect(back).toContain("track");
      expect(back).toContain("analysis-plan-line");
      expect(await trackLegs(page)).toEqual([legKey]);
      await expectResult(page, expected.oneLeg.result);
    } finally {
      await window.close();
    }
  });
});
