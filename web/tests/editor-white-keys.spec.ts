import { expect, test } from "@playwright/test";
import { drawn, enterStage, launchWithProject, mapState } from "./support/mapPage.ts";
import { cc, chosenRows, forkedLineEvent, clickRow, lineEvent, maskList, note, openWhitePage, pressInList, pressKey, savedMask, sectionBounds, selectedSection, undoName, type SectionSpec } from "./support/whitePage.ts";

const ROW_HEIGHT = 22;

async function rowsName(pane: Parameters<typeof maskList>[0]): Promise<string | null> {
  const shown = (await maskList(pane)).panel;
  return shown.kind === "rows" ? shown.name : null;
}

async function listScrollTop(pane: Parameters<typeof maskList>[0]): Promise<{ top: number; height: number }> {
  return pane.getByTestId("mask-list").locator(".mask-rows").evaluate((rows) => ({ top: rows.scrollTop, height: rows.clientHeight }));
}

test.describe("白の行のキー", () => {
  test("ArrowsMoveAndExtendTheRowsAndSkipForkRows", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-keys-arrows", forkedLineEvent([], true));
    try {
      await openWhitePage(pane);
      expect((await maskList(pane)).rows.map((row) => row.order)).toEqual(["1", "2", "3", "4", "5", "6", "分岐", "8"]);
      await pressInList(pane, "ArrowDown");
      expect(await chosenRows(pane)).toEqual([0]);
      await pressInList(pane, "ArrowUp");
      expect(await chosenRows(pane)).toEqual([0]);

      await clickRow(pane, 5);
      await pressInList(pane, "ArrowDown");
      expect(await chosenRows(pane)).toEqual([7]);
      expect((await maskList(pane)).reveal).toBe(7);
      await pressInList(pane, "Shift+ArrowUp");
      expect(await chosenRows(pane)).toEqual([5, 7]);
      await pressInList(pane, "Shift+ArrowUp");
      expect(await rowsName(pane)).toBe("5→8");
      await pressInList(pane, "Shift+ArrowDown");
      expect(await chosenRows(pane)).toEqual([5, 7]);
      expect((await maskList(pane)).reveal).toBe(5);
      await pressInList(pane, "ArrowUp");
      expect(await chosenRows(pane)).toEqual([4]);
      await expect(pane.getByTestId("mask-list")).toBeFocused();
    } finally {
      await projects.close();
    }
  });

  test("ArrowsFromASectionStartRowsJustOutsideIt", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-keys-outside", forkedLineEvent([{ id: "s", first: 2, last: 3 }]));
    try {
      await openWhitePage(pane);
      await clickRow(pane, 2);
      expect(await selectedSection(pane)).toBe("s");
      await pressInList(pane, "ArrowDown");
      expect(await chosenRows(pane)).toEqual([4]);
      expect(await selectedSection(pane)).toBeNull();
      await clickRow(pane, 3);
      await pressInList(pane, "ArrowUp");
      expect(await chosenRows(pane)).toEqual([1]);
      await pressInList(pane, "ArrowDown");
      expect(await chosenRows(pane)).toEqual([2]);
    } finally {
      await projects.close();
    }
  });

  test("ReturnSelectsTheSectionOfTheRowsAndCyclesOnASharedRow", async ({ playwright, browserName }) => {
    const sections: SectionSpec[] = [
      { id: "upper", first: 1, last: 3 },
      { id: "middle", first: 3, last: 3 },
      { id: "lower", first: 3, last: 5 },
    ];
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-keys-return", forkedLineEvent(sections));
    try {
      await openWhitePage(pane);
      await pressInList(pane, "ArrowDown");
      await pressInList(pane, "ArrowDown");
      await pressInList(pane, "Shift+ArrowDown");
      expect(await chosenRows(pane)).toEqual([1, 2]);
      await pressInList(pane, "Enter");
      expect(await selectedSection(pane)).toBe("upper");
      await pressInList(pane, "Enter");
      expect(await selectedSection(pane)).toBe("upper");

      await pressInList(pane, "ArrowDown");
      expect(await chosenRows(pane)).toEqual([4]);
      await pressInList(pane, "ArrowUp");
      expect(await chosenRows(pane)).toEqual([3]);
      await pressInList(pane, "Enter");
      expect(await selectedSection(pane)).toBe("upper");
      await pressInList(pane, "Enter");
      expect(await selectedSection(pane)).toBe("middle");
      await pressInList(pane, "Enter");
      expect(await selectedSection(pane)).toBe("lower");
      await pressInList(pane, "Enter");
      expect(await selectedSection(pane)).toBe("upper");

      await clickRow(pane, 0);
      await pressInList(pane, "Shift+ArrowDown");
      await pressInList(pane, "Enter");
      expect(await selectedSection(pane)).toBeNull();
      expect(await rowsName(pane)).toBe("1→2");

      await clickRow(pane, 4);
      expect(await selectedSection(pane)).toBe("lower");
      await pressInList(pane, "Enter");
      expect(await selectedSection(pane)).toBe("lower");
    } finally {
      await projects.close();
    }
  });

  test("DeleteRemovesTheSelectedSectionFromTheListOrAnEmptyMap", async ({ playwright, browserName }) => {
    const sections: SectionSpec[] = [
      { id: "first", first: 1, last: 2 },
      { id: "second", first: 3, last: 4 },
    ];
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-keys-delete", forkedLineEvent(sections));
    try {
      await openWhitePage(pane);
      await clickRow(pane, 1);
      await pressInList(pane, "Backspace");
      expect(await sectionBounds(pane)).toEqual([[cc(3), cc(4)]]);
      expect(await note(pane)).toBe("2→3 を消しました（⌘Z で戻ります）");
      expect(await undoName(pane)).toBe("マスク区間を消す");
      await pressKey(pane, "ControlOrMeta+z");
      expect(await selectedSection(pane)).toBe("first");
      expect((await maskList(pane)).reveal).toBe(1);

      await clickRow(pane, 0);
      await pressInList(pane, "Delete");
      expect((await savedMask(pane))!.sections).toHaveLength(2);

      await clickRow(pane, 1);
      await pane.getByTestId("page-menu").selectOption("mapSymbols");
      await drawn(pane);
      await pressKey(pane, "Backspace");
      expect((await savedMask(pane))!.sections, "地図の記号のページでは消さない").toHaveLength(2);
      await pane.getByTestId("page-menu").selectOption("white");
      await drawn(pane);
      await clickRow(pane, 1);
      await pressKey(pane, "Backspace");
      expect(await sectionBounds(pane)).toEqual([[cc(3), cc(4)]]);
    } finally {
      await projects.close();
    }
  });

  test("TheMapRingsTheChosenRowsAndOutlinesTheSelectedSection", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-keys-rings", forkedLineEvent([{ id: "first", first: 1, last: 2 }]));
    try {
      await openWhitePage(pane);
      const kinds = () => pane.evaluate(() => window.omstrEditorTesting!.overlayKinds());
      expect(await kinds()).not.toContain("mask-outline");
      await clickRow(pane, 3);
      await clickRow(pane, 4, { shift: true });
      const rings = await pane.evaluate(() => window.omstrEditorTesting!.overlayAnchors("mask-row"));
      expect(rings.map((point) => [Math.round(point.x), Math.round(point.y)])).toEqual([
        [55, -30],
        [70, -30],
      ]);
      expect(await kinds()).not.toContain("mask-outline");

      await clickRow(pane, 1);
      expect(await kinds()).not.toContain("mask-row");
      expect(await kinds()).toContain("mask-outline");

      await enterStage(pane, 2);
      expect(await kinds()).not.toContain("mask-outline");
    } finally {
      await projects.close();
    }
  });

  test("RevealingARowScrollsTheListBoxJustFarEnoughToShowIt", async ({ playwright, browserName }) => {
    const project = lineEvent({ count: 30, spacing: 5, name: "長い" });
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-keys-reveal", project);
    try {
      await openWhitePage(pane);
      const start = await listScrollTop(pane);
      expect(start.top).toBe(0);
      expect(start.height).toBe(12 * ROW_HEIGHT);
      await pressInList(pane, "ArrowUp");
      expect(await chosenRows(pane)).toEqual([29]);
      const bottom = await listScrollTop(pane);
      expect(bottom.top).toBeCloseTo(30 * ROW_HEIGHT - bottom.height, 0);
      for (let step = 0; step < 12; step += 1) await pressInList(pane, "ArrowUp");
      expect(await chosenRows(pane)).toEqual([17]);
      expect((await listScrollTop(pane)).top).toBeCloseTo(17 * ROW_HEIGHT, 0);
    } finally {
      await projects.close();
    }
  });

  test("EscapeClosesTheRowsASelectionOpenedButKeepsThePressedRow", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "white-keys-escape", forkedLineEvent([{ id: "first", first: 1, last: 2 }]));
    try {
      await openWhitePage(pane);
      await clickRow(pane, 1);
      expect(await selectedSection(pane)).toBe("first");
      expect((await mapState(pane)).escapeStep).toBe("maskSection");
      await pressKey(pane, "Escape");
      expect(await selectedSection(pane)).toBeNull();

      await clickRow(pane, 2);
      await pressInList(pane, "Escape");
      expect(await selectedSection(pane)).toBeNull();
      expect((await mapState(pane)).page.name).toBe("white");
    } finally {
      await projects.close();
    }
  });
});
