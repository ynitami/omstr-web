import { expect, test, type Page } from "@playwright/test";
import { committedProject, dragMap, drawn, launchWithProject, mapState } from "./support/mapPage.ts";
import { chooseCourse, launchOcad, openPage } from "./support/mapSymbolsPage.ts";
import { reopenEditor } from "./support/findingsScenes.ts";
import { clickRow, lineEvent, openWhitePage } from "./support/whitePage.ts";

type Edit = { name: string; run: (pane: Page) => Promise<void> };

async function change(pane: Page, testid: string, value: string): Promise<void> {
  await pane.getByTestId(testid).fill(value);
  await pane.getByTestId(testid).dispatchEvent("change");
  await drawn(pane);
}

async function openVegetation(pane: Page): Promise<void> {
  await openPage(pane, "mapSymbols");
  if (!(await pane.getByTestId("hide-everywhere-406.0").isVisible())) await pane.getByTestId("open-group-植生 4xx").click();
}

const EDITS: Edit[] = [
  {
    name: "白の濃さ",
    run: async (pane) => {
      await openPage(pane, "white");
      await change(pane, "white-opacity", "60");
    },
  },
  {
    name: "白の中に出すもの",
    run: async (pane) => {
      await openPage(pane, "white");
      await pane.getByTestId("white-content-mapWithoutHiddenSymbols").click();
      await drawn(pane);
    },
  },
  {
    name: "全体で隠す",
    run: async (pane) => {
      await openVegetation(pane);
      await pane.getByTestId("hide-everywhere-406.0").click();
      await drawn(pane);
    },
  },
  {
    name: "白の中で隠す",
    run: async (pane) => {
      await openVegetation(pane);
      await pane.getByTestId("hide-inWhite-403.0").click();
      await drawn(pane);
    },
  },

  {
    name: "ほかのコースへ写す",
    run: async (pane) => {
      await openPage(pane, "mapSymbols");
      await pane.getByTestId("symbol-hiding-menu").click();
      await pane.getByTestId("symbol-hiding-copy").click();
      await pane.getByTestId("copy-target-RB").check();
      await pane.getByTestId("copy-hiding-confirm").click();
      await drawn(pane);
    },
  },
  {
    name: "円の中に地図の全体",
    run: async (pane) => {
      await openPage(pane, "mapSymbols");
      await pane.getByTestId("whole-map-in-circles").check();
      await drawn(pane);
    },
  },
  {
    name: "磁北線を描かない",
    run: async (pane) => {
      await openPage(pane, "northLines");
      await pane.getByTestId("course-north-lines-omit").click();
      await drawn(pane);
    },
  },
  {
    name: "描く磁北線",
    run: async (pane) => {
      await openPage(pane, "northLines");
      await pane.getByTestId("drawn-north-lines").selectOption("wholeMap");
      await drawn(pane);
    },
  },
  {
    name: "記号の大きさ",
    run: async (pane) => {
      await pane.getByTestId("page-menu").selectOption("courseSettings");
      await drawn(pane);
      await change(pane, "course-symbol-size", "80");
    },
  },
  {
    name: "地図の縮尺",
    run: async (pane) => {
      await pane.getByTestId("page-menu").selectOption("underlays");
      await drawn(pane);
      await change(pane, "map-scale", "15000");
    },
  },
];

const SECTION_EDITS: Edit[] = [
  {
    name: "行から区間を作る",
    run: async (pane) => {
      await clickRow(pane, 1);
      await clickRow(pane, 3, { shift: true });
      await pane.getByTestId("mask-show-window").click();
      await drawn(pane);
    },
  },
  { name: "Shift-クリックで広げる", run: (pane) => clickRow(pane, 4, { shift: true }) },
  { name: "Shift-クリックで狭める", run: (pane) => clickRow(pane, 3, { shift: true }) },
  {
    name: "区間の形",
    run: async (pane) => {
      await pane.getByTestId("mask-section-style-corridor").click();
      await drawn(pane);
    },
  },
  {
    name: "区間の大きさ",
    run: async (pane) => {
      await pane.getByTestId("mask-section-size").fill("8");
      await pane.getByTestId("mask-section-size").press("Enter");
      await drawn(pane);
    },
  },
  { name: "白の残し", run: (pane) => change(pane, "keep-clear", "40") },
  {
    name: "区間を消す",
    run: async (pane) => {
      await clickRow(pane, 2);
      await pane.getByTestId("mask-section-menu").click();
      await pane.getByTestId("mask-section-remove").click();
      await drawn(pane);
    },
  },
  {
    name: "手修正を描く",
    run: async (pane) => {
      await pane.getByTestId("mask-draw").click();
      await pane.getByTestId("mask-draw-addWhite-rectangle").click();
      await drawn(pane);
      await dragMap(pane, { x: 40, y: -50 }, { x: 60, y: -40 });
      await drawn(pane);
    },
  },
  {
    name: "手修正を消す",
    run: async (pane) => {
      await pane.getByTestId("mask-edit-menu-1").click();
      await pane.getByTestId("mask-edit-remove-1").click();
      await drawn(pane);
    },
  },
];

async function undoesEachInOneStep(pane: Page, edits: Edit[]): Promise<void> {
  for (const edit of edits) {
    const before = await committedProject(pane);
    const count = (await mapState(pane)).undo.count;
    await edit.run(pane);
    const after = await committedProject(pane);
    expect(eventOf(after), edit.name).not.toEqual(eventOf(before));
    expect((await mapState(pane)).undo.count, edit.name).toBe(count + 1);

    await pane.getByTestId("undo").click();
    await drawn(pane);
    expect(eventOf(await committedProject(pane)), edit.name).toEqual(eventOf(before));
    await pane.getByTestId("redo").click();
    await drawn(pane);
    expect(eventOf(await committedProject(pane)), edit.name).toEqual(eventOf(after));
  }
}

function eventOf(projectJson: string): unknown {
  return (JSON.parse(projectJson) as { event: unknown }).event;
}

test.describe("白と特設の取り消し", () => {
  test("EveryWhiteAndSpecialEditUndoesInOneStepAndSurvivesReopening", async ({ playwright, browserName }) => {
    test.slow();
    const { window, pane } = await launchOcad(playwright, browserName, "white-undo");
    try {
      await chooseCourse(pane, "A");
      await undoesEachInOneStep(pane, EDITS);

      const edited = eventOf(await committedProject(pane));
      await reopenEditor(pane, "white-undo");
      await expect.poll(async () => (await mapState(pane)).underlays.every((underlay: { status: { kind: string } }) => underlay.status.kind === "loaded")).toBe(true);
      await drawn(pane);
      expect(eventOf(await committedProject(pane))).toEqual(edited);
    } finally {
      await window.close();
    }
  });

  test("EverySectionAndHandEditUndoesInOneStepAndSurvivesReopening", async ({ playwright, browserName }) => {
    const { window, pane } = await launchWithProject(playwright, browserName, "white-undo-sections", lineEvent());
    try {
      await openWhitePage(pane);
      await undoesEachInOneStep(pane, SECTION_EDITS);
      const edited = eventOf(await committedProject(pane));
      await reopenEditor(pane, "white-undo-sections");
      await drawn(pane);
      expect(eventOf(await committedProject(pane))).toEqual(edited);
    } finally {
      await window.close();
    }
  });

  test("ARefusedEditLeavesTheDocumentAndTheUndoAlone", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "white-refused");
    try {
      await chooseCourse(pane, "A");
      const before = await committedProject(pane);
      const undo = (await mapState(pane)).undo;
      const refusals: [string, string, string][] = [
        ["courseSettings", "course-symbol-size", "300"],
        ["courseSettings", "course-symbol-size", "abc"],
        ["underlays", "map-scale", "-5"],
      ];
      for (const [page, testid, value] of refusals) {
        await pane.getByTestId("page-menu").selectOption(page);
        await drawn(pane);
        await change(pane, testid, value);
        expect((await mapState(pane)).message?.kind, `${testid} ${value}`).toBe("failure");
        expect(await committedProject(pane)).toBe(before);
        expect((await mapState(pane)).undo).toEqual(undo);
      }
      await openPage(pane, "northLines");
      await pane.getByTestId("drawn-north-lines").selectOption("wholeMap");
      await drawn(pane);
      const drawnLines = await committedProject(pane);
      const count = (await mapState(pane)).undo.count;
      await change(pane, "drawn-north-spacing", "-3");
      expect(await committedProject(pane)).toBe(drawnLines);
      expect((await mapState(pane)).undo.count).toBe(count);
    } finally {
      await window.close();
    }
  });
});
