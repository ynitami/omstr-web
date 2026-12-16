import { expect, test, type BrowserType, type Page } from "@playwright/test";
import { takeScreen } from "./support/screens.ts";
import { drawn } from "./support/mapPage.ts";
import { launchOcad, savedCourses } from "./support/mapSymbolsPage.ts";
import { northLineSheetProject as project, showNorthLineWindow as showWindow, type NorthLineScene as Scene } from "./support/northLineSheets.ts";
import { checkedState } from "./support/findingsScenes.ts";

type Playwright = { webkit: BrowserType; chromium: BrowserType; firefox: BrowserType };
async function changedText(playwright: Playwright, browserName: string, label: string, scene: Scene): Promise<string> {
  const { window, pane } = await launchOcad(playwright, browserName, label, project(scene));
  try {
    await showWindow(pane, 1);
    await expect(pane.getByTestId("window-north-line-notice")).toBeVisible();
    return (await pane.getByTestId("changed-windows").textContent()) ?? "";
  } finally {
    await window.close();
  }
}

async function omitsA(pane: Page): Promise<boolean> {
  return (await savedCourses(pane)).find((course) => course.name === "A")?.omitsNorthLines === true;
}

async function northLineNotices(pane: Page): Promise<number> {
  return pane.locator(".sheet-notice").filter({ hasText: "磁北線あり" }).count();
}

async function northLineFindings(pane: Page): Promise<number> {
  return (await checkedState(pane)).findings.rows.filter((row: { courses: string }) => row.courses === "磁北線あり").length;
}

async function noticeTotal(pane: Page): Promise<number> {
  return (await checkedState(pane)).findings.notices;
}

test.describe("磁北線のシートの知らせ", () => {
  test("TheChangedWindowsTextIsOneRunOrSkipsAndNamesOtherSheets", async ({ playwright, browserName }) => {
    test.setTimeout(180_000);
    expect(await changedText(playwright, browserName, "north-sheet-single", { rotations: [135], otherCourseWindows: 1 })).toBe("変わる窓: 窓 1");
    expect(await changedText(playwright, browserName, "north-sheet-run", { rotations: [90, 135, 200] })).toBe("変わる窓: 窓 1〜3");
    expect(await changedText(playwright, browserName, "north-sheet-skip", { rotations: [90], otherCourseWindows: 1, otherSheet: true, moreOnFirst: [0] })).toBe("変わる窓: 窓 1・3（北が上の窓 3 も）\nほかのシート: シート 2");

    const { window, pane } = await launchOcad(playwright, browserName, "north-sheet-field", project({ rotations: [0, 135] }));
    try {
      await showWindow(pane, 2);
      await expect(pane.getByTestId("window-north-line-notice")).toBeVisible();
      await expect(pane.getByTestId("window-omits-north-lines")).toHaveCount(0);
      await expect(pane.getByTestId("changed-windows")).toHaveText("変わる窓: 窓 1〜2（北が上の窓 1 も）");
      await pane.getByTestId("window-north-line-notice").scrollIntoViewIfNeeded();
      await takeScreen(pane, `${browserName}-sheet-north-line-notice`, pane.getByTestId("window-north-line-notice"));
      await pane.getByTestId("window-row-1").click();
      await drawn(pane);
      await expect(pane.getByTestId("window-north-line-notice")).toHaveCount(0);
      await pane.getByTestId("window-row-2").click();
      await drawn(pane);
      await pane.getByTestId("omit-north-lines").click();
      await drawn(pane);
      expect(await omitsA(pane)).toBe(true);
      await expect(pane.getByTestId("window-north-line-notice")).toHaveCount(0);
      await expect(pane.getByTestId("window-omits-north-lines")).toBeVisible();
      await expect(pane.getByTestId("omitting-window-text")).toHaveText("このコースは磁北線を描きません");
      await pane.getByTestId("draw-north-lines").click();
      await drawn(pane);
      expect(await omitsA(pane)).toBe(false);
      await pane.getByTestId("map-canvas").focus();
      await pane.keyboard.press("ControlOrMeta+z");
      await drawn(pane);
      expect(await omitsA(pane)).toBe(true);
    } finally {
      await window.close();
    }
  });

  test("TheNoticeLeavesEveryListAtOnceAndComesBackAfterTheCheck", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcad(playwright, browserName, "north-sheet-lists", project({ rotations: [0, 135] }));
    try {
      await showWindow(pane, 2);
      expect(await northLineNotices(pane)).toBe(1);
      const total = await noticeTotal(pane);
      expect(await northLineFindings(pane)).toBe(1);

      await showWindow(pane, 2);
      await pane.getByTestId("omit-north-lines").click();
      await drawn(pane);
      expect(await northLineNotices(pane)).toBe(0);
      expect(await noticeTotal(pane)).toBe(total - 1);
      expect(await northLineFindings(pane)).toBe(0);

      await pane.getByTestId("map-canvas").focus();
      await pane.keyboard.press("ControlOrMeta+z");
      await drawn(pane);
      expect(await northLineFindings(pane)).toBe(1);
      expect(await noticeTotal(pane)).toBe(total);
      await showWindow(pane, 2);
      expect(await northLineNotices(pane)).toBe(1);
    } finally {
      await window.close();
    }
  });
});

