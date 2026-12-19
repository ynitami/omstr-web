import { expect, type Page } from "@playwright/test";
import { committedProject, drawn, enterStage, mapState, syntheticEvent, type ControlSpec, type Point } from "./mapPage.ts";
import { sheetJson, type SheetSpec } from "./sheetPage.ts";

type Spot = { id: string; code: string; kind: string; at: Point };

export const FLIP_SPOTS: Spot[] = [
  { id: "s", code: "S1", kind: "start", at: { x: 10, y: -10 } },
  { id: "a", code: "31", kind: "control", at: { x: 30, y: -15 } },
  { id: "b", code: "32", kind: "control", at: { x: 50, y: -20 } },
  { id: "m", code: "M1", kind: "mapExchange", at: { x: 60, y: -40 } },
  { id: "c", code: "33", kind: "control", at: { x: 40, y: -50 } },
  { id: "f", code: "F1", kind: "finish", at: { x: 20, y: -60 } },
];

export type SplitCourseSpec = { id: string; name: string; visits: string[]; splits?: string[]; restarting?: string[]; forkAt?: number };

export function visitIds(course: SplitCourseSpec): string[] {
  const seen = new Map<string, number>();
  return course.visits.map((visit) => {
    const count = (seen.get(visit) ?? 0) + 1;
    seen.set(visit, count);
    return `${course.id}-${visit}${count > 1 ? `-${count}` : ""}`;
  });
}

function element(course: SplitCourseSpec, visit: string, id: string) {
  const split = course.splits?.includes(id) ? { split: { numbering: course.restarting?.includes(id) ? "restarting" : "continuing", startMark: "start" } } : {};
  return { control: { circleGaps: [], controlID: visit, id, ...split } };
}

export function splitProject(courses: SplitCourseSpec[], sheets: SheetSpec[] = []) {
  const forks: unknown[] = [];
  const project = syntheticEvent("Split", FLIP_SPOTS as unknown as ControlSpec[], [], { sheets: sheets.map(sheetJson), forks });
  const event = project.event as Record<string, unknown>;
  event.courses = courses.map((course) => {
    const ids = visitIds(course);
    const elements: unknown[] = course.visits.map((visit, index) => element(course, visit, ids[index]));
    if (course.forkAt !== undefined) {
      const fork = `${course.id}-fork`;
      forks.push({ id: fork, branches: [{ id: `${fork}-left`, elements: [{ control: { circleGaps: [], controlID: "b", id: `${fork}-b` } }] }, { id: `${fork}-right`, elements: [{ control: { circleGaps: [], controlID: "m", id: `${fork}-m` } }] }] });
      elements.splice(course.forkAt, 0, { fork });
    }
    return { elements, id: course.id, kind: "individual", legs: [], name: course.name, omitsNorthLines: false, printScale: 10000, symbolHiding: [], printArea: { minX: 0, minY: -70, maxX: 70, maxY: 0 } };
  });
  return project;
}

export const FLIP: SplitCourseSpec = { id: "flip", name: "フリップ練習", visits: ["s", "a", "b", "m", "c", "a", "f"] };
export const EXCHANGE: SplitCourseSpec = { id: "exchange", name: "交換", visits: ["s", "m", "a", "m", "f"] };

export function spot(id: string): Point {
  const found = FLIP_SPOTS.find((each) => each.id === id);
  if (!found) throw new Error(`コントロール ${id} が無い`);
  return found.at;
}

type StoredElement = { control?: { id: string; split?: { startMark: string; numbering: string } } };
type StoredCourse = { id: string; elements: StoredElement[] };

export async function storedSplits(page: Page, course = "flip"): Promise<string[]> {
  const found = (JSON.parse(await committedProject(page)) as { event: { courses: StoredCourse[] } }).event.courses.find((each) => each.id === course);
  return (found?.elements ?? []).flatMap((each) => (each.control?.split ? [each.control.id] : []));
}

export async function storedSplit(page: Page, id: string, course = "flip"): Promise<{ startMark: string; numbering: string } | undefined> {
  const found = (JSON.parse(await committedProject(page)) as { event: { courses: StoredCourse[] } }).event.courses.find((each) => each.id === course);
  return found?.elements.find((each) => each.control?.id === id)?.control?.split;
}

export async function chooseCourse(page: Page, name: string): Promise<void> {
  await page.getByTestId("course-picker").selectOption({ label: name });
  await drawn(page);
}

export async function openSplitsPage(page: Page, course = "フリップ練習"): Promise<void> {
  await enterStage(page, 2);
  await chooseCourse(page, course);
  await page.getByTestId("page-menu").selectOption("splits");
  await drawn(page);
  expect((await mapState(page)).page.name).toBe("splits");
}

export async function undoName(page: Page): Promise<string | null> {
  return (await mapState(page)).undo.name;
}

export async function undo(page: Page): Promise<void> {
  await page.getByTestId("map-canvas").focus();
  await page.keyboard.press("ControlOrMeta+z");
  await drawn(page);
}
