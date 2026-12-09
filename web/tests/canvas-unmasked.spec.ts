import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test } from "@playwright/test";
import { testOutDir } from "./support/environment.ts";
import { decodePng, encodePng } from "./support/png.ts";
import { judge, summary } from "./support/pixelJudge.ts";
import { failsAgainstSwiftShrunkTiles } from "./support/canvasTolerances.ts";
import {
  blankOut,
  canvasUnmasked,
  coursePaint,
  decodeRendered,
  numberRects,
  openCanvasCheck,
  openScene,
  showOf,
  swiftScene,
  type SceneRecord,
} from "./support/canvasScenes.ts";

const outDir = resolve(testOutDir, "canvas-unmasked");
const records = (JSON.parse(readFileSync(resolve(canvasUnmasked, "scenes.json"), "utf8")) as { scenes: SceneRecord[] }).scenes;

test("UnmaskedCanvasPicturesMatchThoseRecordedBeforeTheWhite", async ({ page }, testInfo) => {
  test.setTimeout(240_000);
  mkdirSync(outDir, { recursive: true });
  await openCanvasCheck(page);
  const results: { name: string; judgement: ReturnType<typeof summary>; numbers: number; swiftNumbers: number }[] = [];
  for (const record of records) {
    const folder = resolve(coursePaint, record.name);
    expect(createHash("sha256").update(readFileSync(resolve(folder, "project.json"))).digest("hex"), record.name).toBe(record.projectSHA256);
    const swift = swiftScene(record.name);
    await openScene(page, folder, showOf(record.name, swift));
    const [width, height] = record.size;
    const rendered = await page.evaluate((request) => window.omstrCanvasCheck.render(request), {
      centre: { x: record.centre[0], y: record.centre[1] },
      pixelsPerMm: record.pixelsPerMm,
      width,
      height,
    });
    const picture = decodeRendered(rendered.pixels, width, height);
    const reference = decodePng(readFileSync(resolve(canvasUnmasked, `${record.name}.png`)));
    const numbers = numberRects(await page.evaluate(() => window.omstrCanvasCheck.numberBoxes()), swift, record);
    const judgement = judge(blankOut(reference, numbers), blankOut(picture, numbers));
    writeFileSync(resolve(outDir, `${testInfo.project.name}-${record.name}.png`), encodePng(picture));
    const swiftNumbers = (swift?.courseItems ?? []).filter((item) => item.owner?.kind === "number").length;
    results.push({ name: record.name, judgement: summary(judgement), numbers: numbers.length, swiftNumbers });
  }
  writeFileSync(resolve(outDir, `${testInfo.project.name}-results.json`), `${JSON.stringify(results, null, 2)}\n`);
  expect(results).toHaveLength(9);
  expect(results.filter((result) => result.numbers !== result.swiftNumbers)).toEqual([]);
  expect(results.reduce((sum, result) => sum + result.numbers, 0)).toBeGreaterThan(0);
  expect(results.filter((result) => failsAgainstSwiftShrunkTiles(result.judgement))).toEqual([]);
});
