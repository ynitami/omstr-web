import { expect, test, type Page } from "@playwright/test";
import { launchProjects } from "./support/projects.ts";
import {
  chooseSlot,
  clickMap,
  moveCardOffTheMap,
  committedProject,
  controlPosition,
  COURSE_CONTROLS,
  drawn,
  enterStage,
  importProject,
  mapState,
  openInEditor,
  pageOf,
  syntheticEvent,
  TWO_COURSES,
  type ControlSpec,
  type Point,
} from "./support/mapPage.ts";

const GROUP_CONTROLS: ControlSpec[] = [
  { id: "S1", code: "S1", kind: "start", at: { x: 0, y: 0 } },
  { id: "31", code: "31", at: { x: 40, y: 0 } },
  { id: "32", code: "32", at: { x: 40, y: -30 } },
  { id: "33", code: "33", at: { x: 80, y: -30 } },
  { id: "F1", code: "F1", kind: "finish", at: { x: 100, y: 0 } },
  { id: "34", code: "34", at: { x: 60, y: -50 } },
];

function groupEvent() {
  const project = syntheticEvent("Jynkänvuori のコース設定", GROUP_CONTROLS, []);
  const event = project.event as Record<string, unknown>;
  event.courses = [{
    elements: ["S1", "31", "32", "33", "F1"].map((code) => ({ control: { circleGaps: [], controlID: code, id: `A-${code}` } })),
    id: "A",
    kind: "individual",
    legs: [],
    name: "A",
    omitsNorthLines: false,
    printScale: 10000,
    symbolHiding: [],
  }];
  return project;
}

function bentLegEvent() {
  const project = syntheticEvent("曲げ点のある計画", COURSE_CONTROLS, TWO_COURSES);
  const courses = (project.event as { courses: Record<string, unknown>[] }).courses;
  courses[0].legs = [{ from: "control-31", gaps: [], id: "leg-31-32", lengthMeasure: "straight", shape: [{ bend: { x: 60, y: -30 } }, {}], to: "control-32" }];
  return project;
}

async function openEvent(playwright: Parameters<typeof launchProjects>[0], browserName: string, label: string, project: ReturnType<typeof syntheticEvent>) {
  const projects = await launchProjects(playwright, browserName, label);
  await importProject(projects.page, label, project);
  const pane = await openInEditor(projects.page, 0);
  await enterStage(pane, 2);
  await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 50, y: -30 }, 6));
  await drawn(pane);
  return { projects, pane };
}

async function dragWith(page: Page, modifier: "Shift" | "Alt", from: Point, to: Point): Promise<void> {
  const start = await pageOf(page, from);
  const end = await pageOf(page, to);
  await page.mouse.move(start.x, start.y);
  await page.keyboard.down(modifier);
  await page.mouse.down();
  await page.mouse.move(end.x, end.y, { steps: 8 });
  await page.mouse.up();
  await page.keyboard.up(modifier);
  await drawn(page);
}

function codeOf(member: { kind: string } & Record<string, unknown>): string | null {
  return "code" in member ? (member.code as string | null) : null;
}

async function groupCodes(page: Page): Promise<string[]> {
  return (await mapState(page)).group.map((member) => `${member.kind}:${codeOf(member)}`);
}

async function courseCodes(page: Page): Promise<string[]> {
  const event = (JSON.parse(await committedProject(page)) as { event: { controls: { id: string; code: string }[]; courses: { elements: { control?: { controlID: string } }[] }[] } }).event;
  return event.courses[0].elements.flatMap((element) => (element.control ? [event.controls.find((control) => control.id === element.control!.controlID)!.code] : []));
}

function positionOfCode(projectJson: string, code: string): Point | null {
  const controls = (JSON.parse(projectJson) as { event: { controls: { code: string; position: Point }[] } }).event.controls;
  return controls.find((control) => control.code === code)?.position ?? null;
}

function expectNear(point: Point | null, x: number, y: number): void {
  expect(point).not.toBeNull();
  expect(point!.x).toBeCloseTo(x, 3);
  expect(point!.y).toBeCloseTo(y, 3);
}

test.describe("修飾とダブルクリック", () => {
  test("ShiftClickAddsAndRemoves", async ({ playwright, browserName }) => {
    const { projects, pane } = await openEvent(playwright, browserName, "modifiers-shift-click", groupEvent());
    try {
      await clickMap(pane, { x: 40, y: 0 });
      const selected = (await mapState(pane)).selection;
      expect(selected && codeOf(selected)).toBe("31");
      await moveCardOffTheMap(pane);
      await clickMap(pane, { x: 80, y: -30 }, { modifiers: ["Shift"] });
      await moveCardOffTheMap(pane);
      await clickMap(pane, { x: 60, y: -50 }, { modifiers: ["Shift"] });
      expect(await groupCodes(pane)).toEqual(["control:31", "control:33", "poolControl:34"]);
      await moveCardOffTheMap(pane);
      await clickMap(pane, { x: 40, y: 0 }, { modifiers: ["Shift"] });
      expect(await groupCodes(pane)).toEqual(["control:33", "poolControl:34"]);

      await moveCardOffTheMap(pane);
      const before = await committedProject(pane);
      const start = await pageOf(pane, { x: 80, y: -30 });
      const end = await pageOf(pane, { x: 90, y: -35 });
      await pane.mouse.move(start.x, start.y);
      await pane.mouse.down();
      await pane.mouse.move(end.x, end.y, { steps: 8 });
      await pane.mouse.up();
      await drawn(pane);
      const moved = await committedProject(pane);
      expectNear(positionOfCode(moved, "33"), 90, -35);
      expectNear(positionOfCode(moved, "34"), 70, -55);
      expectNear(positionOfCode(moved, "31"), 40, 0);
      expect((await mapState(pane)).undo.name).toBe("2 個を動かす");
      await pane.getByTestId("undo").click();
      await drawn(pane);
      expect(await committedProject(pane)).toBe(before);
      await moveCardOffTheMap(pane);
      await clickMap(pane, { x: 60, y: -50 }, { modifiers: ["Shift"] });
      const single = await mapState(pane);
      expect(single.selection && codeOf(single.selection)).toBe("33");
      expect(single.group.length).toBeLessThanOrEqual(1);
    } finally {
      await projects.close();
    }
  });

  test("ShiftDragFromEmptyEnclosesControls", async ({ playwright, browserName }) => {
    const { projects, pane } = await openEvent(playwright, browserName, "modifiers-shift-drag", groupEvent());
    try {
      await dragWith(pane, "Shift", { x: 30, y: 10 }, { x: 50, y: -40 });
      const state = await mapState(pane);
      expect(await groupCodes(pane)).toEqual(["control:31", "control:32"]);
      expect(state.selection).toBeNull();
    } finally {
      await projects.close();
    }
  });

  test("OptionDragDuplicatesBesideTheAnchor", async ({ playwright, browserName }) => {
    const { projects, pane } = await openEvent(playwright, browserName, "modifiers-option-drag", groupEvent());
    try {
      const before = await committedProject(pane);
      await clickMap(pane, { x: 40, y: 0 });
      await dragWith(pane, "Alt", { x: 40, y: -30 }, { x: 55, y: -15 });
      expect(await courseCodes(pane)).toEqual(["S1", "31", "35", "32", "33", "F1"]);
      const duplicated = await committedProject(pane);
      expectNear(positionOfCode(duplicated, "35"), 55, -15);
      expectNear(positionOfCode(duplicated, "32"), 40, -30);
      const state = await mapState(pane);
      expect(state.selection && codeOf(state.selection)).toBe("35");
      expect(state.undo.name).toBe("複製");
      await pane.getByTestId("undo").click();
      await drawn(pane);
      expect(await courseCodes(pane)).toEqual(["S1", "31", "32", "33", "F1"]);
      expect(positionOfCode(await committedProject(pane), "35")).toBeNull();
      expect(await committedProject(pane)).toBe(before);
    } finally {
      await projects.close();
    }
  });

  test("ADoubleClickFinishesALine", async ({ playwright, browserName }) => {
    const { projects, pane } = await openEvent(playwright, browserName, "modifiers-double-click", groupEvent());
    try {
      await enterStage(pane, 3);
      await chooseSlot(pane, "special");
      await clickMap(pane, { x: 10, y: -50 });
      await clickMap(pane, { x: 30, y: -55 });
      expect((await mapState(pane)).pendingPoints).toBe(2);
      await clickMap(pane, { x: 50, y: -50 }, { clickCount: 2 });
      expect((await mapState(pane)).pendingPoints).toBe(0);
      const symbols = (JSON.parse(await committedProject(pane)) as { event: { specialSymbols: { points: Point[] }[] } }).event.specialSymbols;
      expect(symbols.map((symbol) => symbol.points.length)).toEqual([3]);
    } finally {
      await projects.close();
    }
  });

  test("ADoubleClickOnABendTogglesCornerAndSmooth", async ({ playwright, browserName }) => {
    const { projects, pane } = await openEvent(playwright, browserName, "modifiers-double-click-bend", bentLegEvent());
    try {
      await clickMap(pane, { x: 50, y: -20 });
      const leg = (await mapState(pane)).selection;
      expect(leg?.kind).toBe("leg");
      await clickMap(pane, { x: 60, y: -30 });
      expect((await mapState(pane)).selection?.kind).toBe("bend");
      expect((await mapState(pane)).undo.count).toBe(0);
      await clickMap(pane, { x: 60, y: -30 }, { clickCount: 2 });
      const state = await mapState(pane);
      expect(state.undo.name).toBe("角とスムーズを切り替える");
      expect(state.undo.count).toBe(1);
      expect(controlPosition(await committedProject(pane), "control-31")).toEqual({ x: 40, y: -10 });
    } finally {
      await projects.close();
    }
  });
});
