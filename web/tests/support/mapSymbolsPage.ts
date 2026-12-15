import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, type BrowserType, type Page } from "@playwright/test";
import { coursePaint, halveTheWindowSizesDdcd252Saves } from "./canvasScenes.ts";
import { committedProject, drawn, enterStage, importProject, mapState, openInEditor } from "./mapPage.ts";
import { launchProjects, type ProjectsWindow } from "./projects.ts";

export const OCAD_UNDERLAY = "synthetic-ocad";
const FOLDER = resolve(coursePaint, "white-corridor-100-ocad-insert");

export type OcadEvent = {
  underlays: Record<string, unknown>[];
  courses: (Record<string, unknown> & { id: string; name: string })[];
  [key: string]: unknown;
};

export function ocadProject(edit: (event: OcadEvent) => void = () => {}): Record<string, unknown> {
  const project = JSON.parse(halveTheWindowSizesDdcd252Saves(readFileSync(resolve(FOLDER, "project.json"))).toString("utf8")) as { event: OcadEvent };
  for (const course of project.event.courses) {
    course.symbolSizePercent = 100;
    course.drawsWholeMapInCircles = false;
  }
  edit(project.event);
  return { ...project, formatVersion: 11 };
}

export function withoutMask(event: OcadEvent): void {
  for (const course of event.courses) delete course.mask;
}

export async function launchOcad(
  playwright: { webkit: BrowserType; chromium: BrowserType; firefox: BrowserType },
  browserName: string,
  label: string,
  project: Record<string, unknown> = ocadProject(),
): Promise<{ window: ProjectsWindow; pane: Page }> {
  const window = await launchProjects(playwright, browserName, label);
  await importProject(window.page, label, project, { [OCAD_UNDERLAY]: readFileSync(resolve(FOLDER, "synthetic.ocd")) });
  const pane = await openInEditor(window.page, 0);
  await expect.poll(async () => (await mapState(pane)).underlays.every((underlay: { status: { kind: string } }) => underlay.status.kind === "loaded")).toBe(true);
  return { window, pane };
}

export async function chooseCourse(pane: Page, name: string): Promise<void> {
  await pane.getByTestId("course-picker").selectOption({ label: name });
  await drawn(pane);
}

export async function openPage(pane: Page, page: "mapSymbols" | "northLines" | "white"): Promise<void> {
  await enterStage(pane, 3);
  await pane.getByTestId("page-menu").selectOption(page);
  await drawn(pane);
  expect((await mapState(pane)).page.name).toBe(page);
}

export async function symbolsPage(pane: Page, search = "", showsUnused = false, opened: string[] = []) {
  const page = await pane.evaluate(({ search, showsUnused, opened }) => window.omstrEditorTesting!.mapSymbols(search, showsUnused, opened), { search, showsUnused, opened });
  if (!page) throw new Error("地図の記号のページの見え方が無い");
  return page;
}

export type SavedHiding = { underlay: string; hiddenEverywhere: string[]; hiddenInWhite: string[] };

export async function savedCourses(pane: Page): Promise<{ id: string; name: string; symbolHiding?: SavedHiding[]; drawsWholeMapInCircles?: boolean; omitsNorthLines?: boolean; mask?: { whiteContent: string } }[]> {
  return (JSON.parse(await committedProject(pane)) as { event: { courses: [] } }).event.courses;
}

export async function hiddenEverywhere(pane: Page, course: string): Promise<string[]> {
  const found = (await savedCourses(pane)).find((each) => each.name === course);
  return found?.symbolHiding?.find((hiding) => hiding.underlay === OCAD_UNDERLAY)?.hiddenEverywhere ?? [];
}

export async function hiddenInWhite(pane: Page, course: string): Promise<string[]> {
  const found = (await savedCourses(pane)).find((each) => each.name === course);
  return found?.symbolHiding?.find((hiding) => hiding.underlay === OCAD_UNDERLAY)?.hiddenInWhite ?? [];
}
