import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { testOutDir } from "./support/environment.ts";
import { decodePng, encodePng, type RgbaImage } from "./support/png.ts";
import { judge, summary, type Judgement } from "./support/pixelJudge.ts";
import * as text from "./support/textCheck.ts";
import { CUSTOM_TEXT_GROW_PIXELS, sceneItemsFailingAgainstSwiftShrunkTiles } from "./support/canvasTolerances.ts";
import { blankOut, canvasScenes, coursePaint, decodeRendered, numberRects, openCanvasCheck, openScene, showOf, swiftScene, type Rendered, type SceneRecord } from "./support/canvasScenes.ts";
import { customEntries, customTextRects, numberEntries, pictureFrame, swiftTextPieces, type SwiftSceneWithCustom } from "./support/canvasText.ts";

type Record = SceneRecord & { input: "course-paint" | "canvas-scenes"; scene: string };
type Exclusion = { scene: string; item: string; measured: string; reason: string };

type SceneResult = { name: string; judgement: Judgement; failing: string[]; numbers: number; customTexts: number; requestsLeft: number; building: boolean; scenesBuilt: number; drawn: string[] };
type ObjectReport = { object: number; script: string; failed: string[]; inkFailed: boolean; residual: unknown; tolerance: unknown; shifts: { comparison: string; failed: boolean }[] };
type TextReport = { name: string; rates: text.AreaRates; controls: { name: string; latin: number; failed: boolean }[]; objects: ObjectReport[] };

const outDir = resolve(testOutDir, "canvas-scenes");
const records = (JSON.parse(readFileSync(resolve(canvasScenes, "scenes.json"), "utf8")) as { scenes: Record[] }).scenes;
const exclusions = (JSON.parse(readFileSync(resolve(import.meta.dirname, "fixtures/canvas-exclusions.json"), "utf8")) as { excluded: Exclusion[] }).excluded;
const ADDED_STAGES: { [name: string]: number } = { "white-add-edit": 3, "tags-map-windows": 4, "tags-splits": 2, "tags-paper-notices": 4 };
const HIDING_SCENES = ["hide-in-white", "hide-reduced-map", "hide-north-lines"];
const PURPLE: [number, number, number] = [153, 51, 204];
const FINE_PIXELS_PER_MM = 8;
const SHIFT_STEPS = [1, 2, text.TEXT_SHIFT_PIXELS];

function excludedItems(scene: string) {
  return new Set(exclusions.filter((exclusion) => exclusion.scene === scene).map((exclusion) => exclusion.item));
}

function folderOf(record: Record) {
  return resolve(record.input === "course-paint" ? coursePaint : canvasScenes, record.scene);
}

function showFor(record: Record) {
  const swift = swiftScene(record.scene);
  const show = showOf(record.scene, swift);
  return record.scene in ADDED_STAGES ? { ...show, stage: ADDED_STAGES[record.scene] } : show;
}

async function draw(page: Page, record: Record, withoutText = false): Promise<Rendered> {
  const [width, height] = record.size;
  return page.evaluate((request) => window.omstrCanvasCheck.render(request), {
    centre: { x: record.centre[0], y: record.centre[1] },
    pixelsPerMm: record.pixelsPerMm,
    width,
    height,
    withoutText,
  });
}

async function textRects(page: Page, record: Record) {
  const swift = swiftScene(record.scene) as SwiftSceneWithCustom | null;
  const numbers = numberRects(await page.evaluate(() => window.omstrCanvasCheck.numberBoxes()), swift, record);
  const custom = customTextRects(await page.evaluate(() => window.omstrCanvasCheck.customTexts()), swiftTextPieces(swift), record, CUSTOM_TEXT_GROW_PIXELS);
  return { numbers, custom };
}

function insideRects(ink: Uint8Array, width: number, rects: { minX: number; minY: number; maxX: number; maxY: number }[]) {
  const kept = new Uint8Array(ink.length);
  for (const rect of rects) {
    for (let y = Math.max(0, rect.minY); y < Math.min(ink.length / width, rect.maxY); y++) {
      for (let x = Math.max(0, rect.minX); x < Math.min(width, rect.maxX); x++) kept[y * width + x] = ink[y * width + x];
    }
  }
  return kept;
}

function shiftInside(picture: RgbaImage, background: RgbaImage, rects: { minX: number; minY: number; maxX: number; maxY: number }[], by: number): RgbaImage {
  const data = new Uint8Array(picture.data);
  for (const rect of rects) {
    for (let y = Math.max(0, rect.minY - 2); y < Math.min(picture.height, rect.maxY + 2); y++) {
      for (let x = Math.max(0, rect.minX - 2); x < Math.min(picture.width, rect.maxX + 2 + by); x++) {
        const from = x - by;
        const source = from >= rect.minX - 2 && from < rect.maxX + 2 ? picture : background;
        const offset = (y * picture.width + Math.max(0, from)) * 4;
        data.set(source.data.subarray(offset, offset + 4), (y * picture.width + x) * 4);
      }
    }
  }
  return { width: picture.width, height: picture.height, data };
}

test("CanvasScenesMatchSwiftOutsideTheText", async ({ page }, testInfo) => {
  test.setTimeout(900_000);
  mkdirSync(outDir, { recursive: true });
  await openCanvasCheck(page);
  const results: SceneResult[] = [];
  for (const record of records) {
    const folder = folderOf(record);
    expect(existsSync(resolve(folder, "project.json")), record.name).toBe(true);
    expect(createHash("sha256").update(readFileSync(resolve(folder, "project.json"))).digest("hex"), record.name).toBe(record.projectSHA256);
    const opened = await openScene(page, folder, showFor(record));
    const rendered = await draw(page, record);
    const [width, height] = record.size;
    const picture = decodeRendered(rendered.pixels, width, height);
    const reference = decodePng(readFileSync(resolve(canvasScenes, `${record.name}.png`)));
    const { numbers, custom } = await textRects(page, record);
    const judgement = judge(blankOut(reference, [...numbers, ...custom]), blankOut(picture, [...numbers, ...custom]));
    writeFileSync(resolve(outDir, `${testInfo.project.name}-${record.name}.png`), encodePng(picture));
    results.push({
      name: record.name,
      judgement: summary(judgement),
      failing: sceneItemsFailingAgainstSwiftShrunkTiles(judgement),
      numbers: numbers.length,
      customTexts: custom.length,
      requestsLeft: opened.requests,
      building: opened.building,
      scenesBuilt: opened.scenesBuilt,
      drawn: rendered.frame.drawn,
    });
  }
  writeFileSync(resolve(outDir, `${testInfo.project.name}-results.json`), `${JSON.stringify(results, null, 2)}\n`);
  expect(results).toHaveLength(31);
  expect(results.filter((result) => result.requestsLeft > 0 || result.building)).toEqual([]);
  for (const name of HIDING_SCENES) {
    const drawn = results.find((result) => result.name === name)!.drawn;
    expect(drawn.some((id) => id.endsWith("-reduced") || id.endsWith("-north")), `${name} ${drawn}`).toBe(true);
  }
  expect(results.reduce((sum, result) => sum + result.numbers, 0)).toBeGreaterThan(0);
  const unexpected = results.flatMap((result) => result.failing.filter((item) => !excludedItems(result.name).has(item)).map((item) => `${result.name} ${item} ${JSON.stringify(result.judgement)}`));
  expect(unexpected).toEqual([]);
  const pixelExclusions = exclusions.filter((exclusion) => !exclusion.item.startsWith("object "));
  expect(pixelExclusions.length).toBeGreaterThan(0);
  const stillFailing = pixelExclusions.filter((exclusion) => results.find((result) => result.name === exclusion.scene)?.failing.includes(exclusion.item));
  expect(stillFailing).toEqual(pixelExclusions);
});

test("TheTextOfTheFinePicturesMatchesSwift", async ({ page }, testInfo) => {
  test.setTimeout(600_000);
  mkdirSync(outDir, { recursive: true });
  await openCanvasCheck(page);
  const fine = records.filter((record) => record.pixelsPerMm === FINE_PIXELS_PER_MM);
  const reports: TextReport[] = [];
  for (const record of fine) {
    await openScene(page, folderOf(record), showFor(record));
    const [width, height] = record.size;
    const picture = decodeRendered((await draw(page, record)).pixels, width, height);
    const background = decodeRendered((await draw(page, record, true)).pixels, width, height);
    const reference = decodePng(readFileSync(resolve(canvasScenes, `${record.name}.png`)));
    const swift = swiftScene(record.scene) as SwiftSceneWithCustom | null;
    const frame = pictureFrame(record);
    const boxes = await page.evaluate(() => window.omstrCanvasCheck.numberBoxes());
    const customTexts = await page.evaluate(() => window.omstrCanvasCheck.customTexts());
    const entries = [...numberEntries(boxes, swift, PURPLE), ...customEntries(customTexts, swiftTextPieces(swift))];
    const objects = text.withOwners(text.tableObjects(entries, frame.mmPerPixel).map((object) => text.objectPixels(frame, object)));
    const { numbers, custom } = await textRects(page, record);
    const textArea = [...numbers, ...custom];
    const swiftInk = insideRects(text.inkMask(reference, background), width, textArea);
    const rustInk = insideRects(text.inkMask(picture, background), width, textArea);
    const { area: _area, ...rates } = text.areaRates(reference, picture, swiftInk, rustInk, objects);
    const controls = [
      { name: "文字を描かない", picture: background },
      ...SHIFT_STEPS.map((by) => ({ name: `番号を右に ${by} 画素ずらす`, picture: shiftInside(picture, background, numbers, by) })),
    ].map(({ name, picture: control }) => {
      const { area: _controlArea, ...controlRates } = text.areaRates(reference, control, swiftInk, insideRects(text.inkMask(control, background), width, textArea), objects);
      return { name, latin: controlRates.latin, failed: controlRates.latin > text.TEXT_RATE_THRESHOLDS.latin };
    });
    const judgements = objects.map((o) => {
      const swiftPoints = text.inkPoints(o, swiftInk, reference, background);
      const rustPoints = text.inkPoints(o, rustInk, picture, background);
      const judgement = text.judgeObject(o.object, swiftPoints, rustPoints);
      const shifts = text.controlShifts(o.object).map(({ comparison, shift }) => ({
        comparison,
        failed: text.judgeObject(o.object, swiftPoints, text.inkPoints(o, rustInk, picture, background, shift)).failed.includes(comparison),
      }));
      return { object: o.object.index, script: o.object.script, failed: judgement.failed, inkFailed: judgement.inkFailed, residual: judgement.residual, tolerance: judgement.tolerance, shifts };
    });
    reports.push({ name: record.name, rates, controls, objects: judgements });
  }
  writeFileSync(resolve(outDir, `${testInfo.project.name}-text.json`), `${JSON.stringify(reports, null, 2)}\n`);
  expect(reports).toHaveLength(4);
  const textExclusions = exclusions.filter((exclusion) => exclusion.item.startsWith("object "));
  expect(textExclusions.length).toBeGreaterThan(0);
  expect(textExclusions.filter((exclusion) => !reports.some((report) => report.name === exclusion.scene && report.objects.some((o) => `object ${o.object}` === exclusion.item)))).toEqual([]);
  expect(reports.reduce((sum, report) => sum + report.objects.filter((o) => o.script === "latin").length, 0)).toBeGreaterThan(0);
  for (const report of reports) {
    expect(report.rates.latinPixels, report.name).toBeGreaterThan(0);
    expect(report.rates.latin, `${report.name} の欧文の所`).toBeLessThanOrEqual(text.TEXT_RATE_THRESHOLDS.latin);
    expect(report.controls.filter((control) => control.name === "文字を描かない" || control.name.includes(`${text.TEXT_SHIFT_PIXELS} 画素`)).every((control) => control.failed), `${report.name} ${JSON.stringify(report.controls)}`).toBe(true);
    const excluded = excludedItems(report.name);
    for (const o of report.objects.filter((candidate) => candidate.script === "latin" && excluded.has(`object ${candidate.object}`))) {
      expect(o.failed.length > 0 || o.inkFailed, `${report.name} の外した物 ${o.object} が今も合わない`).toBe(true);
    }
    for (const o of report.objects.filter((candidate) => candidate.script === "latin" && !excluded.has(`object ${candidate.object}`))) {
      const label = `${report.name} の物 ${o.object}`;
      expect(o.failed, `${label} ${JSON.stringify(o.residual)} ${JSON.stringify(o.tolerance)}`).toEqual([]);
      expect(o.inkFailed, label).toBe(false);
      expect(o.shifts.filter((shift) => !shift.failed), label).toEqual([]);
    }
  }
});
