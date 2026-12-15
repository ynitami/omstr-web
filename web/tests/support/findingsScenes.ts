import { expect, type Page } from "@playwright/test";
import { drawn, mapState, openInEditor, syntheticEvent, forkedRelayEvent, waitSaved, type ControlSpec, type CourseSpec } from "./mapPage.ts";

export const VERSION_ONE = { id: "omstr.course-checks", version: 1 };
export const UNBUNDLED = { id: "omstr.course-checks", version: 99 };

export function relayWithTeams(ruleSet: { id: string; version: number } = VERSION_ONE) {
  const project = forkedRelayEvent();
  const event = project.event as Record<string, unknown>;
  event.ruleSet = ruleSet;
  event.teams = [
    { classID: "relay", id: "team-1", name: "チーム 1", number: 1 },
    { classID: "relay", id: "team-2", name: "チーム 2", number: 2 },
  ];
  return project;
}

export function withRuleSet(name: string, controls: ControlSpec[], courses: CourseSpec[], ruleSet: { id: string; version: number }, extra: Record<string, unknown> = {}) {
  return syntheticEvent(name, controls, courses, { ruleSet, ...extra });
}

export async function checkedState(pane: Page) {
  await expect.poll(async () => (await mapState(pane)).findings.checking).toBe(false);
  return mapState(pane);
}

export async function openFindingsPage(pane: Page): Promise<void> {
  await pane.getByTestId("top-findings").click();
  await drawn(pane);
  await expect.poll(async () => (await mapState(pane)).page.name).toBe("findings");
}

export async function pressOnMap(pane: Page, key: string): Promise<void> {
  await pane.getByTestId("map-canvas").focus();
  await pane.keyboard.press(key);
  await drawn(pane);
}

export async function reopenEditor(pane: Page, label: string): Promise<void> {
  await waitSaved(pane);
  await pane.getByTestId("back-to-list").click();
  await pane.waitForURL(/\/projects/);
  const names = await pane.getByTestId("project-list").locator("li").evaluateAll((items) => items.map((item) => item.textContent ?? ""));
  await openInEditor(pane, names.findIndex((name) => name.includes(label)));
}

export async function findingTexts(pane: Page): Promise<string[]> {
  return pane.getByTestId("finding-row").evaluateAll((rows) => rows.map((row) => (row.textContent ?? "").trim()));
}

type Placed = { control: { circleGaps: never[]; controlID: string; id: string } };

function placedControl(id: string, tag: string): Placed {
  return { control: { circleGaps: [], controlID: id, id: tag } };
}

function course(id: string, name: string, elements: unknown[]) {
  return { elements, id, kind: "individual", legs: [], name, omitsNorthLines: false, printScale: 10000, symbolHiding: [] };
}

export function sharedControlEvent(extra: Record<string, unknown> = {}) {
  const controls: ControlSpec[] = [
    { id: "s", code: "S1", kind: "start", at: { x: 0, y: 0 } },
    { id: "a", code: "31", at: { x: 40, y: 0 } },
    { id: "b", code: "32", at: { x: 40, y: -30 } },
    { id: "f", code: "F1", kind: "finish", at: { x: 80, y: 0 } },
  ];
  const project = syntheticEvent("Jynkänvuori のコース設定", controls, [], extra);
  const event = project.event as { controls: { id: string; description: Record<string, string> }[]; courses: unknown[] };
  event.controls.find((control) => control.id === "b")!.description = { feature: "1.13" };
  const codes: Record<string, string> = { s: "S1", a: "31", b: "32", f: "F1" };
  event.courses = [
    course("A", "A", ["s", "a", "b", "f"].map((id) => placedControl(id, `A-${codes[id]}`))),
    course("B", "B", ["s", "a", "f"].map((id) => placedControl(id, `B-${codes[id]}`))),
  ];
  return project;
}

export function forkedRelayCourses(names: [string, string, string[]][]) {
  const kinds: [string, "start" | "control" | "finish", number, number][] = [
    ["S1", "start", 10, -10], ["31", "control", 30, -20], ["45", "control", 55, -5], ["47", "control", 60, -60],
    ["52", "control", 80, -20], ["F1", "finish", 90, -20], ["61", "control", 40, -70], ["62", "control", 70, -75], ["70", "control", 20, -80],
  ];
  const controls: ControlSpec[] = kinds.map(([code, kind, x, y]) => ({ id: `control-${code}`, code, kind, at: { x, y } }));
  const project = syntheticEvent("Jynkänvuori のコース設定", controls, []);
  const event = project.event as { courses: unknown[]; forks: unknown[] };
  event.forks = names.map(([id, , branches]) => ({
    id: `fork-${id}`,
    branches: branches.map((code, index) => ({ id: `branch-${id}-${index}`, elements: [placedControl(`control-${code}`, `${id}-${code}`)] })),
  }));
  event.courses = names.map(([id, name]) =>
    course(id, name, [placedControl("control-S1", `${id}-S1`), placedControl("control-31", `${id}-31`), { fork: `fork-${id}` }, placedControl("control-52", `${id}-52`), placedControl("control-F1", `${id}-F1`)]),
  );
  return project;
}

export function relayTreeEvent() {
  return forkedRelayCourses([["relay-1", "リレー 1 走", ["45", "47"]], ["relay-2", "リレー 2 走", ["61", "62"]]]);
}

export async function chooseCourse(pane: Page, id: string | null): Promise<void> {
  await pane.getByTestId("course-picker").selectOption(id ?? "");
  await drawn(pane);
  await expect.poll(async () => (await mapState(pane)).course).toBe(id);
}

export async function rowWithHeading(pane: Page, heading: string) {
  const rows = (await mapState(pane)).findings.rows.filter((row) => row.heading === heading);
  expect(rows.length, `${heading} の行`).toBe(1);
  return pane.getByTestId("finding-row").filter({ has: pane.getByTestId("finding-heading").getByText(heading, { exact: true }) });
}
