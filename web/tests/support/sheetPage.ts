import { expect, type Page } from "@playwright/test";
import { clickMap, drawn, mapState, pageOf, syntheticEvent, type ControlSpec, type CourseSpec, type Point } from "./mapPage.ts";

export type PaperPoint = { x: number; y: number };
export type WindowSpec = { id: string; course: string; at: PaperPoint; rotation?: number; shape?: "circle" | "rectangle"; manual?: { width: number; height: number; mapCenter: Point }; range?: { after?: string } };
export type SheetSpec = { id: string; name: string; drawsTitle?: boolean; titlePosition?: PaperPoint; drawsCutLines?: boolean; paper?: { size: "a4" | "a3"; orientation: "portrait" | "landscape" }; windows: WindowSpec[] };

export const A4_LANDSCAPE_HEIGHT = 210;

export const PAPER_CONTROLS: ControlSpec[] = [
  { id: "s", code: "s", kind: "start", at: { x: 10, y: -12 } },
  { id: "41", code: "41", at: { x: 31, y: -9 } },
  { id: "42", code: "42", at: { x: 47, y: -26 } },
  { id: "f", code: "f", kind: "finish", at: { x: 6, y: -55 } },
];

export const PAPER_COURSES: CourseSpec[] = [
  { id: "a", name: "紙 A", controls: ["s", "41", "42", "f"] },
  { id: "b", name: "紙 B", controls: ["s", "41", "42", "f"] },
];

export function sheetJson(sheet: SheetSpec) {
  return {
    drawsCutLines: sheet.drawsCutLines ?? false,
    drawsTitle: sheet.drawsTitle ?? true,
    id: sheet.id,
    name: sheet.name,
    paper: sheet.paper ?? { orientation: "landscape", size: "a4" },
    ...(sheet.titlePosition ? { titlePosition: sheet.titlePosition } : {}),
    windows: sheet.windows.map((window) => ({
      course: window.course,
      id: window.id,
      paperCenter: window.at,
      rotationDegrees: window.rotation ?? 0,
      shape: window.shape ?? "circle",
      ...(window.manual ? { manualFrame: window.manual } : {}),
      ...(window.range ? { range: window.range } : {}),
    })),
  };
}

export function paperProject(sheets: SheetSpec[] = [{ id: "sheet-1", name: "シート 1", drawsTitle: false, windows: [{ id: "window-a", course: "a", at: { x: 70, y: 100 } }, { id: "window-b", course: "b", at: { x: 200, y: 100 } }] }], controls = PAPER_CONTROLS, courses = PAPER_COURSES) {
  return syntheticEvent("紙の計画", controls, courses, { sheets: sheets.map(sheetJson) });
}

export function onPaper(point: PaperPoint, height = A4_LANDSCAPE_HEIGHT): Point {
  return { x: point.x, y: height - point.y };
}

export async function clickPaper(page: Page, point: PaperPoint, options: Parameters<typeof clickMap>[2] = {}): Promise<void> {
  await clickMap(page, onPaper(point), options);
}

export async function dragPaper(page: Page, from: PaperPoint, to: PaperPoint, options: { shift?: boolean } = {}): Promise<void> {
  const start = await pageOf(page, onPaper(from));
  const end = await pageOf(page, onPaper(to));
  await page.mouse.move(start.x, start.y);
  if (options.shift) await page.keyboard.down("Shift");
  await page.mouse.down();
  await page.mouse.move(end.x, end.y, { steps: 8 });
  await page.mouse.up();
  if (options.shift) await page.keyboard.up("Shift");
  await drawn(page);
}

export async function openSheetsPage(page: Page): Promise<void> {
  await page.getByTestId("page-menu").selectOption("sheets");
  await drawn(page);
  await expect(page.getByTestId("sidebar-title")).toHaveText("シート");
}

export async function openSheetOnPaper(page: Page, name: string): Promise<void> {
  await openSheetsPage(page);
  await page.getByTestId(`sheet-row-${name}`).click();
  await drawn(page);
  expect((await mapState(page)).paper).toBe(true);
}

export type StoredWindow = { id: string; course: string; paperCenter: PaperPoint; rotationDegrees: number; shape: string; manualFrame?: { width: number; height: number; mapCenter: Point }; range?: { after?: string } };
export type StoredSheet = { id: string; name: string; drawsTitle: boolean; drawsCutLines: boolean; paper: { size: string; orientation: string }; windows: StoredWindow[] };

export function sheetsOf(projectJson: string): StoredSheet[] {
  return (JSON.parse(projectJson) as { event: { sheets: StoredSheet[] } }).event.sheets;
}
