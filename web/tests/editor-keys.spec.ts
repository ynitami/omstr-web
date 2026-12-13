import { expect, test, type Page } from "@playwright/test";
import { chooseSlot, clickMap, committedProject, drawn, mapState, mapView, enterStage, launchWithProject } from "./support/mapPage.ts";

const CONTROL_32 = { x: 80, y: 0 };

async function press(page: Page, key: string) {
  await page.keyboard.press(key);
  await drawn(page);
}

async function focusMap(page: Page) {
  await page.getByTestId("map-canvas").focus();
}

function selectedCode(state: Awaited<ReturnType<typeof mapState>>): string | null {
  return state.selection && "code" in state.selection ? state.selection.code : null;
}

test.describe("キー", () => {
  test("ATextFieldKeepsItsKeys", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-text-field");
    try {
      await enterStage(pane, 2);
      await chooseSlot(pane, "control");
      await clickMap(pane, { x: 60, y: -35 });
      await chooseSlot(pane, "select");
      await clickMap(pane, CONTROL_32);
      const before = await mapState(pane);
      const project = await committedProject(pane);
      expect(before.undo.count).toBe(1);
      expect(selectedCode(before)).toBe("32");
      await pane.evaluate(() => {
        const field = document.createElement("input");
        field.dataset.testid = "test-field";
        document.body.append(field);
      });
      const field = pane.getByTestId("test-field");
      await field.focus();
      for (const key of ["c", "v", "Delete", "Backspace", "Escape", "Enter", "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "1", "2", "3", "4", "9", " ", "ControlOrMeta+a", "ControlOrMeta+c", "ControlOrMeta+v", "ControlOrMeta+x", "ControlOrMeta+z"]) {
        await press(pane, key);
        const after = await mapState(pane);
        expect(after.tool, key).toEqual(before.tool);
        expect(after.stage, key).toBe(before.stage);
        expect(after.selection, key).toEqual(before.selection);
        expect(after.undo, key).toEqual(before.undo);
        expect(after.revision, key).toBe(before.revision);
      }
      expect(await committedProject(pane)).toBe(project);
      await field.fill("");
      await field.press("c");
      await expect(field).toHaveValue("c");
      expect((await mapState(pane)).tool).toEqual(before.tool);
    } finally {
      await projects.close();
    }
  });

  test("TheMapStopsBrowserDefaultsOnlyForItsOwnKeys", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-key-defaults");
    try {
      await enterStage(pane, 2);
      await pane.evaluate(() => {
        window.addEventListener("keydown", (event) => {
          document.body.dataset.lastKey = `${event.key}:${event.defaultPrevented}`;
        });
      });
      const scrolled = await pane.evaluate(() => document.scrollingElement!.scrollTop);
      const used = ["ControlOrMeta+s", "ControlOrMeta+z", "ControlOrMeta+Shift+z", "ControlOrMeta+=", "ControlOrMeta+-", "ControlOrMeta+0", "ControlOrMeta+ArrowUp", "ControlOrMeta+ArrowDown", " ", "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Delete", "Backspace", "1", "2", "3", "4", "9"];
      for (const key of used) {
        await focusMap(pane);
        await press(pane, key);
        await expect(pane.locator("body"), key).toHaveAttribute("data-last-key", /:true$/);
      }
      expect(await pane.evaluate(() => document.scrollingElement!.scrollTop)).toBe(scrolled);
      for (const key of ["ControlOrMeta+l", "ControlOrMeta+r"]) {
        await focusMap(pane);
        await press(pane, key);
        await expect(pane.locator("body"), key).toHaveAttribute("data-last-key", /:false$/);
      }
    } finally {
      await projects.close();
    }
  });

  test("ALetterChoosesOnlyAToolOnTheCurrentStagesDock", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-letters");
    try {
      await enterStage(pane, 2);
      await focusMap(pane);
      await press(pane, "c");
      expect((await mapState(pane)).tool.slot).toBe("control");
      await press(pane, "a");
      await press(pane, "w");
      const state = await mapState(pane);
      expect(state.tool.slot).toBe("control");
      expect(state.stage).toBe(2);
      await press(pane, "Shift+V");
      expect((await mapState(pane)).tool.slot).toBe("select");
      await enterStage(pane, 4);
      await focusMap(pane);
      await press(pane, "a");
      expect((await mapState(pane)).tool.slot).toBe("printArea");
      await press(pane, "d");
      expect((await mapState(pane)).tool.slot).toBe("descriptionTable");
    } finally {
      await projects.close();
    }
  });

  test("EscapeDropsUnfinishedVerticesThenReturnsToSelection", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-escape");
    try {
      await enterStage(pane, 3);
      await chooseSlot(pane, "special");
      const special = (await mapState(pane)).tool;
      await clickMap(pane, { x: 10, y: -40 });
      await clickMap(pane, { x: 30, y: -40 });
      expect((await mapState(pane)).pendingPoints).toBe(2);
      await press(pane, "Escape");
      const dropped = await mapState(pane);
      expect(dropped.pendingPoints).toBe(0);
      expect(dropped.tool).toEqual(special);
      await press(pane, "Escape");
      expect((await mapState(pane)).tool.slot).toBe("select");
    } finally {
      await projects.close();
    }
  });

  test("DeleteReturnAndArrowsEditTheSelection", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-edit-keys");
    try {
      await enterStage(pane, 2);
      const fitted = await mapView(pane);
      await clickMap(pane, CONTROL_32);
      expect(selectedCode(await mapState(pane))).toBe("32");
      await press(pane, "ArrowUp");
      expect(selectedCode(await mapState(pane))).toBe("31");
      await press(pane, "ArrowDown");
      expect(selectedCode(await mapState(pane))).toBe("32");
      const revision = (await mapState(pane)).revision;
      await press(pane, "Delete");
      const deleted = await mapState(pane);
      expect(deleted.revision).toBe(revision + 1);
      expect(deleted.undo.count).toBe(1);
      await pane.evaluate(([centre, scale]) => window.omstrEditorTesting!.setViewport(centre, scale), [fitted.centre, fitted.pointsPerMm] as const);
      await drawn(pane);

      await enterStage(pane, 3);
      await chooseSlot(pane, "special");
      await clickMap(pane, { x: 10, y: -40 });
      await clickMap(pane, { x: 30, y: -40 });
      await clickMap(pane, { x: 20, y: -25 });
      expect((await mapState(pane)).pendingPoints).toBe(3);
      await press(pane, "Enter");
      const finished = await mapState(pane);
      expect(finished.pendingPoints).toBe(0);
      expect(finished.undo.count).toBe(2);
    } finally {
      await projects.close();
    }
  });
});
