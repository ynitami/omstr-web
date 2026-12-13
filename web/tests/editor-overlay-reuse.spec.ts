import { expect, test, type Page } from "@playwright/test";
import { BEND_LEVELS, COURSE_ID, LEG_COUNT, LEG_SPAN, WAVE_HEIGHT, bentLegsEvent, legPoints, segmentMiddle } from "./fixtures/bentLegs.ts";
import { canvasBox, chooseSlot, clickMap, closeCard, drawn, enterStage, launchWithProject, mapState, pageOf, projectWithSheets, type Point } from "./support/mapPage.ts";

const BENDS = BEND_LEVELS.mid;
const SELECTED_LEG = 4;
const SHORT_COURSE_ID = "course-short";

function projectWithTwoCourses() {
  const project = bentLegsEvent("mid");
  const courses = (project.event as { courses: Record<string, unknown>[] }).courses;
  courses.push({ ...courses[0], id: SHORT_COURSE_ID, name: "短い", legs: [] });
  (project.event as { sheets: unknown }).sheets = (projectWithSheets().event as { sheets: unknown }).sheets;
  return project;
}

async function expectDrawnAsRebuilt(page: Page, step: string): Promise<number[][]> {
  await drawn(page);
  const compared = await page.evaluate(() => window.omstrEditorProbe!.drawnAgainstRebuilt());
  expect(compared, step).not.toBeNull();
  expect(compared!.drawn.length, step).toBeGreaterThan(0);
  expect(compared!.drawn, step).toEqual(compared!.rebuilt);
  const layers = await page.evaluate(() => window.omstrEditorProbe!.layersAgainstRebuilt());
  expect(layers.differing, step).toEqual([]);
  const pluses = await page.evaluate(() => window.omstrEditorProbe!.plusesAgainstRebuilt());
  expect(pluses.kept, step).toEqual(pluses.rebuilt);
  return pluses.kept;
}

async function undoCount(page: Page): Promise<number> {
  return (await mapState(page)).undo.count;
}

async function fitCourse(page: Page): Promise<void> {
  const box = await canvasBox(page);
  const width = LEG_COUNT * LEG_SPAN;
  const pointsPerMm = Math.min((box.width * 0.9) / width, (box.height * 0.5) / (WAVE_HEIGHT * 2));
  await page.evaluate(([centre, scale]) => window.omstrEditorTesting!.setViewport(centre, scale), [{ x: width / 2, y: 0 }, pointsPerMm] as const);
  await drawn(page);
}

async function pressAndMove(page: Page, from: Point, moves: Point[], check: (step: number) => Promise<unknown>): Promise<void> {
  const start = await pageOf(page, from);
  await page.mouse.move(start.x, start.y);
  await page.mouse.down();
  for (const [index, point] of moves.entries()) {
    const at = await pageOf(page, point);
    await page.mouse.move(at.x, at.y, { steps: 2 });
    await check(index);
  }
  await page.mouse.up();
}

test.describe("取っておいた配置で描いた物は、作り直した物と同じ", () => {
  test.skip(({ browserName }) => browserName !== "chromium", "wasm の描画は Chromium で確かめる");
  test.describe.configure({ timeout: 120_000 });

  test("曲げ点を動かす・足す・消す、戻す、光らせる、選ぶ、段とコースと紙を替える、囲む、なぞる、引く、拡大する", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "overlay-reuse", projectWithTwoCourses());
    try {
      await enterStage(pane, 2);
      await pane.evaluate((course) => window.omstrEditorTesting!.show(course, false), COURSE_ID);
      await drawn(pane);
      await fitCourse(pane);
      await expectDrawnAsRebuilt(pane, "コースを出した");

      await clickMap(pane, segmentMiddle(SELECTED_LEG, BENDS, 10));
      expect((await mapState(pane)).selection?.kind).toBe("leg");
      await expectDrawnAsRebuilt(pane, "レッグを選んだ");

      const hovered = await pageOf(pane, segmentMiddle(SELECTED_LEG - 1, BENDS, 4));
      await pane.mouse.move(hovered.x, hovered.y);
      await expectDrawnAsRebuilt(pane, "別のレッグを光らせた");

      const bend = legPoints(SELECTED_LEG, BENDS)[8];
      let undo = await undoCount(pane);
      await pressAndMove(pane, bend, [{ x: bend.x + 0.6, y: bend.y + 0.8 }, { x: bend.x + 1.5, y: bend.y + 2.5 }], (step) => expectDrawnAsRebuilt(pane, `曲げ点を引いている ${step}`));
      await expectDrawnAsRebuilt(pane, "曲げ点を動かした");
      expect(await undoCount(pane)).toBe(undo + 1);

      await chooseSlot(pane, "curve");
      undo = await undoCount(pane);
      const middle = segmentMiddle(SELECTED_LEG, BENDS, 14);
      await pressAndMove(pane, middle, [{ x: middle.x + 0.5, y: middle.y - 2 }, { x: middle.x + 1, y: middle.y - 4 }], (step) => expectDrawnAsRebuilt(pane, `曲げ点を足している ${step}`));
      await expectDrawnAsRebuilt(pane, "曲げ点を足した");
      expect(await undoCount(pane)).toBe(undo + 1);
      await chooseSlot(pane, "select");

      undo = await undoCount(pane);
      const doomed = legPoints(SELECTED_LEG, BENDS)[4];
      await pane.evaluate((centre) => window.omstrEditorTesting!.setViewport(centre, 40), doomed);
      await drawn(pane);
      await expectDrawnAsRebuilt(pane, "曲げ点に寄った");
      await clickMap(pane, doomed);
      expect((await mapState(pane)).selection?.kind).toBe("bend");
      await expectDrawnAsRebuilt(pane, "曲げ点を選んだ");
      await pane.keyboard.press("Backspace");
      await expectDrawnAsRebuilt(pane, "曲げ点を消した");
      expect(await undoCount(pane)).toBe(undo + 1);

      await pane.keyboard.press("ControlOrMeta+z");
      await expectDrawnAsRebuilt(pane, "戻した");
      expect(await undoCount(pane)).toBe(undo);
      await fitCourse(pane);

      await clickMap(pane, segmentMiddle(SELECTED_LEG + 2, BENDS, 6));
      await expectDrawnAsRebuilt(pane, "別のレッグを選んだ");

      await pane.evaluate((course) => window.omstrEditorTesting!.show(course, false), SHORT_COURSE_ID);
      await expectDrawnAsRebuilt(pane, "別のコースに替えた");
      await pane.evaluate((course) => window.omstrEditorTesting!.show(course, false), COURSE_ID);
      await expectDrawnAsRebuilt(pane, "コースを戻した");

      await enterStage(pane, 4);
      await expectDrawnAsRebuilt(pane, "段を替えた");
      await pane.getByTestId("show-paper").click();
      await expectDrawnAsRebuilt(pane, "紙に替えた");
      await pane.getByTestId("show-map").click();
      await expectDrawnAsRebuilt(pane, "地図に戻した");
      await enterStage(pane, 2);
      await expectDrawnAsRebuilt(pane, "段を戻した");

      await pane.keyboard.down("Shift");
      const corner = { x: LEG_SPAN * 3.2, y: -WAVE_HEIGHT * 2 };
      await pressAndMove(pane, corner, [{ x: LEG_SPAN * 4.5, y: WAVE_HEIGHT * 2 }, { x: LEG_SPAN * 5.5, y: WAVE_HEIGHT * 2 }], (step) => expectDrawnAsRebuilt(pane, `囲んでいる ${step}`));
      await pane.keyboard.up("Shift");
      await expectDrawnAsRebuilt(pane, "囲み終えた");
      await closeCard(pane);

      await chooseSlot(pane, "curve");
      const from = { x: (SELECTED_LEG + 2) * LEG_SPAN, y: 0 };
      const traced = Array.from({ length: 6 }, (_, index) => ({ x: from.x + (index + 1) * 5, y: -WAVE_HEIGHT * Math.sin((Math.PI * (index + 1)) / 7) }));
      undo = await undoCount(pane);
      await pressAndMove(pane, from, traced, (step) => expectDrawnAsRebuilt(pane, `なぞっている ${step}`));
      await expectDrawnAsRebuilt(pane, "なぞり終えた");
      expect(await undoCount(pane)).toBeGreaterThan(undo);
      await chooseSlot(pane, "select");

      const panFrom = await pageOf(pane, { x: LEG_SPAN * 2.5, y: -WAVE_HEIGHT * 2 });
      await pane.mouse.move(panFrom.x, panFrom.y);
      await pane.getByTestId("map-canvas").focus();
      await pane.keyboard.down(" ");
      await pane.mouse.down();
      for (const step of [1, 2, 3]) {
        await pane.mouse.move(panFrom.x + step * 15, panFrom.y + step * 4);
        await expectDrawnAsRebuilt(pane, `地図を引いている ${step}`);
      }
      await pane.mouse.up();
      await pane.keyboard.up(" ");
      await expectDrawnAsRebuilt(pane, "地図を引き終えた");

      await pane.keyboard.down("Alt");
      for (const delta of [-60, -60, 120]) {
        await pane.mouse.wheel(0, delta);
        await expectDrawnAsRebuilt(pane, `ホイールで ${delta}`);
      }
      await pane.keyboard.up("Alt");

      await fitCourse(pane);
      await clickMap(pane, segmentMiddle(SELECTED_LEG, BENDS, 10));
      expect((await mapState(pane)).selection?.kind, "取っ手を出したレッグ").toBe("leg");
      const plusMiddle = segmentMiddle(SELECTED_LEG, BENDS, 6);
      await pane.evaluate((centre) => window.omstrEditorTesting!.setViewport(centre, 4), plusMiddle);
      const plusAt = await pageOf(pane, plusMiddle);
      await pane.mouse.move(plusAt.x, plusAt.y);
      await expectDrawnAsRebuilt(pane, "取っ手を出したレッグの上");
      const plusesSeen = new Set<string>();
      await pane.keyboard.down("Alt");
      for (const delta of [-120, -120, -120, -120, -120, 120, 120, 120, 120, 120]) {
        await pane.mouse.wheel(0, delta);
        plusesSeen.add(JSON.stringify(await expectDrawnAsRebuilt(pane, `取っ手を出したままホイールで ${delta}`)));
      }
      await pane.keyboard.up("Alt");
      expect(plusesSeen.size, "縮尺で＋の並びが変わる所を通った").toBeGreaterThan(1);
    } finally {
      await projects.close();
    }
  });
});
