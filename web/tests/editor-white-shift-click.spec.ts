import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { chooseCourse } from "./support/findingsScenes.ts";
import { clickMap, drawn, launchWithProject, mapState } from "./support/mapPage.ts";
import { cc, chosenRows, clickRow, lineEvent, maskJson, maskList, note, openWhitePage, pressKey, sectionBounds, selectedSection, undoName, type SectionSpec } from "./support/whitePage.ts";
import { screensDir } from "./support/environment.ts";

const LONG_COURSE = "plain";
const SPARE_COURSE = "spare";

function shiftEvent(sections: SectionSpec[]) {
  return lineEvent({ count: 9, spacing: 15, name: "Shift", mask: maskJson(sections) });
}

function twoCourseEvent(sections: SectionSpec[]) {
  const project = shiftEvent(sections);
  const event = project.event as { courses: Record<string, unknown>[] };
  const spare = structuredClone(event.courses[0]);
  spare.id = SPARE_COURSE;
  spare.name = "Spare";
  spare.elements = (spare.elements as { control: { id: string } }[]).slice(0, 4).map((element, index) => ({ control: { ...element.control, id: `spare${index}` } }));
  delete spare.mask;
  event.courses.push(spare);
  return project;
}

async function noteHasReselect(pane: Page): Promise<string | null> {
  return (await maskList(pane)).note?.reselect ?? null;
}

async function setOpacity(pane: Page, percent: number): Promise<void> {
  await pane.getByTestId("white-opacity").fill(String(percent));
  await pane.getByTestId("white-opacity").dispatchEvent("change");
  await drawn(pane);
}

async function undoCount(pane: Page): Promise<number> {
  return (await mapState(pane)).undo.count;
}

test.describe("Shift-クリック", () => {
  test("ShiftClickWidensAndNarrowsTheSelectedSectionAndOneUndoReturnsIt", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "shift-widen", shiftEvent([{ id: "s", first: 3, last: 5 }]));
    try {
      await openWhitePage(pane);
      await clickRow(pane, 4);
      expect(await selectedSection(pane)).toBe("s");

      await clickRow(pane, 7, { shift: true });
      expect(await sectionBounds(pane)).toEqual([[cc(3), cc(7)]]);
      expect(await undoName(pane)).toBe("マスク区間の範囲を変える");
      expect(await note(pane)).toBe("4→6 を 4→8 に広げました（⌘Z で戻ります）");
      expect(await noteHasReselect(pane)).toBeNull();
      expect((await mapState(pane)).message).toBeNull();
      expect(await selectedSection(pane)).toBe("s");

      await clickRow(pane, 4, { shift: true });
      expect(await sectionBounds(pane)).toEqual([[cc(4), cc(7)]]);
      expect(await note(pane)).toBe("4→8 を 5→8 に縮めました（⌘Z で戻ります）");

      await pressKey(pane, "ControlOrMeta+z");
      expect(await sectionBounds(pane)).toEqual([[cc(3), cc(7)]]);
      expect(await note(pane)).toBeNull();
      expect(await selectedSection(pane)).toBe("s");
      await pressKey(pane, "ControlOrMeta+z");
      expect(await sectionBounds(pane)).toEqual([[cc(3), cc(5)]]);

      await clickRow(pane, 1, { shift: true });
      expect(await sectionBounds(pane)).toEqual([[cc(1), cc(5)]]);
      expect(await note(pane)).toBe("4→6 を 2→6 に広げました（⌘Z で戻ります）");
    } finally {
      await projects.close();
    }
  });

  test("ShiftClickStopsAtTheNeighbourAndSaysWhatToDoInstead", async ({ playwright, browserName }) => {
    const sections: SectionSpec[] = [
      { id: "first", first: 0, last: 1 },
      { id: "second", first: 3, last: 4 },
    ];
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "shift-neighbour", shiftEvent(sections));
    try {
      await openWhitePage(pane);
      await clickRow(pane, 3);
      expect(await selectedSection(pane)).toBe("second");

      await clickRow(pane, 0, { shift: true });
      expect(await sectionBounds(pane)).toEqual([
        [cc(0), cc(1)],
        [cc(1), cc(4)],
      ]);
      expect(await note(pane)).toBe("1→2 に当たるので 2 で止め、4→5 を 2→5 にしました。越えて移すときは「区間」の一覧で選び、つなぐときは片方を消してから広げます");
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-white-note.png`) });

      await clickRow(pane, 0, { shift: true });
      expect(await sectionBounds(pane)).toEqual([
        [cc(0), cc(1)],
        [cc(1), cc(4)],
      ]);
      expect(await note(pane)).toBe("1→2 に当たるので、2→5 はこれ以上広げられません。越えて移すときは「区間」の一覧で選び、つなぐときは片方を消してから広げます");

      await clickRow(pane, 4, { shift: true });
      expect(await note(pane)).toBe("端の行です。始めや終わりを外すときは「区間」の一覧で選びます");
      expect(await sectionBounds(pane)).toEqual([
        [cc(0), cc(1)],
        [cc(1), cc(4)],
      ]);
    } finally {
      await projects.close();
    }
  });

  test("ClickingAnEndRowThenAnOuterRowOffersTheRowsInstead", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "shift-offer", shiftEvent([{ id: "s", first: 0, last: 2 }]));
    try {
      await openWhitePage(pane);
      await clickRow(pane, 2);
      expect(await selectedSection(pane)).toBe("s");

      await clickRow(pane, 5, { shift: true });
      expect(await sectionBounds(pane)).toEqual([[cc(0), cc(5)]]);
      expect(await note(pane)).toBe("1→3 を 1→6 に広げました（⌘Z で戻ります）");
      await expect(pane.getByTestId("mask-note-reselect")).toHaveText("代わりに 3→6 を選ぶ");

      await pane.getByTestId("mask-note-reselect").click();
      await drawn(pane);
      expect(await sectionBounds(pane)).toEqual([[cc(0), cc(2)]]);
      expect(await chosenRows(pane)).toEqual([2, 3, 4, 5]);
      expect(await selectedSection(pane)).toBeNull();
      expect(await note(pane)).toBeNull();
      await expect(pane.getByTestId("mask-rows-clash")).toHaveCount(0);

      await clickRow(pane, 2);
      await clickRow(pane, 4, { shift: true });
      expect(await noteHasReselect(pane)).not.toBeNull();
      await pane.getByTestId("mask-section-style-corridor").click();
      await drawn(pane);
      expect(await noteHasReselect(pane)).toBeNull();

      await clickRow(pane, 0);
      await clickRow(pane, 5, { shift: true });
      expect(await noteHasReselect(pane)).toBeNull();
    } finally {
      await projects.close();
    }
  });

  test("TheOfferGoesAwayAfterAChangeElsewhere", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "shift-offer-elsewhere", shiftEvent([{ id: "s", first: 0, last: 2 }]));
    try {
      await openWhitePage(pane);
      await clickRow(pane, 2);
      await clickRow(pane, 4, { shift: true });
      await expect(pane.getByTestId("mask-note-reselect")).toBeVisible();
      await setOpacity(pane, 60);
      await expect(pane.getByTestId("mask-note-reselect"), "ほかを変えたら、戻して選び直す申し出は消える").toHaveCount(0);
      expect(await sectionBounds(pane)).toEqual([[cc(0), cc(4)]]);
      expect(await selectedSection(pane)).toBe("s");
    } finally {
      await projects.close();
    }
  });

  test("ARefusedMoveStillOffersTheRowsWithoutUndoing", async ({ playwright, browserName }) => {
    const sections: SectionSpec[] = [
      { id: "first", first: 0, last: 1 },
      { id: "second", first: 1, last: 3 },
    ];
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "shift-refused", shiftEvent(sections));
    try {
      await openWhitePage(pane);
      await clickRow(pane, 1, { half: "upper" });
      expect(await selectedSection(pane)).toBe("first");
      await clickRow(pane, 5, { shift: true });
      expect(await sectionBounds(pane)).toEqual([
        [cc(0), cc(1)],
        [cc(1), cc(3)],
      ]);
      expect(await note(pane)).toBe("2→4 に当たるので、1→2 はこれ以上広げられません。越えて移すときは「区間」の一覧で選び、つなぐときは片方を消してから広げます");
      await expect(pane.getByTestId("mask-note-reselect")).toHaveText("代わりに 2→6 を選ぶ");
      const before = await undoCount(pane);
      await pane.getByTestId("mask-note-reselect").click();
      await drawn(pane);
      expect(await sectionBounds(pane)).toEqual([
        [cc(0), cc(1)],
        [cc(1), cc(3)],
      ]);
      expect(await undoCount(pane)).toBe(before);
      expect(await chosenRows(pane)).toEqual([1, 2, 3, 4, 5]);

      await clickRow(pane, 1, { half: "lower" });
      expect(await selectedSection(pane), "下の半分は下の区間").toBe("second");
    } finally {
      await projects.close();
    }
  });

  test("UndoSelectsTheSectionItChangedAndKeepsTheSelectionWhenNoSectionChanged", async ({ playwright, browserName }) => {
    const sections: SectionSpec[] = [
      { id: "first", first: 0, last: 1 },
      { id: "second", first: 3, last: 4 },
    ];
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "shift-undo", shiftEvent(sections));
    try {
      await openWhitePage(pane);
      await clickRow(pane, 3);
      await pane.getByTestId("mask-section-menu").click();
      await pane.getByTestId("mask-section-remove").click();
      await drawn(pane);
      expect(await selectedSection(pane)).toBeNull();
      expect(await note(pane)).toBe("4→5 を消しました（⌘Z で戻ります）");

      await pressKey(pane, "ControlOrMeta+z");
      expect(await selectedSection(pane)).toBe("second");
      expect(await note(pane)).toBeNull();
      await pressKey(pane, "ControlOrMeta+Shift+z");
      expect(await selectedSection(pane)).toBeNull();
      await pressKey(pane, "ControlOrMeta+z");

      await clickRow(pane, 0);
      await setOpacity(pane, 60);
      await clickRow(pane, 7);
      expect(await chosenRows(pane)).toEqual([7]);
      await pressKey(pane, "ControlOrMeta+z");
      expect(await chosenRows(pane)).toEqual([]);
      expect(await selectedSection(pane)).toBeNull();

      await clickRow(pane, 0);
      await setOpacity(pane, 40);
      await pressKey(pane, "ControlOrMeta+z");
      expect(await selectedSection(pane)).toBe("first");

      await clickRow(pane, 3);
      await pane.getByTestId("mask-section-style-corridor").click();
      await drawn(pane);
      await clickRow(pane, 0);
      expect(await selectedSection(pane)).toBe("first");
      await pressKey(pane, "ControlOrMeta+z");
      expect(await selectedSection(pane)).toBe("second");

      await pane.getByTestId("mask-section-style-corridor").click();
      await drawn(pane);
      await clickRow(pane, 0);
      await pane.getByTestId("page-menu").selectOption("mapSymbols");
      await drawn(pane);
      await pressKey(pane, "ControlOrMeta+z");
      await pane.getByTestId("page-menu").selectOption("white");
      await drawn(pane);
      expect(await selectedSection(pane), "白のページの外の取り消しは選びを替えない").toBe("first");
    } finally {
      await projects.close();
    }
  });

  test("TheNoteGoesAwayOnEscapeAMapPressOrAnotherCourse", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "shift-note", twoCourseEvent([{ id: "s", first: 3, last: 5 }]));
    try {
      await chooseCourse(pane, LONG_COURSE);
      await openWhitePage(pane);
      await clickRow(pane, 4);
      await clickRow(pane, 7, { shift: true });
      expect(await note(pane)).not.toBeNull();
      await pressKey(pane, "Escape");
      expect(await note(pane)).toBeNull();
      expect(await selectedSection(pane)).toBeNull();

      await clickRow(pane, 1);
      expect(await chosenRows(pane)).toEqual([1]);
      await pressKey(pane, "Escape");
      expect(await chosenRows(pane)).toEqual([]);

      await clickRow(pane, 4);
      await clickRow(pane, 1, { shift: true });
      expect(await note(pane)).not.toBeNull();
      await clickMap(pane, { x: 95, y: -55 });
      expect(await note(pane)).toBeNull();

      await clickRow(pane, 4);
      await clickRow(pane, 7, { shift: true });
      expect(await note(pane)).not.toBeNull();
      await chooseCourse(pane, SPARE_COURSE);
      const spare = await maskList(pane);
      expect(spare.rows.map((row) => row.element)).toEqual([0, 1, 2, 3]);
      expect(spare.note).toBeNull();
      expect(await chosenRows(pane)).toEqual([]);
      expect(spare.panel.kind).toBe("guide");
    } finally {
      await projects.close();
    }
  });
});
