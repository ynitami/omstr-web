import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { clickMap, drawn, launchWithProject, mapState } from "./support/mapPage.ts";
import { pressOnMap } from "./support/findingsScenes.ts";
import { cc, clickRow, forkedLineEvent, note, openWhitePage, pressKey, sectionBounds, selectedSection, undoName, type SectionSpec } from "./support/whitePage.ts";
import { screensDir } from "./support/environment.ts";

function point(index: number) {
  return { x: 10 + index * 15, y: -30 };
}

async function clickLeg(pane: Page, from: { x: number; y: number }, to: { x: number; y: number }) {
  if ((await mapState(pane)).card !== null) await pressKey(pane, "Escape");
  await clickMap(pane, { x: (from.x + to.x) / 2, y: (from.y + to.y) / 2 });
  const card = (await mapState(pane)).card;
  expect(card?.kind).toBe("section");
  return card!.section!;
}

async function clickLegBetween(pane: Page, from: number, to: number) {
  return clickLeg(pane, point(from), point(to));
}

async function openOnRows(pane: Page, select: number | null): Promise<void> {
  await openWhitePage(pane);
  if (select !== null) await clickRow(pane, select);
}

const ADD = "このレッグにマスク区間を足す";
const EXTEND = "マスク区間をこのレッグまで伸ばす";

test.describe("区間のカード", () => {
  test("ALegInStageThreeOpensTheSectionCard", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "section-card-open", forkedLineEvent([]));
    try {
      await openOnRows(pane, null);
      const adding = await clickLegBetween(pane, 1, 2);
      expect(adding.button).toBe(ADD);
      await expect(pane.getByTestId("card-section")).toHaveText(ADD);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-section-card.png`) });
      await pane.getByTestId("card-section").click();
      await drawn(pane);
      expect(await sectionBounds(pane)).toEqual([[cc(1), cc(2)]]);
      expect(await selectedSection(pane)).not.toBeNull();
      expect((await mapState(pane)).card).toBeNull();
      expect(await note(pane)).toBe("2→3 をマスク区間にしました（⌘Z で戻ります）");

      const extending = await clickLegBetween(pane, 0, 1);
      expect(extending.button).toBe(EXTEND);
      await pane.getByTestId("card-section").click();
      await drawn(pane);
      expect(await sectionBounds(pane)).toEqual([[cc(0), cc(2)]]);
      expect(await note(pane)).toBe("2→3 を 1→3 に広げました（⌘Z で戻ります）");
      expect((await mapState(pane)).message).toBeNull();

      await clickLegBetween(pane, 3, 4);
      await pane.getByTestId("card-go-to-stage").click();
      await drawn(pane);
      expect((await mapState(pane)).stage).toBe(2);
      expect((await mapState(pane)).white).toBeNull();
    } finally {
      await projects.close();
    }
  });

  test("ExtendingIntoTheNextSectionStopsWithoutChangingAnything", async ({ playwright, browserName }) => {
    const sections: SectionSpec[] = [
      { id: "first", first: 1, last: 2 },
      { id: "second", first: 2, last: 4 },
    ];
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "section-card-stop", forkedLineEvent(sections));
    try {
      await openOnRows(pane, 1);
      expect(await selectedSection(pane)).toBe("first");
      const card = await clickLegBetween(pane, 2, 3);
      expect(card.button).toBe(EXTEND);
      const before = (await mapState(pane)).undo.count;
      await pane.getByTestId("card-section").click();
      await drawn(pane);
      expect(await sectionBounds(pane)).toEqual([
        [cc(1), cc(2)],
        [cc(2), cc(4)],
      ]);
      expect((await mapState(pane)).undo.count).toBe(before);
      expect(await note(pane)).toBe("3→5 に当たるので、2→3 はこれ以上広げられません。越えて移すときは「区間」の一覧で選び、つなぐときは片方を消してから広げます");
      expect((await mapState(pane)).message).toBeNull();
    } finally {
      await projects.close();
    }
  });

  test("ExtendingWritesOneChangeAndSaysSoInThePanel", async ({ playwright, browserName }) => {
    const sections: SectionSpec[] = [
      { id: "first", first: 1, last: 2 },
      { id: "second", first: 2, last: 4 },
    ];
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "section-card-extend", forkedLineEvent(sections));
    try {
      await openOnRows(pane, 1);
      await pane.getByTestId("page-menu").selectOption("mapSymbols");
      await drawn(pane);
      const card = await clickLegBetween(pane, 0, 1);
      expect(card.button).toBe(EXTEND);
      await pane.getByTestId("card-section").click();
      await drawn(pane);
      expect((await mapState(pane)).page.name).toBe("white");
      expect(await sectionBounds(pane)).toEqual([
        [cc(0), cc(2)],
        [cc(2), cc(4)],
      ]);
      expect(await undoName(pane)).toBe("マスク区間の範囲を変える");
      expect(await note(pane)).toBe("2→3 を 1→3 に広げました（⌘Z で戻ります）");
      expect((await mapState(pane)).message).toBeNull();
      await pressKey(pane, "ControlOrMeta+z");
      expect(await sectionBounds(pane)).toEqual([
        [cc(1), cc(2)],
        [cc(2), cc(4)],
      ]);
    } finally {
      await projects.close();
    }
  });

  test("ALegInsideAnySectionCannotTakeANewSectionAndNamesIt", async ({ playwright, browserName }) => {
    const sections: SectionSpec[] = [
      { id: "first", first: 1, last: 2 },
      { id: "second", first: 2, last: 4 },
    ];
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "section-card-inside", forkedLineEvent(sections));
    try {
      await openOnRows(pane, null);
      const inside = await clickLegBetween(pane, 3, 4);
      expect([inside.button, inside.enabled, inside.refusal]).toEqual([ADD, false, "3→5 の中にあります"]);
      await expect(pane.getByTestId("card-section")).toBeDisabled();
      await expect(pane.getByTestId("card-section-refusal")).toHaveText("3→5 の中にあります");

      await clickRow(pane, 1);
      const own = await clickLegBetween(pane, 1, 2);
      expect([own.enabled, own.refusal]).toEqual([false, "2→3 の中にあります"]);
      expect((await clickLegBetween(pane, 3, 4)).enabled).toBe(false);
      const outside = await clickLegBetween(pane, 4, 5);
      expect([outside.button, outside.enabled, outside.refusal]).toEqual([ADD, true, null]);
      await expect(pane.getByTestId("card-section-refusal")).toHaveCount(0);
      expect((await mapState(pane)).message).toBeNull();
    } finally {
      await projects.close();
    }
  });

  test("ALegThatLeavesTheMainLineCannotTakeOrExtendASection", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "section-card-fork", forkedLineEvent([{ id: "s", first: 4, last: 5 }], true));
    try {
      await openOnRows(pane, null);
      const left = { x: 100, y: -45 };
      const adding = await clickLeg(pane, point(5), left);
      expect([adding.button, adding.enabled, adding.refusal]).toEqual([ADD, false, "分岐と周回の中のレッグは区間の端にできません"]);
      await clickRow(pane, 4);
      const extending = await clickLeg(pane, point(5), left);
      expect([extending.button, extending.enabled]).toEqual([EXTEND, false]);
      await pane.getByTestId("card-section").click({ force: true });
      await drawn(pane);
      expect(await sectionBounds(pane)).toEqual([[cc(4), cc(5)]]);
    } finally {
      await projects.close();
    }
  });

  test("OutsideACorridorTheCardSaysTheLegChangesShape", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "section-card-bend", forkedLineEvent([]));
    try {
      await openOnRows(pane, null);
      await clickLegBetween(pane, 1, 2);
      await expect(pane.getByTestId("card-section-bend-note")).toHaveText("曲げ点・方向線・＋ を引くと、レッグの形が変わります");
    } finally {
      await projects.close();
    }
  });

  test("DeleteOnALegInStageThreeSaysWhatItRemoves", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "section-card-delete", forkedLineEvent([{ id: "s", first: 0, last: 2 }]));
    try {
      await openOnRows(pane, null);
      await clickLegBetween(pane, 3, 4);
      const before = await mapState(pane);
      await pressOnMap(pane, "Backspace");
      const after = await mapState(pane);
      expect(after.pressNote).toBe("段階 3 ではレッグをまっすぐにしません。段階 2 で消せます");
      expect(after.undo.count).toBe(before.undo.count);
      expect(await sectionBounds(pane)).toEqual([[cc(0), cc(2)]]);
    } finally {
      await projects.close();
    }
  });
});
