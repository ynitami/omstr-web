import { expect, test } from "@playwright/test";
import { drawn, launchWithProject } from "./support/mapPage.ts";
import { cellOf, choose, descriptionProject, groupButtons, openCard, openCourseA, selectField, visibleSymbols } from "./support/descriptions.ts";

test.describe("定義の記号の格子", () => {
  test("TheGridOpensOnEveryFeatureGroupWithTheFirstSymbolFirst", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "grid-groups", descriptionProject());
    try {
      await openCourseA(pane);
      await openCard(pane, "31");
      await selectField(pane, "D");
      expect((await visibleSymbols(pane))[0]).toBe("1.1");
      expect(await groupButtons(pane)).toEqual([1, 2, 3, 4, 5, 6].map((group) => `description-group-${group}`));
      await choose(pane, "1.1");
      expect(await cellOf(pane, "D")).toEqual({ symbol: "1.1", text: null });
    } finally {
      await projects.close();
    }
  });

  test("PressingAGroupBringsItsSymbolsIntoTheGrid", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "grid-jump", descriptionProject());
    try {
      await openCourseA(pane);
      await openCard(pane, "31");
      await selectField(pane, "D");
      expect(await visibleSymbols(pane)).not.toContain("5.1");
      await pane.getByTestId("description-group-5").click();
      await expect.poll(() => visibleSymbols(pane)).toContain("5.1");
      await choose(pane, "5.1");
      expect(await cellOf(pane, "D")).toEqual({ symbol: "5.1", text: null });
    } finally {
      await projects.close();
    }
  });

  test("TypingAJapaneseNameNarrowsTheGridToTheMatch", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "grid-search-name", descriptionProject());
    try {
      await openCourseA(pane);
      await openCard(pane, "31");
      await selectField(pane, "D");
      await pane.getByTestId("description-search").fill("きれつ");
      expect((await visibleSymbols(pane))[0]).toBe("1.7");
      expect(await groupButtons(pane)).toEqual([]);
      await choose(pane, "1.7");
      expect(await cellOf(pane, "D")).toEqual({ symbol: "1.7", text: null });
    } finally {
      await projects.close();
    }
  });

  test("TypingADirectionNarrowsColumnG", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "grid-search-direction", descriptionProject());
    try {
      await openCourseA(pane);
      await openCard(pane, "31");
      await selectField(pane, "G");
      await pane.getByTestId("description-search").fill("北東");
      expect((await visibleSymbols(pane))[0]).toBe("12.1NE");
      await choose(pane, "12.1NE");
      expect(await cellOf(pane, "G")).toEqual({ symbol: "12.1NE", text: null });
    } finally {
      await projects.close();
    }
  });

  test("AColumnWithOneGroupHasNoGroupButtons", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "grid-one-group", descriptionProject());
    try {
      await openCourseA(pane);
      await openCard(pane, "31");
      await selectField(pane, "C");
      expect(await groupButtons(pane)).toEqual([]);
      expect(await visibleSymbols(pane)).not.toEqual([]);
    } finally {
      await projects.close();
    }
  });

  test("WideInstructionSymbolsStandOnePerRow", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "grid-wide", descriptionProject());
    try {
      await openCourseA(pane);
      await openCard(pane, "31");
      await selectField(pane, "instruction");
      await drawn(pane);
      const lefts = await pane.getByTestId("description-grid-scroll").locator("[data-symbol]").evaluateAll((tiles) => tiles.map((tile) => Math.round(tile.getBoundingClientRect().left)));
      expect(lefts.length).toBeGreaterThan(1);
      expect(new Set(lefts).size).toBe(1);
    } finally {
      await projects.close();
    }
  });
});
