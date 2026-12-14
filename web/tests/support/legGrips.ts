import { expect, type Page } from "@playwright/test";
import { committedProject, drawn, enterStage, mapState, pageOf, syntheticEvent, type ControlSpec, type Point } from "./mapPage.ts";

export const GRIP_CONTROLS: ControlSpec[] = [
  { id: "control-s", code: "S1", kind: "start", at: { x: 10, y: -10 } },
  { id: "control-31", code: "31", at: { x: 40, y: -20 } },
  { id: "control-32", code: "32", at: { x: 70, y: -20 } },
  { id: "control-f", code: "F1", kind: "finish", at: { x: 90, y: -60 } },
];
export const GRIP_COURSE = "course-a";
export const BEND_AT: Point = { x: 55, y: -30 };
export const LEG_MIDDLE: Point = { x: 55, y: -20 };
export const GRIP_VIEW = { centre: { x: 50, y: -30 }, pointsPerMm: 6 };

export type ShapeSegment = { control1?: Point; control2?: Point; bend?: Point };
type StoredLeg = { from: string; to: string; shape: ShapeSegment[]; gaps: { start: number; length: number }[] };
type StoredCourse = { id: string; name: string; legs: StoredLeg[]; elements: unknown[] };
type StoredProject = { event: { controls: { id: string; position: Point }[]; courses: StoredCourse[] } };

export const DOUBLE_CLICK_GAP_MS = 600;

export function gripProject(options: { bentLeg?: boolean; otherCourse?: boolean; legs?: StoredLeg[]; controls?: ControlSpec[] } = {}) {
  const controls = options.controls ?? GRIP_CONTROLS;
  const ids = controls.map((control) => control.id);
  const courses = [{ id: GRIP_COURSE, name: "A", controls: ids }];
  if (options.otherCourse) courses.push({ id: "course-b", name: "B", controls: ids });
  const project = syntheticEvent("取っ手の計画", controls, courses);
  const legs: StoredLeg[] = options.legs ?? (options.bentLeg ? [{ from: "control-31", to: "control-32", gaps: [], shape: [{ bend: BEND_AT }, {}] }] : []);
  for (const course of (project.event as { courses: Record<string, unknown>[] }).courses) {
    course.legs = legs.map((leg, index) => ({ id: `leg-${String(course.id)}-${index}`, lengthMeasure: "straight", ...leg }));
  }
  return project;
}

export async function openGrips(page: Page, stage = 2, view = GRIP_VIEW): Promise<void> {
  await enterStage(page, stage);
  await page.getByTestId("course-picker").selectOption(GRIP_COURSE);
  await page.evaluate(([centre, scale]) => window.omstrEditorTesting!.setViewport(centre, scale), [view.centre, view.pointsPerMm] as const);
  await drawn(page);
}

export async function anchors(page: Page, kind: string): Promise<Point[]> {
  await drawn(page);
  return page.evaluate((wanted) => window.omstrEditorTesting!.overlayAnchors(wanted), kind);
}

export async function storedProject(page: Page): Promise<StoredProject> {
  return JSON.parse(await committedProject(page)) as StoredProject;
}

export async function legOf(page: Page, from = "control-31", to = "control-32", course = GRIP_COURSE): Promise<StoredLeg | undefined> {
  const project = await storedProject(page);
  return project.event.courses.find((each) => each.id === course)?.legs.find((leg) => leg.from === from && leg.to === to);
}

export async function bendsOf(page: Page, from = "control-31", to = "control-32", course = GRIP_COURSE): Promise<Point[]> {
  return ((await legOf(page, from, to, course))?.shape ?? []).flatMap((segment) => (segment.bend ? [segment.bend] : []));
}

export type Handle = { segment: number; end: "start" | "end"; position: Point; anchor: Point };

export async function handlesOf(page: Page, from = "control-31", to = "control-32"): Promise<Handle[]> {
  const project = await storedProject(page);
  const ends = anchorsOf(project, from, to);
  const shape = (await legOf(page, from, to))?.shape ?? [];
  return shape.flatMap((segment, index) => {
    const found: Handle[] = [];
    if (segment.control1 && distance(segment.control1, ends[index]) > 0) found.push({ segment: index, end: "start", position: segment.control1, anchor: ends[index] });
    if (segment.control2 && distance(segment.control2, ends[index + 1]) > 0) found.push({ segment: index, end: "end", position: segment.control2, anchor: ends[index + 1] });
    return found;
  });
}

function anchorsOf(project: StoredProject, from: string, to: string, course = GRIP_COURSE): Point[] {
  const at = (id: string) => project.event.controls.find((control) => control.id === id)!.position;
  const leg = project.event.courses.find((each) => each.id === course)?.legs.find((each) => each.from === from && each.to === to);
  const bends = (leg?.shape ?? []).flatMap((segment) => (segment.bend ? [segment.bend] : []));
  return [at(from), ...bends, at(to)];
}

export async function legPath(page: Page, from = "control-31", to = "control-32", samplesPerSegment = 64, course = GRIP_COURSE): Promise<Point[]> {
  const project = await storedProject(page);
  const ends = anchorsOf(project, from, to, course);
  const stored = (await legOf(page, from, to, course))?.shape ?? [];
  const shape: ShapeSegment[] = stored.length > 0 ? stored : [{}];
  return shape.flatMap((segment, index) => {
    const start = ends[index];
    const end = ends[index + 1];
    const c1 = segment.control1 ?? start;
    const c2 = segment.control2 ?? end;
    return Array.from({ length: samplesPerSegment + (index === shape.length - 1 ? 1 : 0) }, (_, step) => {
      const t = step / samplesPerSegment;
      const u = 1 - t;
      return {
        x: u * u * u * start.x + 3 * u * u * t * c1.x + 3 * u * t * t * c2.x + t * t * t * end.x,
        y: u * u * u * start.y + 3 * u * u * t * c1.y + 3 * u * t * t * c2.y + t * t * t * end.y,
      };
    });
  });
}

export function lengthOf(path: Point[]): number {
  return path.slice(1).reduce((sum, point, index) => sum + distance(point, path[index]), 0);
}

export function distanceToPath(point: Point, path: Point[]): number {
  return Math.min(
    ...path.slice(1).map((end, index) => {
      const start = path[index];
      const dx = end.x - start.x;
      const dy = end.y - start.y;
      const squared = dx * dx + dy * dy;
      const t = squared === 0 ? 0 : Math.max(0, Math.min(1, ((point.x - start.x) * dx + (point.y - start.y) * dy) / squared));
      return distance(point, { x: start.x + t * dx, y: start.y + t * dy });
    }),
  );
}

export function pointAlong(path: Point[], wanted: number): Point {
  let walked = 0;
  for (let index = 1; index < path.length; index += 1) {
    const step = distance(path[index - 1], path[index]);
    if (walked + step >= wanted) {
      const t = (wanted - walked) / step;
      return { x: path[index - 1].x + (path[index].x - path[index - 1].x) * t, y: path[index - 1].y + (path[index].y - path[index - 1].y) * t };
    }
    walked += step;
  }
  return path.at(-1)!;
}

export function distance(a: Point, b: Point): number {
  return Math.hypot(a.x - b.x, a.y - b.y);
}

export function arc(from: Point, to: Point, bulge: number, steps = 60): Point[] {
  const normal = { x: -(to.y - from.y), y: to.x - from.x };
  const length = Math.hypot(normal.x, normal.y);
  return Array.from({ length: steps + 1 }, (_, step) => {
    const t = step / steps;
    const lift = (bulge * Math.sin(Math.PI * t)) / length;
    return { x: from.x + (to.x - from.x) * t + normal.x * lift, y: from.y + (to.y - from.y) * t + normal.y * lift };
  });
}

export async function dragThrough(page: Page, points: Point[], options: { release?: boolean; modifiers?: ("Alt" | "Shift")[] } = {}): Promise<void> {
  const screen = await Promise.all(points.map((point) => pageOf(page, point)));
  await page.mouse.move(screen[0].x, screen[0].y);
  for (const key of options.modifiers ?? []) await page.keyboard.down(key);
  await page.mouse.down();
  for (const point of screen.slice(1)) await page.mouse.move(point.x, point.y);
  if (options.release ?? true) await page.mouse.up();
  for (const key of options.modifiers ?? []) await page.keyboard.up(key);
  await drawn(page);
}

export async function dragFrom(page: Page, from: Point, to: Point, modifiers: ("Alt" | "Shift")[] = []): Promise<void> {
  await dragThrough(page, Array.from({ length: 9 }, (_, step) => ({ x: from.x + ((to.x - from.x) * step) / 8, y: from.y + ((to.y - from.y) * step) / 8 })), { modifiers });
}

export async function apartFromTheLastClick(page: Page): Promise<void> {
  await page.waitForTimeout(DOUBLE_CLICK_GAP_MS);
}

export async function hoverMap(page: Page, point: Point): Promise<void> {
  const at = await pageOf(page, point);
  await page.mouse.move(at.x, at.y);
  await drawn(page);
}

export async function expectSelection(page: Page, expected: Record<string, unknown>, message?: string): Promise<void> {
  expect((await mapState(page)).selection, message).toMatchObject(expected);
}

export const CURVE_LEGEND_FROM_SWIFT = [
  ["空いた所からドラッグ・2 本指", "地図を動かす"],
  ["コントロールから引く", "レッグをなぞる"],
  ["レッグを引く", "曲げる"],
  ["＋ を押す・引く", "曲げ点を足す"],
];

export const STAGE_THREE_SELECT_LEGEND_FROM_SWIFT = [
  ["空いた所からドラッグ・2 本指", "地図を動かす"],
  ["⇧ ドラッグ", "囲んで選ぶ"],
  ["右クリック", "ほかの操作"],
  ["選んだレッグの曲げ点・＋ を引く", "曲げる"],
];

export async function legendPairs(page: Page): Promise<string[][]> {
  const items = page.getByTestId("dock-legend").getByTestId("legend-item");
  return items.evaluateAll((nodes) => nodes.map((node) => [node.querySelector(".legend-gesture")?.textContent ?? "", node.querySelector(".legend-effect")?.textContent ?? ""]));
}
