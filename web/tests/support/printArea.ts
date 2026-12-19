import { expect, type Page } from "@playwright/test";
import { committedProject, drawn, enterStage, mapState, syntheticEvent, type Point } from "./mapPage.ts";
import { PAPER_CONTROLS, PAPER_COURSES } from "./sheetPage.ts";
import type { CourseSpec } from "./mapPage.ts";

export type Area = { minX: number; minY: number; maxX: number; maxY: number };
export type CourseFrame = { printArea?: Area; printScale?: number; description?: { topLeft: Point; cellSize: number } };

export const MAP_SCALE = 10000;

export const PAPERS = [
  { size: "a5", orientation: "portrait", title: "A5 縦", millimetres: [148, 210] },
  { size: "a5", orientation: "landscape", title: "A5 横", millimetres: [210, 148] },
  { size: "a4", orientation: "portrait", title: "A4 縦", millimetres: [210, 297] },
  { size: "a4", orientation: "landscape", title: "A4 横", millimetres: [297, 210] },
  { size: "a3", orientation: "portrait", title: "A3 縦", millimetres: [297, 420] },
  { size: "a3", orientation: "landscape", title: "A3 横", millimetres: [420, 297] },
] as const;

export function areaAround(center: Point, width: number, height: number): Area {
  return { minX: center.x - width / 2, minY: center.y - height / 2, maxX: center.x + width / 2, maxY: center.y + height / 2 };
}

export function centreOf(area: Area): Point {
  return { x: (area.minX + area.maxX) / 2, y: (area.minY + area.maxY) / 2 };
}

export function sizeOf(area: Area): [number, number] {
  return [area.maxX - area.minX, area.maxY - area.minY];
}

export function printAreaProject(frames: Record<string, CourseFrame> = {}, courses: CourseSpec[] = PAPER_COURSES) {
  const sample = syntheticEvent("印刷範囲の計画", PAPER_CONTROLS, courses);
  const event = sample.event as { courses: Record<string, unknown>[] };
  const framed = event.courses.map((course) => {
    const frame = frames[course.id as string] ?? {};
    return {
      ...course,
      ...(frame.printScale ? { printScale: frame.printScale } : {}),
      ...(frame.printArea ? { printArea: frame.printArea } : {}),
      ...(frame.description ? { descriptionPlacement: frame.description } : {}),
    };
  });
  return { ...sample, event: { ...event, courses: framed } };
}

type StoredCourse = { id: string; printArea?: Area; descriptionPlacement?: { topLeft: Point; cellSize: number } };

export function storedCourse(projectJson: string, id: string): StoredCourse {
  const course = (JSON.parse(projectJson) as { event: { courses: StoredCourse[] } }).event.courses.find((found) => found.id === id);
  if (!course) throw new Error(`コース ${id} が無い`);
  return course;
}

export async function storedArea(page: Page, course = "a"): Promise<Area | undefined> {
  return storedCourse(await committedProject(page), course).printArea;
}

export async function openPrintAreaPage(page: Page, course = "紙 A"): Promise<void> {
  await enterStage(page, 4);
  await page.getByTestId("course-picker").selectOption({ label: course });
  await drawn(page);
  await page.getByTestId("page-menu").selectOption("printArea");
  await drawn(page);
  expect((await mapState(page)).page.name).toBe("printArea");
}

export async function useFrameTool(page: Page): Promise<void> {
  await page.getByTestId("print-area-move").click();
  await drawn(page);
  expect((await mapState(page)).tool.slot).toBe("printArea");
}

export async function drawnFrame(page: Page): Promise<Area> {
  const points = await page.evaluate(() => window.omstrEditorTesting!.overlayPoints("print-frame"));
  expect(points.length).toBeGreaterThan(0);
  const xs = points.map((point) => point.x);
  const ys = points.map((point) => point.y);
  return { minX: Math.min(...xs), minY: Math.min(...ys), maxX: Math.max(...xs), maxY: Math.max(...ys) };
}

export async function titleAnchor(page: Page): Promise<Point> {
  const anchors = await page.evaluate(() => window.omstrEditorTesting!.overlayAnchors("print-title"));
  expect(anchors).toHaveLength(1);
  return anchors[0];
}

export async function choosePaper(page: Page, size: string, orientation: string): Promise<void> {
  await page.getByTestId("print-paper-size").getByTestId(`print-paper-size-${size}`).click();
  await drawn(page);
  await page.getByTestId("print-paper-orientation").getByTestId(`print-paper-orientation-${orientation}`).click();
  await drawn(page);
}

export async function undoCount(page: Page): Promise<number> {
  return (await mapState(page)).undo.count;
}
