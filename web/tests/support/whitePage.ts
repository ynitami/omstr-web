import { expect, type Page } from "@playwright/test";
import { committedProject, drawn, enterStage, mapState, syntheticEvent } from "./mapPage.ts";

export const PLAIN_COURSE = "plain";
export const WHITE_VIEW = { centre: { x: 50, y: -30 }, pointsPerMm: 6 };

export type MaskLength = { value: number; unit: string };
export type SectionSpec = { id: string; first: number | string; last: number | string; style?: "window" | "corridor"; radius?: MaskLength; width?: MaskLength };
export type EditSpec = { id: string; operation: string; shape: Record<string, unknown>; isEnabled?: boolean };
export type SavedSection = { id: string; first: string; last: string; style: string; radius: MaskLength; width: MaskLength };
type SavedPoint = { x: number; y: number };
export type SavedShape = { rectangle?: { _0: { minX: number; minY: number; maxX: number; maxY: number } }; circle?: { center: SavedPoint; radius: number }; polygon?: { _0: SavedPoint[] } };
export type SavedEdit = { id: string; operation: string; isEnabled: boolean; shape: SavedShape };
export type SavedMask = { sections: SavedSection[]; edits: SavedEdit[]; whiteOpacityPercent: number; keepClear: MaskLength; whiteContent: string };

export function cc(index: number): string {
  return `cc${index}`;
}

function sectionJson(section: SectionSpec) {
  const end = (value: number | string) => (typeof value === "number" ? cc(value) : value);
  return {
    id: section.id,
    first: end(section.first),
    last: end(section.last),
    style: section.style ?? "window",
    radius: section.radius ?? { value: 75, unit: "groundMetres" },
    width: section.width ?? { value: 100, unit: "groundMetres" },
  };
}

export function maskJson(sections: SectionSpec[], edits: EditSpec[] = [], extra: Record<string, unknown> = {}) {
  return {
    sections: sections.map(sectionJson),
    edits: edits.map((edit) => ({ isEnabled: true, ...edit })),
    keepClear: { value: 1, unit: "printMillimetres" },
    whiteContent: "white",
    whiteOpacityPercent: 100,
    ...extra,
  };
}

export function lineEvent(options: { count?: number; spacing?: number; name?: string; mask?: unknown; course?: Record<string, unknown> } = {}): Record<string, unknown> {
  const count = options.count ?? 5;
  const spacing = options.spacing ?? 20;
  const controls = Array.from({ length: count }, (_, index) => ({ id: `c${index}`, code: String(31 + index), at: { x: 10 + index * spacing, y: -30 } }));
  const project = syntheticEvent(options.name ?? "白の計画", controls, [{ id: PLAIN_COURSE, name: "Plain", controls: controls.map((control) => control.id) }]);
  const event = project.event as { mapScale: number; courses: Record<string, unknown>[] };
  event.mapScale = 10000;
  const course = event.courses[0];
  course.elements = controls.map((control, index) => ({ control: { circleGaps: [], controlID: control.id, id: cc(index) } }));
  course.printArea = { minX: 0, minY: -60, maxX: 10 + (count - 1) * spacing + 10, maxY: 0 };
  course.symbolSizePercent = 100;
  course.drawsWholeMapInCircles = false;
  if (options.mask !== undefined) course.mask = options.mask;
  Object.assign(course, options.course ?? {});
  return { ...project, formatVersion: 11 };
}

export async function openWhitePage(pane: Page): Promise<void> {
  await enterStage(pane, 3);
  await pane.evaluate(({ centre, pointsPerMm }) => window.omstrEditorTesting!.setViewport(centre, pointsPerMm), WHITE_VIEW);
  await pane.getByTestId("page-menu").selectOption("white");
  await drawn(pane);
  expect((await mapState(pane)).page.name).toBe("white");
}

export async function whitePage(pane: Page) {
  const white = (await mapState(pane)).white;
  if (!white) throw new Error("白のページの見え方が無い");
  return white;
}

export async function maskList(pane: Page) {
  const list = (await whitePage(pane)).list;
  if (!list) throw new Error("マスク区間の並びが無い");
  return list;
}

export async function chosenRows(pane: Page): Promise<number[]> {
  return (await maskList(pane)).rows.filter((row) => row.chosen).map((row) => row.element);
}

export async function selectedSection(pane: Page): Promise<string | null> {
  const rows = (await maskList(pane)).rows;
  return rows.flatMap((row) => row.sections.filter((section) => section.selected).map((section) => section.id))[0] ?? null;
}

export async function panel(pane: Page) {
  return (await maskList(pane)).panel;
}

export async function note(pane: Page): Promise<string | null> {
  return (await maskList(pane)).note?.text ?? null;
}

export async function savedMask(pane: Page, course = PLAIN_COURSE): Promise<SavedMask | undefined> {
  const project = JSON.parse(await committedProject(pane)) as { event: { courses: { id: string; mask?: SavedMask }[] } };
  return project.event.courses.find((each) => each.id === course)?.mask;
}

export async function sectionBounds(pane: Page): Promise<string[][]> {
  return ((await savedMask(pane))?.sections ?? []).map((section) => [section.first, section.last]);
}

export async function clickRow(pane: Page, element: number, options: { shift?: boolean; half?: "upper" | "lower" } = {}): Promise<void> {
  const row = pane.getByTestId(`mask-row-${element}`);
  const box = await row.boundingBox();
  if (!box) throw new Error(`行 ${element} が見えない`);
  const y = options.half === "lower" ? box.height * 0.75 : box.height * 0.25;
  await row.click({ position: { x: Math.min(40, box.width / 2), y }, modifiers: options.shift ? ["Shift"] : [] });
  await drawn(pane);
}

export async function pressInList(pane: Page, key: string): Promise<void> {
  await pane.getByTestId("mask-list").focus();
  await pane.keyboard.press(key);
  await drawn(pane);
}

export async function undoName(pane: Page): Promise<string | null> {
  return (await mapState(pane)).undo.name;
}

export async function pressKey(pane: Page, key: string): Promise<void> {
  await pane.getByTestId("map-canvas").focus();
  await pane.keyboard.press(key);
  await drawn(pane);
}

export async function rowMenuTitles(pane: Page, element: number): Promise<string[]> {
  await pane.getByTestId(`mask-row-${element}`).click({ button: "right" });
  const menu = pane.getByTestId("mask-row-menu");
  if ((await menu.count()) === 0) return [];
  const titles = await menu.getByRole("menuitem").allTextContents();
  await pane.getByTestId("sidebar-title").click();
  await drawn(pane);
  return titles;
}

export async function runRowMenu(pane: Page, element: number, title: string): Promise<void> {
  await pane.getByTestId(`mask-row-${element}`).click({ button: "right" });
  await pane.getByTestId("mask-row-menu").getByRole("menuitem", { name: title }).click();
  await drawn(pane);
}

export function forkedLineEvent(sections: SectionSpec[], forked = false): Record<string, unknown> {
  const project = lineEvent({ count: 6, spacing: 15, name: "キー", mask: maskJson(sections) });
  const event = project.event as { controls: Record<string, unknown>[]; courses: { elements: unknown[]; printArea: unknown }[]; forks: unknown[] };
  const extra = [
    { id: "left", code: "41", at: { x: 100, y: -45 } },
    { id: "right", code: "42", at: { x: 100, y: -15 } },
    { id: "after", code: "43", at: { x: 115, y: -30 } },
  ];
  event.controls.push(...extra.map((control) => ({ code: control.code, description: {}, id: control.id, kind: "control", position: control.at, similarFeature: false })));
  const placed = (control: string, id: string) => ({ control: { circleGaps: [], controlID: control, id } });
  const course = event.courses[0];
  if (forked) {
    event.forks = [{ id: "fork", branches: [{ id: "a", elements: [placed("left", "ccL")] }, { id: "b", elements: [placed("right", "ccR")] }] }];
    course.elements.push({ fork: "fork" });
  }
  course.elements.push(placed("after", "ccAfter"));
  course.printArea = { minX: 0, minY: -60, maxX: 130, maxY: 0 };
  return project;
}
