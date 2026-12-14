import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { screensDir } from "./support/environment.ts";
import { canvasBox, chooseSlot, clickMap, drawn, enterStage, forkedRelayEvent, importProject, launchWithProject, mapState, mapView, openInEditor, pageOf, pageOfIn, type Point } from "./support/mapPage.ts";
import { launchProjects } from "./support/projects.ts";
import { anchors, arc, CURVE_LEGEND_FROM_SWIFT, legendPairs, bendsOf, distance, distanceToPath, dragFrom, expectSelection, gripProject, hoverMap, legOf, legPath, lengthOf, openGrips, pointAlong, storedProject } from "./support/legGrips.ts";
import { allLegs, chooseTolerance, escapeStep, expectedBendCounts, HALF_TRACE, LEG_31_32, pathMiddle, pressNote, sendTrace, TOLERANCE_TITLES, TOLERANCES, TRACE_31_32, TRACE_32_F } from "./support/tracing.ts";

const EMPTY: Point = { x: 20, y: -50 };
const GAP_PLACEMENT_SLACK_MM = 0.1;
const END_RIM_RADIUS_MM = 3;
const LOOP_THEN_TRACE_31_32: Point[] = [
  ...Array.from({ length: 41 }, (_, step) => {
    const angle = (2 * Math.PI * step) / 40;
    return { x: 40 - 10 + 10 * Math.cos(angle), y: -20 - 12 * Math.sin(angle) };
  }),
  ...TRACE_31_32.slice(1),
];
const MOVED_VIEW = { centre: { x: 45, y: -25 }, pointsPerMm: 6 };
const CORNER_WHERE_THE_DRAG_STARTS: Point[] = [{ x: 40, y: -20 }, { x: 45, y: -35 }, ...Array.from({ length: 21 }, (_, step) => ({ x: 50 + step, y: -21 + step / 20 }))];
const OTHER_EMPTY_POINTS: Point[] = [EMPTY, { x: 100, y: -10 }, { x: 10, y: -60 }, { x: 30, y: 5 }];
const NEEDS_LEG_OR_TRACE = "レッグを押すか、コントロールから引いてなぞってください";
const DRAG_TO_CONTINUE = "続けて引くか、Esc でやめます（コントロールを動かすときは「選ぶ」で引きます）";
const NEEDS_NEXT_CIRCLE = "次のコントロールの円まで引いてください";
const NO_NEXT_LEG = "このコントロールから出るレッグがありません";

async function openCurve(pane: Page): Promise<void> {
  await openGrips(pane);
  await chooseSlot(pane, "curve");
}

async function card(pane: Page) {
  return (await mapState(pane)).card;
}

async function undoName(pane: Page): Promise<string | null> {
  return (await mapState(pane)).undo.name;
}

async function cardRect(pane: Page): Promise<{ x: number; y: number; width: number; height: number }> {
  return (await pane.getByTestId("map-card").boundingBox())!;
}

async function pointsUnderTheCard(pane: Page, points: Point[]): Promise<Point[]> {
  if (!(await pane.getByTestId("map-card").isVisible())) return [];
  const rect = await cardRect(pane);
  const view = await mapView(pane);
  const box = await canvasBox(pane);
  return points.filter((point) => {
    const at = pageOfIn(view, box, point);
    return at.x >= rect.x && at.x <= rect.x + rect.width && at.y >= rect.y && at.y <= rect.y + rect.height;
  });
}

async function underTheCard(pane: Page, point: Point): Promise<boolean> {
  return (await pointsUnderTheCard(pane, [point])).length > 0;
}

function rimOf(centre: Point): Point[] {
  return Array.from({ length: 9 }, (_, step) => ({ x: centre.x + Math.cos((step * Math.PI) / 4) * END_RIM_RADIUS_MM, y: centre.y + Math.sin((step * Math.PI) / 4) * END_RIM_RADIUS_MM }));
}

async function emptyBesideTheCard(pane: Page): Promise<Point> {
  for (const point of OTHER_EMPTY_POINTS) if (!(await underTheCard(pane, point))) return point;
  throw new Error("every empty point is under the card");
}

async function expectedGapStarts(before: Point[], gaps: { start: number; length: number }[], after: Point[]): Promise<number[]> {
  return gaps.map((gap) => {
    const middle = pointAlong(before, gap.start + gap.length / 2);
    const along = alongNearest(after, middle);
    const length = Math.min(gap.length, lengthOf(after));
    return Math.max(0, Math.min(lengthOf(after) - length, along - length / 2));
  });
}

function tangentAlong(path: Point[], wanted: number): Point {
  const before = pointAlong(path, Math.max(0, wanted - 0.05));
  const after = pointAlong(path, wanted + 0.05);
  const length = distance(before, after);
  return { x: (after.x - before.x) / length, y: (after.y - before.y) / length };
}

function alongNearest(path: Point[], point: Point): number {
  let best = { gap: Infinity, along: 0 };
  let walked = 0;
  for (let index = 1; index < path.length; index += 1) {
    const start = path[index - 1];
    const end = path[index];
    const step = distance(start, end);
    const t = step === 0 ? 0 : Math.max(0, Math.min(1, ((point.x - start.x) * (end.x - start.x) + (point.y - start.y) * (end.y - start.y)) / (step * step)));
    const nearest = { x: start.x + (end.x - start.x) * t, y: start.y + (end.y - start.y) * t };
    const gap = distance(nearest, point);
    if (gap < best.gap) best = { gap, along: walked + step * t };
    walked += step;
  }
  return best.along;
}

async function gapEnds(pane: Page): Promise<Point[]> {
  const path = await legPath(pane, "control-31", "control-32", 256);
  const gaps = (await legOf(pane))?.gaps ?? [];
  return gaps.flatMap((gap) => [pointAlong(path, gap.start), pointAlong(path, gap.start + gap.length)]);
}

async function screenDistanceToNearest(pane: Page, drawnPoints: Point[], expected: Point): Promise<number> {
  const at = await pageOf(pane, expected);
  const all = await Promise.all(drawnPoints.map((point) => pageOf(pane, point)));
  return Math.min(...all.map((point) => distance(point, at)));
}

test.describe("なぞり", () => {
  test.describe.configure({ timeout: 120_000 });

  test("TracingToTheNextCircleReplacesTheLegAndTheCardChangesHowCloselyItFollows", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "trace-tolerance", gripProject());
    try {
      await openCurve(pane);
      const original = await allLegs(pane);
      const sent = await sendTrace(pane, TRACE_31_32);
      const expected = await expectedBendCounts(pane, LEG_31_32, sent);
      test.info().annotations.push({ type: "trace-bend-counts", description: JSON.stringify({ devicePixelRatio: await pane.evaluate(() => window.devicePixelRatio), expected }) });
      await expectSelection(pane, { kind: "leg", ...LEG_31_32 });
      expect((await card(pane))?.kind).toBe("trace");
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-trace-card.png`) });
      expect(await undoName(pane)).toBe("レッグをなぞる");
      expect(await bendsOf(pane)).toHaveLength(expected.normal);
      expect((await pathMiddle(pane)).y).toBeLessThan(-26);
      await expect(pane.getByTestId("card-title")).toHaveText("レッグ 1 → 2 をなぞった形にしました");
      await expect(pane.getByTestId("trace-tolerance-normal")).toHaveAttribute("aria-pressed", "true");

      for (const tolerance of TOLERANCES) {
        await chooseTolerance(pane, tolerance);
        expect(await bendsOf(pane), tolerance).toHaveLength(expected[tolerance]);
        await expect(pane.getByTestId(`trace-tolerance-${tolerance}`)).toHaveText(`${TOLERANCE_TITLES[tolerance]}・${expected[tolerance]} 点`);
        await expect(pane.getByTestId(`trace-tolerance-${tolerance}`)).toHaveAttribute("aria-pressed", "true");
      }
      expect(await undoName(pane)).toBe("レッグをなぞる");
      await pane.evaluate(([centre, scale]) => window.omstrEditorTesting!.setViewport(centre, scale), [MOVED_VIEW.centre, MOVED_VIEW.pointsPerMm] as const);
      await drawn(pane);
      expect((await card(pane))?.kind).toBe("trace");
      await pane.keyboard.press("ControlOrMeta+z");
      await drawn(pane);
      expect(await allLegs(pane)).toEqual(original);
      expect((await card(pane))?.kind).not.toBe("trace");

      const cornered = await sendTrace(pane, CORNER_WHERE_THE_DRAG_STARTS, { view: MOVED_VIEW });
      const expectedCornered = await expectedBendCounts(pane, LEG_31_32, cornered);
      for (const tolerance of TOLERANCES) {
        await expect(pane.getByTestId(`trace-tolerance-${tolerance}`), tolerance).toHaveText(`${TOLERANCE_TITLES[tolerance]}・${expectedCornered[tolerance]} 点`);
      }
    } finally {
      await projects.close();
    }
  });

  test("TheChosenToleranceIsUsedForTheNextTrace", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "trace-next-tolerance", gripProject());
    try {
      await openCurve(pane);
      await sendTrace(pane, TRACE_31_32);
      await chooseTolerance(pane, "exact");
      await sendTrace(pane, TRACE_32_F);
      await expect(pane.getByTestId("trace-tolerance-exact")).toHaveAttribute("aria-pressed", "true");
      await expect(pane.getByTestId("card-title")).toHaveText("レッグ 2 → F をなぞった形にしました");
    } finally {
      await projects.close();
    }
  });

  test("ChoosingAToleranceAgainMovesTheGapsFromTheShapeBeforeTheTrace", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "trace-gap-tolerance", gripProject());
    try {
      await openGrips(pane);
      await chooseSlot(pane, "gap");
      await clickMap(pane, { x: 55, y: -20 });
      const before = await legPath(pane, "control-31", "control-32", 256);
      const gapsBefore = (await legOf(pane))!.gaps;
      expect(gapsBefore).toHaveLength(1);
      await chooseSlot(pane, "curve");
      await sendTrace(pane, TRACE_31_32);
      for (const tolerance of [...TOLERANCES, "normal"] as const) {
        await chooseTolerance(pane, tolerance);
        const after = await legPath(pane, "control-31", "control-32", 256);
        const gaps = (await legOf(pane))!.gaps;
        const expected = await expectedGapStarts(before, gapsBefore, after);
        expect(gaps.map((gap) => gap.start), tolerance).toHaveLength(expected.length);
        gaps.forEach((gap, index) => expect(Math.abs(gap.start - expected[index]), `${tolerance} gap ${index}: ${gap.start} against ${expected[index]}`).toBeLessThan(GAP_PLACEMENT_SLACK_MM));
        const marks = await anchors(pane, "moved-gap");
        const ends = await gapEnds(pane);
        expect(marks, tolerance).toHaveLength(ends.length);
        for (const end of ends) expect(await screenDistanceToNearest(pane, marks, end), tolerance).toBeLessThan(0.5);
      }
      expect(await undoName(pane)).toBe("レッグをなぞる");
    } finally {
      await projects.close();
    }
  });

  test("TheCurveToolOpensTheControlsCardOnASmallDragOrAClick", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "trace-small-drag", gripProject());
    try {
      await openCurve(pane);
      const before = await storedProject(pane);
      await dragFrom(pane, { x: 40, y: -20 }, { x: 41, y: -20.5 });
      expect((await card(pane))?.kind).toBe("selection");
      await expectSelection(pane, { kind: "control", id: LEG_31_32.from });
      expect((await storedProject(pane)).event.controls).toEqual(before.event.controls);
      await pane.keyboard.press("Escape");
      await drawn(pane);
      await clickMap(pane, { x: 70, y: -20 });
      expect((await card(pane))?.kind).toBe("selection");
      await expectSelection(pane, { kind: "control", id: LEG_31_32.to });
      expect(await allLegs(pane)).toEqual(before.event.courses.map((course) => course.legs));
    } finally {
      await projects.close();
    }
  });

  test("TracingTheNextLegKeepsTheOneTracedBefore", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "trace-next-leg", gripProject());
    try {
      await openCurve(pane);
      await sendTrace(pane, TRACE_31_32);
      const first = (await legOf(pane))!.shape;
      expect(first.length).toBeGreaterThan(0);
      await sendTrace(pane, TRACE_32_F);
      expect((await card(pane))?.kind).toBe("trace");
      expect((await legOf(pane))!.shape).toEqual(first);
      expect((await legOf(pane, "control-32", "control-f"))?.shape.length ?? 0).toBeGreaterThan(0);
    } finally {
      await projects.close();
    }
  });

  test("AnEmptyClickWithTheCurveToolClosesTheTraceCardAndThenAsksForALeg", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "trace-empty-click", gripProject());
    try {
      await openCurve(pane);
      await sendTrace(pane, TRACE_31_32);
      const empty = await emptyBesideTheCard(pane);
      await clickMap(pane, empty);
      expect(await card(pane)).toBeNull();
      expect((await mapState(pane)).selection).toBeNull();
      await clickMap(pane, empty);
      expect(await pressNote(pane)).toBe(NEEDS_LEG_OR_TRACE);
      await expect(pane.getByTestId("map-hint")).toHaveText(NEEDS_LEG_OR_TRACE);
    } finally {
      await projects.close();
    }
  });

  test("EscapeStopsATraceWithoutChangesAndThenClosesOnlyTheCard", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "trace-escape", gripProject());
    try {
      await openCurve(pane);
      const original = await storedProject(pane);
      await sendTrace(pane, TRACE_31_32, { release: false });
      expect((await mapState(pane)).tracing).toBe(true);
      expect(await pane.evaluate(() => window.omstrEditorTesting!.overlayKinds())).toContain("trace-target");
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-trace-in-progress-with-legend-and-status.png`) });
      await pane.keyboard.press("Escape");
      await drawn(pane);
      expect((await mapState(pane)).tracing).toBe(false);
      await pane.mouse.up();
      await drawn(pane);
      expect(await storedProject(pane)).toEqual(original);

      await sendTrace(pane, TRACE_31_32);
      const traced = await bendsOf(pane);
      await pane.keyboard.press("Escape");
      await drawn(pane);
      expect(await card(pane)).toBeNull();
      await expectSelection(pane, { kind: "leg", ...LEG_31_32 });
      expect(await bendsOf(pane)).toEqual(traced);
    } finally {
      await projects.close();
    }
  });

  test("ReleasingInAnotherCircleOrStartingAtTheFinishLeavesTheCourseAsItWas", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "trace-wrong-circle", gripProject());
    try {
      await openCurve(pane);
      const original = await storedProject(pane);
      await sendTrace(pane, arc({ x: 40, y: -20 }, { x: 10, y: -10 }, 4));
      expect(await storedProject(pane)).toEqual(original);
      expect(await escapeStep(pane)).not.toBe("keptTrace");
      expect(await pressNote(pane)).toBe(NEEDS_NEXT_CIRCLE);
      await dragFrom(pane, { x: 90, y: -60 }, { x: 80, y: -40 });
      expect(await storedProject(pane)).toEqual(original);
      expect(await pressNote(pane)).toBe(NO_NEXT_LEG);
    } finally {
      await projects.close();
    }
  });

  test("TheCardSaysWhenOtherCoursesShareTheTracedLeg", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "trace-shared-leg", gripProject({ otherCourse: true }));
    try {
      await openCurve(pane);
      await sendTrace(pane, TRACE_31_32);
      await expect(pane.getByTestId("trace-notices")).toHaveText("ほかに 1 コースで使用");
    } finally {
      await projects.close();
    }
  });

  test("TheTraceCardKeepsClearOfTheEndCircleAndTheNextLeg", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "trace-card-place", gripProject());
    try {
      await openCurve(pane);
      for (const [scene, points] of [["arc", TRACE_31_32], ["a loop that leaves 31 and comes back before going on", LOOP_THEN_TRACE_31_32]] as const) {
        const sent = await sendTrace(pane, points);
        await expect(pane.getByTestId("map-card"), scene).toBeVisible();
        const nextLeg = await legPath(pane, "control-32", "control-f", 64);
        const step = Math.max(1, Math.floor(sent.recorded.length / 24));
        const traceKeepsVisible = [...sent.recorded.filter((_, index) => index % step === 0), ...(await legPath(pane, "control-31", "control-32", 8)), ...rimOf({ x: 70, y: -20 }), ...nextLeg];
        expect(await pointsUnderTheCard(pane, [...traceKeepsVisible, ...sent.recorded, ...nextLeg]), scene).toEqual([]);
        await pane.keyboard.press("ControlOrMeta+z");
        await drawn(pane);
      }
    } finally {
      await projects.close();
    }
  });

  test("ReleasingFarAwayKeepsTheTraceAndDraggingFromItsEndContinuesIt", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "trace-kept", gripProject());
    try {
      await openCurve(pane);
      const original = await storedProject(pane);
      await sendTrace(pane, HALF_TRACE);
      expect(await storedProject(pane)).toEqual(original);
      expect(await escapeStep(pane)).toBe("keptTrace");
      expect(await pressNote(pane)).toBe(DRAG_TO_CONTINUE);
      const view = { centre: { x: 52, y: -32 }, pointsPerMm: 6 };
      await pane.evaluate(([centre, scale]) => window.omstrEditorTesting!.setViewport(centre, scale), [view.centre, view.pointsPerMm] as const);
      await drawn(pane);
      expect(await escapeStep(pane)).toBe("keptTrace");
      await sendTrace(pane, [{ x: 55.5, y: -40 }], { view });
      expect(await escapeStep(pane)).toBe("keptTrace");
      expect(await pressNote(pane)).toBe(DRAG_TO_CONTINUE);

      const rest = Array.from({ length: 21 }, (_, step) => ({ x: 55.5 + (14.5 * step) / 20, y: -40 + step }));
      await sendTrace(pane, rest, { view });
      expect(await escapeStep(pane)).not.toBe("keptTrace");
      expect((await card(pane))?.kind).toBe("trace");
      expect(await undoName(pane)).toBe("レッグをなぞる");
      expect((await pathMiddle(pane)).y).toBeLessThan(-28);
    } finally {
      await projects.close();
    }
  });

  test("AKeptTraceIsDroppedByPressesElsewhereEscapeToolChangesAndUndo", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "trace-kept-dropped", gripProject());
    try {
      await openCurve(pane);
      await sendTrace(pane, HALF_TRACE);
      await clickMap(pane, EMPTY);
      expect(await escapeStep(pane)).not.toBe("keptTrace");
      expect(await pressNote(pane)).toBe(NEEDS_LEG_OR_TRACE);

      await sendTrace(pane, HALF_TRACE);
      await pane.keyboard.press("Escape");
      await drawn(pane);
      expect(await escapeStep(pane)).not.toBe("keptTrace");
      expect((await mapState(pane)).tool.slot).toBe("curve");

      await sendTrace(pane, HALF_TRACE);
      await chooseSlot(pane, "select");
      expect(await escapeStep(pane)).not.toBe("keptTrace");

      await chooseSlot(pane, "curve");
      await sendTrace(pane, TRACE_31_32);
      await pane.keyboard.press("Escape");
      await drawn(pane);
      await sendTrace(pane, HALF_TRACE);
      expect(await escapeStep(pane)).toBe("keptTrace");
      await pane.keyboard.press("ControlOrMeta+z");
      await drawn(pane);
      expect(await escapeStep(pane)).not.toBe("keptTrace");
    } finally {
      await projects.close();
    }
  });

  test("DraggingFromAControlInTheForkOverviewWithTheCurveToolSaysToPickAVariation", async ({ playwright, browserName }) => {
    const projects = await launchProjects(playwright, browserName, "trace-overview");
    try {
      await importProject(projects.page, "trace-overview", forkedRelayEvent());
      const pane = await openInEditor(projects.page, 0);
      await enterStage(pane, 2);
      await pane.evaluate(() => window.omstrEditorTesting!.show("R", true));
      await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 50, y: -10 }, 6));
      await drawn(pane);
      await chooseSlot(pane, "curve");
      const before = await storedProject(pane);
      await dragFrom(pane, { x: 20, y: -10 }, { x: 30, y: -16 });
      expect(await storedProject(pane)).toEqual(before);
      expect(await pressNote(pane)).toBe("変化を 1 つ選ぶと、レッグをなぞれます");
    } finally {
      await projects.close();
    }
  });
});

test.describe("動いた隙間", () => {
  test("MovedGapsStayMarkedUntilTheLegIsSelectedAgain", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "trace-moved-gaps", gripProject());
    try {
      await openGrips(pane);
      await chooseSlot(pane, "gap");
      await clickMap(pane, { x: 55, y: -20 });
      expect((await legOf(pane))!.gaps).toHaveLength(1);
      await chooseSlot(pane, "curve");
      await sendTrace(pane, TRACE_31_32);
      expect(await anchors(pane, "moved-gap")).toHaveLength(2);
      await sendTrace(pane, TRACE_32_F);
      expect((await card(pane))?.kind).toBe("trace");
      const marks = await anchors(pane, "moved-gap");
      expect(marks).toHaveLength(2);
      const path = await legPath(pane, "control-31", "control-32", 256);
      for (const mark of marks) expect(distanceToPath(mark, path)).toBeLessThan(0.01);
      await chooseSlot(pane, "select");
      const onLeg = pointAlong(path, lengthOf(path) * 0.3);
      expect(await underTheCard(pane, onLeg)).toBe(false);
      await clickMap(pane, onLeg);
      await expectSelection(pane, { kind: "leg", ...LEG_31_32 });
      expect(await anchors(pane, "moved-gap")).toEqual([]);
    } finally {
      await projects.close();
    }
  });

  test("TheMovedGapMarksSitAtBothEndsOfEachMovedGap", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "trace-gap-ends", gripProject());
    try {
      await openGrips(pane);
      await chooseSlot(pane, "gap");
      await clickMap(pane, { x: 50, y: -20 });
      await clickMap(pane, { x: 62, y: -20 });
      expect((await legOf(pane))!.gaps).toHaveLength(2);
      await chooseSlot(pane, "curve");
      await sendTrace(pane, TRACE_31_32);
      const path = await legPath(pane, "control-31", "control-32", 256);
      const gaps = (await legOf(pane))!.gaps;
      const ends = gaps.flatMap((gap) => [gap.start, gap.start + gap.length]).map((along) => ({ point: pointAlong(path, along), tangent: tangentAlong(path, along) }));
      expect(ends).toHaveLength(4);
      const marks = await pane.evaluate(() => window.omstrEditorTesting!.overlayMarks("moved-gap"));
      expect(marks).toHaveLength(4);
      for (const end of ends) {
        const at = await pageOf(pane, end.point);
        const placed = await Promise.all(marks.map(async (mark) => ({ mark, at: await pageOf(pane, mark.anchor) })));
        const nearest = placed.reduce((best, each) => (distance(each.at, at) < distance(best.at, at) ? each : best));
        expect(distance(nearest.at, at), JSON.stringify(end.point)).toBeLessThan(0.5);
        const across = { x: nearest.mark.to.x - nearest.mark.from.x, y: nearest.mark.to.y - nearest.mark.from.y };
        const along = end.tangent;
        expect(Math.abs(across.x * along.x + across.y * along.y) / Math.hypot(across.x, across.y), "the mark crosses the leg").toBeLessThan(0.01);
      }
    } finally {
      await projects.close();
    }
  });
});

test.describe("曲線の道具の凡例", () => {
  test("HoveringAControlWithTheCurveToolSaysWhatADragDoes", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "trace-hover", gripProject());
    try {
      await openCurve(pane);
      await hoverMap(pane, { x: 40, y: -20 });
      expect((await mapState(pane)).status.lines.at(-1)).toBe("コントロール 31: 引くとこのコントロールから出るレッグをなぞります。クリックでカードを開きます");
      await hoverMap(pane, { x: 90, y: -60 });
      expect((await mapState(pane)).status.lines.at(-1)?.endsWith(NO_NEXT_LEG)).toBe(true);
      const legend = pane.getByTestId("dock-legend");
      await expect(legend).toBeVisible();
      expect(await legendPairs(pane)).toEqual(CURVE_LEGEND_FROM_SWIFT);
    } finally {
      await projects.close();
    }
  });
});
