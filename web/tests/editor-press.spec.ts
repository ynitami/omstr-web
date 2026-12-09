import { readFileSync } from "node:fs";
import { expect, test, type Page } from "@playwright/test";
import { launchProjects, samplePhoto } from "./support/projects.ts";
import {
  chooseSlot,
  clickMap,
  committedProject,
  controlIds,
  controlPosition,
  COURSE_CONTROLS,
  drawn,
  mapState,
  enterStage,
  importProject,
  launchWithProject,
  openInEditor,
  pageOf,
  photoUnderlay,
  syntheticEvent,
  TWO_COURSES,
  type Point,
} from "./support/mapPage.ts";

const CONTROL_31 = { x: 40, y: -10 };

async function pressAndMove(page: Page, from: Point, pixels: Point) {
  const start = await pageOf(page, from);
  await page.mouse.move(start.x, start.y);
  await page.mouse.down();
  await page.mouse.move(start.x + pixels.x, start.y + pixels.y, { steps: 4 });
  await drawn(page);
  return start;
}

const LEG_MIDDLE = { x: 60, y: -5 };

function forkedRelayEvent() {
  const kinds: [string, string][] = [["S1", "start"], ["31", "control"], ["32", "control"], ["33", "control"], ["F1", "finish"]];
  const controls = kinds.map(([code, kind], index) => ({ id: code, code, kind: kind as "start" | "control" | "finish", at: { x: 20 * index, y: -10 * (index % 2) } }));
  const placed = (id: string, tag: string) => ({ control: { circleGaps: [], controlID: id, id: `${id}-${tag}` } });
  const project = syntheticEvent("Relay", controls, [], {
    forks: [{ id: "fork", branches: [{ id: "left", elements: [placed("31", "left")] }, { id: "right", elements: [placed("32", "right")] }] }],
    classes: [{ id: "relay", name: "Relay", relayLegs: [{ courseID: "R" }, { courseID: "R" }] }],
  });
  const event = project.event as Record<string, unknown>;
  event.courses = [{
    elements: [placed("S1", "start"), { fork: "fork" }, placed("33", "after"), placed("F1", "finish")],
    id: "R",
    kind: "relayLeg",
    legs: [],
    name: "R",
    omitsNorthLines: false,
    printScale: 10000,
    symbolHiding: [],
  }];
  return project;
}

test.describe("押す・引く・離す", () => {
  test("ThreePixelsIsAPressAndFivePixelsIsADrag", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-threshold");
    try {
      await enterStage(pane, 2);
      const before = await committedProject(pane);
      await pressAndMove(pane, CONTROL_31, { x: 3, y: 0 });
      await pane.mouse.up();
      await drawn(pane);
      const pressed = await mapState(pane);
      expect(pressed.selection && "code" in pressed.selection ? pressed.selection.code : null).toBe("31");
      expect(await committedProject(pane)).toBe(before);
      expect(pressed.undo.count).toBe(0);
      await pressAndMove(pane, CONTROL_31, { x: 5, y: 0 });
      await pane.mouse.up();
      await drawn(pane);
      const dragged = await mapState(pane);
      expect(dragged.undo.count).toBe(1);
      expect(controlPosition(await committedProject(pane), "control-31").x).toBeGreaterThan(CONTROL_31.x);
    } finally {
      await projects.close();
    }
  });

  test("ADragEndsWhenReleasedOutsideCancelledOrBlurred", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-drag-ends");
    try {
      await enterStage(pane, 2);
      const box = await pane.evaluate(() => window.omstrEditorTesting!.canvasBox());
      const endings: [string, () => Promise<void>][] = [
        ["outside", async () => {
          await pane.mouse.move(box.left + box.width + 40, box.top + box.height / 2, { steps: 4 });
          await pane.mouse.up();
        }],
        ["pointercancel", async () => {
          await pane.getByTestId("map-canvas").dispatchEvent("pointercancel", { pointerId: 1, bubbles: true });
          await pane.mouse.up();
        }],
        ["blur", async () => {
          await pane.evaluate(() => window.dispatchEvent(new Event("blur")));
          await pane.mouse.up();
        }],
      ];
      for (const [name, end] of endings) {
        await enterStage(pane, 3);
        await clickMap(pane, LEG_MIDDLE);
        expect((await mapState(pane)).selection?.kind, name).toBe("leg");
        await pressAndMove(pane, LEG_MIDDLE, { x: 0, y: 16 });
        expect((await mapState(pane)).lightensWhite, name).toBe(true);
        await end();
        await drawn(pane);
        const ended = await mapState(pane);
        expect(ended.lightensWhite, name).toBe(false);
        expect(ended.previewing, name).toBe(false);
        const undo = ended.undo.count;
        await clickMap(pane, { x: 60, y: -35 });
        const after = await mapState(pane);
        expect(after.undo.count, name).toBe(undo);
        expect(after.previewing, name).toBe(false);
        if (after.undo.count > 0) await pane.getByTestId("undo").click();
        await drawn(pane);
      }
    } finally {
      await projects.close();
    }
  });

  test("AControlOnAnotherForkBranchIsPickedAndMovedAsInRust", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-fork", forkedRelayEvent());
    try {
      await enterStage(pane, 2);
      await chooseSlot(pane, "select");
      const target = { code: "31", at: { x: 20, y: -10 } };
      const hit = await pane.evaluate((at) => window.omstrEditorTesting!.hitTest(at), target.at);
      expect(hit.picked).toEqual({ kind: "control", id: "31-left", code: "31" });
      await clickMap(pane, target.at);
      expect((await mapState(pane)).selection).toEqual(hit.picked);
      const to = { x: target.at.x + 2, y: target.at.y - 6 };
      await pressAndMove(pane, target.at, { x: 0, y: 0 });
      const end = await pageOf(pane, to);
      await pane.mouse.move(end.x, end.y, { steps: 6 });
      await pane.mouse.up();
      await drawn(pane);
      const moved = controlPosition(await committedProject(pane), target.code);
      expect(Math.hypot(moved.x - to.x, moved.y - to.y)).toBeLessThan(0.2);
    } finally {
      await projects.close();
    }
  });

  test("OnlyAPlainLeftButtonPressesTheMap", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-left-only");
    try {
      await enterStage(pane, 2);
      await chooseSlot(pane, "control");
      const before = await committedProject(pane);
      for (const point of [{ x: 60, y: -35 }, CONTROL_31]) {
        for (const press of [{ modifiers: ["Control" as const] }, { button: "right" as const }]) {
          await clickMap(pane, point, press);
          expect((await mapState(pane)).undo.count).toBe(0);
          expect(await committedProject(pane)).toBe(before);
          await pane.keyboard.press("Escape");
          await drawn(pane);
        }
      }
    } finally {
      await projects.close();
    }
  });

  test("TheRegistrationAndLatitudeToolsLeaveTheDocumentAlone", async ({ playwright, browserName }) => {
    const project = syntheticEvent("下絵のある計画", COURSE_CONTROLS, TWO_COURSES, { underlays: [photoUnderlay("underlay-photo")] });
    const projects = await launchProjects(playwright, browserName, "map-registration");
    try {
      await importProject(projects.page, "registration", project, { "underlay-photo": readFileSync(samplePhoto) });
      const pane = await openInEditor(projects.page, 0);
      const errors: string[] = [];
      pane.on("pageerror", (error) => errors.push(String(error)));
      await enterStage(pane, 1);
      const before = await committedProject(pane);
      for (const slot of ["register", "latLong"]) {
        await chooseSlot(pane, slot);
        await clickMap(pane, { x: 20, y: -20 });
        expect(await committedProject(pane), slot).toBe(before);
        expect((await mapState(pane)).undo.count, slot).toBe(0);
        await pane.keyboard.press("Escape");
        await pane.keyboard.press("Escape");
      }
      expect(errors).toEqual([]);
    } finally {
      await projects.close();
    }
  });

  test("ProductionIdsAreRandom", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-random-ids");
    try {
      await enterStage(pane, 2);
      const before = controlIds(await committedProject(pane));
      await chooseSlot(pane, "control");
      await clickMap(pane, { x: 60, y: -35 });
      await chooseSlot(pane, "control");
      await clickMap(pane, { x: 20, y: -35 });
      const added = controlIds(await committedProject(pane)).filter((id) => !before.includes(id));
      expect(added).toHaveLength(2);
      expect(new Set(added).size).toBe(2);
      for (const id of added) expect(id).not.toMatch(/^0{8}-0{4}-0{4}-0{4}-0{10}[0-9a-f]{2}$/);
    } finally {
      await projects.close();
    }
  });
});
