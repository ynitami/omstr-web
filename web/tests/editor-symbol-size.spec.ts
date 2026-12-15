import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { committedProject, COURSE_CONTROLS, drawn, enterStage, launchWithProject, mapState, syntheticEvent, TWO_COURSES } from "./support/mapPage.ts";
import { clickRow } from "./support/whitePage.ts";
import { screensDir } from "./support/environment.ts";

const SCALE = 20;
const STRIP = 240;
const CONTROL_31 = { x: 40, y: -10 };
const CONTROL_32 = { x: 80, y: 0 };

type StoredCourse = { name: string; printScale: number; symbolSizePercent: number; mask?: { keepClear: { value: number; unit: string } } };

function printedAtFourThousand(printArea: Record<string, number> | null = null): Record<string, unknown> {
  const project = syntheticEvent("記号の大きさ", COURSE_CONTROLS, TWO_COURSES, { mapScale: 10000 }) as { event: { courses: Record<string, unknown>[] } };
  for (const course of project.event.courses) {
    course.printScale = 4000;
    if (printArea) course.printArea = printArea;
  }
  return project;
}

async function courses(pane: Page): Promise<StoredCourse[]> {
  return (JSON.parse(await committedProject(pane)) as { event: { courses: StoredCourse[] } }).event.courses;
}

async function lookAt(pane: Page, centre: { x: number; y: number }): Promise<void> {
  await pane.evaluate(([at, scale]) => window.omstrEditorTesting!.setViewport(at, scale), [centre, SCALE] as const);
  await drawn(pane);
}

function runs(pixels: number[][], matches: (pixel: number[]) => boolean): [number, number][] {
  const found: [number, number][] = [];
  pixels.forEach((pixel, index) => {
    if (!matches(pixel)) return;
    const last = found.at(-1);
    if (last && last[1] === index - 1) last[1] = index;
    else found.push([index, index]);
  });
  return found;
}

const isPurple = ([r, g, b]: number[]) => r > 120 && b > 120 && g < r - 50 && g < b - 50;

async function circleDiameterCss(pane: Page, centre: { x: number; y: number }): Promise<number> {
  await lookAt(pane, centre);
  const ratio = await pane.evaluate(() => window.devicePixelRatio);
  const pixels = await pane.evaluate(([at, height]) => window.omstrEditorTesting!.mapStrip(at, 1, height), [centre, STRIP * ratio] as const);
  const middle = (pixels.length - 1) / 2;
  const walls = runs(pixels, isPurple);
  const left = walls.filter(([, end]) => end < middle).at(-1)!;
  const right = walls.find(([start]) => start > middle)!;
  expect(left, JSON.stringify(walls)).toBeDefined();
  expect(right, JSON.stringify(walls)).toBeDefined();
  return ((right[0] + right[1]) / 2 - (left[0] + left[1]) / 2) / ratio;
}

async function setSymbolSize(pane: Page, text: string): Promise<void> {
  await pane.getByTestId("course-symbol-size").fill(text);
  await pane.getByTestId("course-symbol-size").dispatchEvent("change");
  await drawn(pane);
}

async function openCourseSettings(pane: Page, course: string): Promise<void> {
  await pane.getByTestId("course-picker").selectOption({ label: course });
  await pane.getByTestId("page-menu").selectOption("courseSettings");
  await drawn(pane);
}

test.describe("記号の大きさ", () => {
  test("TheSymbolSizeOfACourseShrinksItsCirclesOnTheMap", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "symbol-size-circles", printedAtFourThousand());
    try {
      await enterStage(pane, 2);
      await openCourseSettings(pane, "A");
      await expect(pane.getByTestId("course-symbol-size")).toHaveValue("100");
      expect(await circleDiameterCss(pane, CONTROL_31)).toBeCloseTo((6.0 / 2.5) * SCALE, -0.3);

      await setSymbolSize(pane, "80");
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-course-symbol-size.png`) });
      expect((await courses(pane)).map((course) => [course.name, course.symbolSizePercent])).toEqual([
        ["A", 80],
        ["B", 100],
      ]);
      expect(Math.abs((await circleDiameterCss(pane, CONTROL_31)) - ((6.0 * 0.8) / 2.5) * SCALE)).toBeLessThanOrEqual(1);
      expect((await mapState(pane)).undo.name).toBe("記号の大きさを変える");

      await openCourseSettings(pane, "B");
      await expect(pane.getByTestId("course-symbol-size")).toHaveValue("100");
      expect(Math.abs((await circleDiameterCss(pane, CONTROL_32)) - (6.0 / 2.5) * SCALE)).toBeLessThanOrEqual(1);
    } finally {
      await projects.close();
    }
  });

  test("TheSymbolSizeIsRefusedOutsideFiftyToTwoHundredWithoutUndo", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "symbol-size-refused", printedAtFourThousand());
    try {
      await enterStage(pane, 2);
      await openCourseSettings(pane, "A");
      const before = await committedProject(pane);
      const undoBefore = (await mapState(pane)).undo;
      for (const [text, message] of [
        ["49", "「記号の大きさを変える」はできませんでした: 記号の大きさ 49 % は 50〜200 % の範囲にしてください"],
        ["201", "「記号の大きさを変える」はできませんでした: 記号の大きさ 201 % は 50〜200 % の範囲にしてください"],
        ["8.5", "記号の大きさは整数の % で入れてください"],
      ]) {
        await setSymbolSize(pane, text);
        expect((await mapState(pane)).message, text).toEqual({ kind: "failure", text: message });
        await expect(pane.getByTestId("course-symbol-size")).toHaveValue("100");
        expect(await committedProject(pane)).toBe(before);
        expect((await mapState(pane)).undo).toEqual(undoBefore);
      }
    } finally {
      await projects.close();
    }
  });

  test("ThePrintScalesOfferForestMicroSprintsAndANewCourseIsOneToTenThousand", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "symbol-size-scales", printedAtFourThousand());
    try {
      await enterStage(pane, 2);
      await openCourseSettings(pane, "A");
      const options = await pane.getByTestId("course-print-scale").locator("option").allTextContents();
      expect(options).toEqual(["1:15000", "1:10000", "1:4000", "1:2500"]);
      await pane.getByTestId("add-course").click();
      await drawn(pane);
      const added = (await courses(pane)).at(-1)!;
      expect(added.printScale).toBe(10000);
      expect(added.symbolSizePercent).toBe(100);
    } finally {
      await projects.close();
    }
  });

  test("NorthLinesAndTheKeepClearFollowTheSymbolSizeAndThePrintScale", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "symbol-size-north", printedAtFourThousand({ minX: -20, minY: -60, maxX: 130, maxY: 20 }));
    try {
      await enterStage(pane, 3);
      await pane.getByTestId("course-picker").selectOption({ label: "A" });
      await pane.getByTestId("page-menu").selectOption("northLines");
      await drawn(pane);
      await pane.getByTestId("drawn-north-lines").selectOption("wholeMap");
      await drawn(pane);
      await pane.getByTestId("length-unit-間隔").selectOption("printMillimetresScaledLikeCourseSymbols");
      await drawn(pane);
      await pane.getByTestId("drawn-north-spacing").fill("10");
      await pane.getByTestId("drawn-north-spacing").dispatchEvent("change");
      await drawn(pane);
      await pane.getByTestId("drawn-north-angle").fill("0");
      await pane.getByTestId("drawn-north-angle").dispatchEvent("change");
      await drawn(pane);
      const spacingAt = async () => {
        const centre = { x: 60, y: -15 };
        await lookAt(pane, centre);
        const ratio = await pane.evaluate(() => window.devicePixelRatio);
        const pixels = await pane.evaluate(([at, width]) => window.omstrEditorTesting!.mapStrip(at, width, 1), [centre, 1600 * ratio] as const);
        const lines = runs(pixels, ([r, g, b]) => b > r + 40 && b > g + 20 && r < 150).map(([start, end]) => (start + end) / 2);
        expect(lines.length, JSON.stringify(lines)).toBeGreaterThanOrEqual(4);
        return (lines.at(-1)! - lines[0]) / (lines.length - 1) / ratio;
      };
      const full = await spacingAt();
      expect(Math.abs(full - ((10 * 1.2) / 2.5) * SCALE)).toBeLessThanOrEqual(1);
      await openCourseSettings(pane, "A");
      await setSymbolSize(pane, "80");
      const shrunk = await spacingAt();
      expect(shrunk / full).toBeCloseTo(0.8, 2);

      await pane.getByTestId("page-menu").selectOption("white");
      await drawn(pane);
      await clickRow(pane, 0);
      await clickRow(pane, 1, { shift: true });
      await pane.getByTestId("mask-show-window").click();
      await drawn(pane);
      const a = (await courses(pane)).find((course) => course.name === "A")!;
      expect(a.mask!.keepClear).toEqual({ value: 24, unit: "groundMetres" });
    } finally {
      await projects.close();
    }
  });
});
