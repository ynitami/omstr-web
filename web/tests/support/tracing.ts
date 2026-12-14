import { expect, type Page } from "@playwright/test";
import { canvasBox, drawn, mapState, type Point } from "./mapPage.ts";
import { arc, GRIP_VIEW, legPath, lengthOf, pointAlong, storedProject } from "./legGrips.ts";

export const SWIFT_DRAG_THRESHOLD_POINTS = 4;
export const LEG_31_32 = { from: "course-a-1", to: "course-a-2" };
export const LEG_32_F = { from: "course-a-2", to: "course-a-3" };
export const TOLERANCES = ["loose", "normal", "exact"] as const;
export const TOLERANCE_TITLES = { loose: "おおまか", normal: "ふつう", exact: "ぴったり" } as const;

export const TRACE_31_32 = arc({ x: 40, y: -20 }, { x: 70, y: -20 }, -8);
export const TRACE_32_F = arc({ x: 70, y: -20 }, { x: 90, y: -60 }, 6);
export const HALF_TRACE = arc({ x: 40, y: -20 }, { x: 55, y: -40 }, 3);

type Frame = { left: number; top: number; width: number; height: number; centre: Point; pointsPerMm: number };

async function frameOf(page: Page, view = GRIP_VIEW): Promise<Frame> {
  const box = await canvasBox(page);
  return { left: box.left, top: box.top, width: box.width, height: box.height, centre: view.centre, pointsPerMm: view.pointsPerMm };
}

function pageAt(frame: Frame, point: Point): Point {
  return {
    x: Math.round(frame.left + frame.width / 2 + (point.x - frame.centre.x) * frame.pointsPerMm),
    y: Math.round(frame.top + frame.height / 2 - (point.y - frame.centre.y) * frame.pointsPerMm),
  };
}

function mapAt(frame: Frame, at: Point): Point {
  return {
    x: frame.centre.x + (at.x - frame.left - frame.width / 2) / frame.pointsPerMm,
    y: frame.centre.y - (at.y - frame.top - frame.height / 2) / frame.pointsPerMm,
  };
}

export type SentTrace = { recorded: Point[]; mapPerPoint: number };

export async function sendTrace(page: Page, points: Point[], options: { release?: boolean; view?: typeof GRIP_VIEW } = {}): Promise<SentTrace> {
  const frame = await frameOf(page, options.view);
  const screen = points.map((point) => pageAt(frame, point));
  await page.mouse.move(screen[0].x, screen[0].y);
  await page.mouse.down();
  for (const at of screen.slice(1)) await page.mouse.move(at.x, at.y);
  if (options.release ?? true) await page.mouse.up();
  await drawn(page);
  const firstDragged = screen.findIndex((at) => Math.hypot(at.x - screen[0].x, at.y - screen[0].y) >= SWIFT_DRAG_THRESHOLD_POINTS);
  const sent = firstDragged < 0 ? [screen[0]] : [screen[0], ...screen.slice(firstDragged)];
  return { recorded: sent.map((at) => mapAt(frame, at)), mapPerPoint: 1 / frame.pointsPerMm };
}

export async function expectedBendCounts(page: Page, leg: { from: string; to: string }, sent: SentTrace): Promise<Record<(typeof TOLERANCES)[number], number>> {
  const counts = await page.evaluate(([from, to, points, mapPerPoint]) => window.omstrEditorProbe!.traceBendCounts(from, to, points, mapPerPoint), [leg.from, leg.to, sent.recorded, sent.mapPerPoint] as const);
  expect(counts, "the trace the test sent fits").toHaveLength(3);
  return { loose: counts[0], normal: counts[1], exact: counts[2] };
}

export async function escapeStep(page: Page): Promise<string> {
  return (await mapState(page)).escapeStep;
}

export async function pressNote(page: Page): Promise<string | null> {
  return (await mapState(page)).pressNote;
}

export async function allLegs(page: Page): Promise<unknown[]> {
  return (await storedProject(page)).event.courses.map((course) => course.legs);
}

export async function pathMiddle(page: Page, from = "control-31", to = "control-32"): Promise<Point> {
  const path = await legPath(page, from, to);
  return pointAlong(path, lengthOf(path) / 2);
}

export async function chooseTolerance(page: Page, name: (typeof TOLERANCES)[number]): Promise<void> {
  await page.getByTestId(`trace-tolerance-${name}`).click();
  await drawn(page);
}
