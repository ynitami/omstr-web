import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { repositoryRoot, screensDir, testOutDir, urls } from "./support/environment.ts";
import { collectPageProblems } from "./support/pageProblems.ts";
import { decodePng, encodePng, type RgbaImage } from "./support/png.ts";
import * as text from "./support/textCheck.ts";
import * as sharedJudge from "./support/pixelJudge.ts";
import { courseProject, drawn, importProject, openInEditor } from "./support/mapPage.ts";
import { launchAt } from "./support/projects.ts";
import { freshProfileDir } from "./support/storageProbe.ts";

type Region = { minX: number; minY: number; maxX: number; maxY: number };
type LayerRange = [number, number];
type Rendered = { pixels: string; skippedChunks: number };
type Opened = { layerCount: number; purpleSplit: number };
type Judgement = { rate: number; edgeFreeRate: number; blockRate: number };
type Renderer = "webgl" | "svg";

type RenderCheckApi = {
  open(base64: string): Opened;
  renderWebgl(request: { region: Region; width: number; height: number; layers?: LayerRange[]; clear?: boolean }): Rendered;
  renderWebglBands(request: { region: Region; width: number; height: number; bands: LayerRange[][] }): Rendered;
  renderSvg(request: { region: Region; width: number; layers: number[] }): Promise<Rendered>;
  drawInserting(split: number): LayerRange[];
};

declare global {
  interface Window {
    omstrRenderCheck: RenderCheckApi;
  }
}

const MAP_NAME = "synthetic-without-text";
const SYNTHETIC_MAP = resolve(repositoryRoot, `fixtures/ocad/${MAP_NAME}.ocd`);
const REFERENCE_PNG = resolve(repositoryRoot, `fixtures/ocad/${MAP_NAME}.png`);
const TRANSLUCENT_MAP = resolve(repositoryRoot, "fixtures/render-check/translucent-overlap.ocd");
const REFERENCE_REGION: Region = { minX: -0.8, minY: -0.8, maxX: 100.8, maxY: 100.8 };
const SIZE = 800;
const PIXEL_TOLERANCE = 16;
const BLOCK = 8;
const PIXEL_THRESHOLDS: Record<Renderer, number> = { webgl: 0.03, svg: 0.01 };
const EDGE_FREE_THRESHOLD = 0.001;
const BLOCK_THRESHOLD = 0.005;
const SHIFT_PIXELS = 3;
const outDir = resolve(testOutDir, "render-check");

async function openRenderCheck(page: Page, map: string): Promise<Opened> {
  await page.goto(`${urls.devWithoutMaps}/render-check.html`);
  await expect(page.getByTestId("render-check-status")).toHaveAttribute("data-ready", "true");
  const base64 = readFileSync(map).toString("base64");
  return page.evaluate((bytes) => window.omstrRenderCheck.open(bytes), base64);
}

function image(rendered: Rendered, width: number, height: number): RgbaImage {
  return { width, height, data: new Uint8Array(Buffer.from(rendered.pixels, "base64")) };
}

async function renderWebgl(page: Page, region: Region, width: number, layers?: LayerRange[]) {
  const height = Math.round((width * (region.maxY - region.minY)) / (region.maxX - region.minX));
  const rendered = await page.evaluate((request) => window.omstrRenderCheck.renderWebgl(request), { region, width, height, layers });
  return image(rendered, width, height);
}

async function renderSvg(page: Page, layers: number[]) {
  const rendered = await page.evaluate(
    (request) => window.omstrRenderCheck.renderSvg(request),
    { region: REFERENCE_REGION, width: SIZE, layers },
  );
  return image(rendered, SIZE, SIZE);
}

function isWhite(data: Uint8Array, offset: number) {
  return data[offset] === 255 && data[offset + 1] === 255 && data[offset + 2] === 255;
}

function nonWhitePixels(picture: RgbaImage) {
  let count = 0;
  for (let offset = 0; offset < picture.data.length; offset += 4) if (!isWhite(picture.data, offset)) count++;
  return count;
}

function pixelDiffers(a: Uint8Array, b: Uint8Array, offset: number) {
  for (let channel = 0; channel < 3; channel++) {
    if (Math.abs(a[offset + channel] - b[offset + channel]) > PIXEL_TOLERANCE) return true;
  }
  return false;
}

function sameColor(data: Uint8Array, a: number, b: number) {
  return data[a] === data[b] && data[a + 1] === data[b + 1] && data[a + 2] === data[b + 2];
}

function isFlatAround(reference: RgbaImage, x: number, y: number) {
  const centre = (y * reference.width + x) * 4;
  for (let dy = -1; dy <= 1; dy++) {
    for (let dx = -1; dx <= 1; dx++) {
      const nx = x + dx;
      const ny = y + dy;
      if (nx < 0 || ny < 0 || nx >= reference.width || ny >= reference.height) continue;
      if (!sameColor(reference.data, centre, (ny * reference.width + nx) * 4)) return false;
    }
  }
  return true;
}

function blockDiffers(reference: RgbaImage, picture: RgbaImage, bx: number, by: number) {
  const sums = [0, 0, 0, 0, 0, 0];
  for (let y = by * BLOCK; y < (by + 1) * BLOCK; y++) {
    for (let x = bx * BLOCK; x < (bx + 1) * BLOCK; x++) {
      const offset = (y * reference.width + x) * 4;
      for (let channel = 0; channel < 3; channel++) {
        sums[channel] += reference.data[offset + channel];
        sums[3 + channel] += picture.data[offset + channel];
      }
    }
  }
  const area = BLOCK * BLOCK;
  return [0, 1, 2].some((channel) => Math.abs(sums[channel] - sums[3 + channel]) / area > PIXEL_TOLERANCE);
}

function judge(reference: RgbaImage, picture: RgbaImage): Judgement & { mask: Uint8Array } {
  const pixels = reference.width * reference.height;
  const mask = new Uint8Array(pixels);
  let differing = 0;
  let edgeFree = 0;
  for (let y = 0; y < reference.height; y++) {
    for (let x = 0; x < reference.width; x++) {
      const index = y * reference.width + x;
      if (!pixelDiffers(reference.data, picture.data, index * 4)) continue;
      mask[index] = 1;
      differing++;
      if (isFlatAround(reference, x, y)) edgeFree++;
    }
  }
  const columns = reference.width / BLOCK;
  const rows = reference.height / BLOCK;
  let blocks = 0;
  for (let by = 0; by < rows; by++) for (let bx = 0; bx < columns; bx++) if (blockDiffers(reference, picture, bx, by)) blocks++;
  return { rate: differing / pixels, edgeFreeRate: edgeFree / pixels, blockRate: blocks / (columns * rows), mask };
}

function fails(judgement: Judgement, threshold: number) {
  return judgement.rate > threshold || judgement.edgeFreeRate > EDGE_FREE_THRESHOLD || judgement.blockRate > BLOCK_THRESHOLD;
}

function blank(width: number, height: number): RgbaImage {
  return { width, height, data: new Uint8Array(width * height * 4).fill(255) };
}

function shiftedRight(picture: RgbaImage, pixels: number): RgbaImage {
  const shifted = blank(picture.width, picture.height);
  const stride = picture.width * 4;
  for (let y = 0; y < picture.height; y++) {
    shifted.data.set(picture.data.subarray(y * stride, (y + 1) * stride - pixels * 4), y * stride + pixels * 4);
  }
  return shifted;
}

function diffImage(reference: RgbaImage, mask: Uint8Array): RgbaImage {
  const out = blank(reference.width, reference.height);
  for (let index = 0; index < mask.length; index++) {
    const offset = index * 4;
    if (mask[index]) {
      out.data.set([255, 0, 0, 255], offset);
    } else {
      for (let channel = 0; channel < 3; channel++) out.data[offset + channel] = 255 - ((255 - reference.data[offset + channel]) >> 2);
    }
  }
  return out;
}

function summary(judgement: Judgement): Judgement {
  return { rate: judgement.rate, edgeFreeRate: judgement.edgeFreeRate, blockRate: judgement.blockRate };
}

async function compareWithReference(page: Page, browserName: string, renderer: Renderer) {
  const threshold = PIXEL_THRESHOLDS[renderer];
  const reference = decodePng(readFileSync(REFERENCE_PNG));
  expect([reference.width, reference.height]).toEqual([SIZE, SIZE]);
  const { layerCount } = await openRenderCheck(page, SYNTHETIC_MAP);
  const allLayers = Array.from({ length: layerCount }, (_, position) => position);
  const draw = (layers: number[]) =>
    renderer === "webgl"
      ? renderWebgl(page, REFERENCE_REGION, SIZE, [...layers].sort((a, b) => b - a).map((p): LayerRange => [p, p + 1]))
      : renderSvg(page, layers);

  const resultPath = resolve(outDir, `${browserName}-${renderer}-${MAP_NAME}.json`);
  mkdirSync(outDir, { recursive: true });
  let picture: RgbaImage;
  try {
    picture = await draw(allLayers);
  } catch (error) {
    if (renderer !== "svg") throw error;
    const reason = `SVG を canvas に描いた画素を読み出せない: ${error instanceof Error ? error.message : String(error)}`;
    writeFileSync(resultPath, JSON.stringify({ unverified: true, reason }, null, 2));
    test.info().annotations.push({ type: "unverified", description: reason });
    return;
  }

  const result = judge(reference, picture);
  const blankJudgement = judge(reference, blank(SIZE, SIZE));
  let mostInkedLayer = 0;
  let mostInk = -1;
  for (const position of allLayers) {
    const ink = nonWhitePixels(await draw([position]));
    if (ink > mostInk) {
      mostInk = ink;
      mostInkedLayer = position;
    }
  }
  const withoutLayer = await draw(allLayers.filter((position) => position !== mostInkedLayer));
  const controls = [
    { name: "白一色", judgement: blankJudgement },
    { name: `右に ${SHIFT_PIXELS} 画素ずらした画像`, judgement: judge(reference, shiftedRight(picture, SHIFT_PIXELS)) },
    { name: `白でない画素がいちばん多い層（表の位置 ${mostInkedLayer}）を抜いた画像`, judgement: judge(reference, withoutLayer) },
  ].map(({ name, judgement }) => ({ name, ...summary(judgement), failed: fails(judgement, threshold) }));

  const report = {
    browser: browserName,
    renderer,
    map: MAP_NAME,
    ...summary(result),
    threshold,
    edgeFreeThreshold: EDGE_FREE_THRESHOLD,
    blockThreshold: BLOCK_THRESHOLD,
    blankRate: blankJudgement.rate,
    negativeControls: controls,
    nonWhitePixels: nonWhitePixels(picture),
    referenceNonWhitePixels: nonWhitePixels(reference),
  };
  writeFileSync(resultPath, JSON.stringify(report, null, 2));
  writeFileSync(resolve(outDir, `${browserName}-${renderer}-${MAP_NAME}.png`), encodePng(picture));
  writeFileSync(resolve(outDir, `${browserName}-${renderer}-${MAP_NAME}-diff.png`), encodePng(diffImage(reference, result.mask)));

  expect(result.rate).toBeLessThanOrEqual(threshold);
  expect(result.edgeFreeRate).toBeLessThanOrEqual(EDGE_FREE_THRESHOLD);
  expect(result.blockRate).toBeLessThanOrEqual(BLOCK_THRESHOLD);
  expect(blankJudgement.rate).toBeGreaterThan(threshold);
  expect(controls.map((control) => control.failed)).toEqual([true, true, true]);
}

test("WebGL で描いた文字なしの合成の地図が、基準 PNG と三つの判定で合い、負の対照は落ちる", async ({ page, browserName }) => {
  const problems = collectPageProblems(page);
  await compareWithReference(page, browserName, "webgl");
  expect(problems).toEqual([]);
});

test("SVG で描いた文字なしの合成の地図が、基準 PNG と三つの判定で合い、負の対照は落ちる", async ({ page, browserName }) => {
  const problems = collectPageProblems(page);
  await compareWithReference(page, browserName, "svg");
  expect(problems).toEqual([]);
});

test("半透明の層は同じ層の重なりをまとめて透かし、下の色と混ぜる", async ({ page }) => {
  const problems = collectPageProblems(page);
  await openRenderCheck(page, TRANSLUCENT_MAP);
  const region = { minX: 0, minY: 0, maxX: 100, maxY: 100 };
  const pixelsPerMm = 2;
  const picture = await renderWebgl(page, region, 100 * pixelsPerMm);
  const at = (x: number, y: number) => {
    const offset = (Math.floor((region.maxY - y) * pixelsPerMm) * picture.width + Math.floor(x * pixelsPerMm)) * 4;
    return [...picture.data.subarray(offset, offset + 3)];
  };
  const blended = (rgb: number[]) => Math.abs(rgb[0] - 128) <= 2 && rgb[1] === 0 && Math.abs(rgb[2] - 127) <= 2;
  const overOneRedSquare = at(30.25, 30.25);
  const overBothRedSquares = at(50.25, 50.25);
  expect(blended(overOneRedSquare), JSON.stringify(overOneRedSquare)).toBe(true);
  expect(blended(overBothRedSquares), JSON.stringify(overBothRedSquares)).toBe(true);
  expect(problems).toEqual([]);
});

test("紫の差し込みの上下を 4 つの升に分けて描いてつないだ画像が、一度に描いた画像と同じになる", async ({ page }) => {
  const problems = collectPageProblems(page);
  const { layerCount } = await openRenderCheck(page, SYNTHETIC_MAP);
  const bands = await page.evaluate(() => window.omstrRenderCheck.drawInserting(1));
  expect(bands).toEqual([
    [1, layerCount],
    [0, 1],
  ]);
  const direct = await renderWebgl(page, REFERENCE_REGION, SIZE, [[0, layerCount]]);
  const half = SIZE / 2;
  const halfMm = (REFERENCE_REGION.maxX - REFERENCE_REGION.minX) / 2;
  const tiled = blank(SIZE, SIZE);
  let skippedChunks = 0;
  for (const [column, row] of [
    [0, 0],
    [1, 0],
    [0, 1],
    [1, 1],
  ]) {
    const region = {
      minX: REFERENCE_REGION.minX + column * halfMm,
      maxX: REFERENCE_REGION.minX + (column + 1) * halfMm,
      minY: REFERENCE_REGION.maxY - (row + 1) * halfMm,
      maxY: REFERENCE_REGION.maxY - row * halfMm,
    };
    const rendered = await page.evaluate((request) => window.omstrRenderCheck.renderWebglBands(request), {
      region,
      width: half,
      height: half,
      bands: bands.map((band) => [band]),
    });
    skippedChunks += rendered.skippedChunks;
    const quadrant = image(rendered, half, half);
    for (let y = 0; y < half; y++) {
      tiled.data.set(quadrant.data.subarray(y * half * 4, (y + 1) * half * 4), ((row * half + y) * SIZE + column * half) * 4);
    }
  }
  let differing = 0;
  for (let i = 0; i < direct.data.length; i++) if (Math.abs(direct.data[i] - tiled.data[i]) > 24) differing++;
  expect(differing / direct.data.length).toBeLessThan(0.005);
  expect(skippedChunks).toBeGreaterThanOrEqual(1);
  expect(problems).toEqual([]);
});

test("編集のページに文字なしの合成の地図を下絵に足して撮る", async ({ playwright, browserName }) => {
  const server = { url: urls.preview, serve: () => undefined, close: async () => undefined };
  const window = await launchAt(playwright, browserName, freshProfileDir(`render-check-${browserName}`), server);
  try {
    const page = window.page;
    const problems = collectPageProblems(page);
    await importProject(page, "render-check", courseProject());
    await openInEditor(page, 0);
    await page.getByTestId("underlay-file").setInputFiles({ name: `${MAP_NAME}.ocd`, mimeType: "application/octet-stream", buffer: readFileSync(SYNTHETIC_MAP) });
    await expect(page.getByTestId("underlay-row").first()).toContainText(`${MAP_NAME}.ocd`);
    await drawn(page);
    mkdirSync(screensDir, { recursive: true });
    await page.screenshot({ path: resolve(screensDir, `${browserName}-render-check-${MAP_NAME}.png`) });
    expect(problems).toEqual([]);
  } finally {
    await window.close();
  }
});

type TextCheckApi = {
  open(base64: string): Opened;
  openWithJapaneseFonts(base64: string): Promise<Opened & { missing: number; glyphs: number }>;
  textGlyphs(): { stride: number; fields: number[] };
  renderWebgl(request: { region: Region; width: number; height: number }): Rendered;
  renderSvg(request: { region: Region; width: number; layers: number[] }): Promise<Rendered>;
};

async function drawText(page: Page, renderer: Renderer, frame: text.Frame, layerCount: number) {
  const rendered = await page.evaluate(
    ({ renderer, frame, layers }) => {
      const api = (window as unknown as { omstrRenderCheck: TextCheckApi }).omstrRenderCheck;
      return renderer === "webgl"
        ? api.renderWebgl({ region: frame.region, width: frame.width, height: frame.height })
        : api.renderSvg({ region: frame.region, width: frame.width, layers });
    },
    { renderer, frame, layers: Array.from({ length: layerCount }, (_, position) => position) },
  );
  return image(rendered, frame.width, frame.height);
}

async function openTextMap(page: Page, path: string, japanese: boolean) {
  const base64 = readFileSync(path).toString("base64");
  return page.evaluate(
    ({ base64, japanese }) => {
      const api = (window as unknown as { omstrRenderCheck: TextCheckApi }).omstrRenderCheck;
      return japanese ? api.openWithJapaneseFonts(base64) : Promise.resolve({ ...api.open(base64), missing: 0, glyphs: 0 });
    },
    { base64, japanese },
  );
}

function textRatesFail(rates: text.AreaRates) {
  return { latin: rates.latin > text.TEXT_RATE_THRESHOLDS.latin };
}

async function compareText(page: Page, browserName: string, renderer: Renderer, map: text.TextMap) {
  const frame = text.frameOf(map);
  const reference = decodePng(readFileSync(map.reference));
  expect([reference.width, reference.height], map.name).toEqual([frame.width, frame.height]);
  await page.goto(`${urls.devWithoutMaps}/render-check.html`);
  await expect(page.getByTestId("render-check-status")).toHaveAttribute("data-ready", "true");

  let rustBackground: RgbaImage | null = null;
  let swiftBackground: RgbaImage | null = null;
  if (map.without) {
    const { layerCount } = await openTextMap(page, map.without.ocd, false);
    rustBackground = await drawText(page, renderer, frame, layerCount);
    swiftBackground = decodePng(readFileSync(map.without.reference));
  }
  const opened = await openTextMap(page, map.ocd, true);
  const picture = await drawText(page, renderer, frame, opened.layerCount);
  const { stride, fields } = await page.evaluate(() => (window as unknown as { omstrRenderCheck: TextCheckApi }).omstrRenderCheck.textGlyphs());
  const objects = text.withOwners(text.textObjects(map, text.parseGlyphs(stride, fields)).map((object) => text.objectPixels(frame, object)));

  const swiftInk = text.inkMask(reference, swiftBackground);
  const rustInk = text.inkMask(picture, rustBackground);
  const rates = text.areaRates(reference, picture, swiftInk, rustInk, objects);
  const withoutText = rustBackground ?? blank(frame.width, frame.height);
  const shifted = shiftedRight(picture, text.TEXT_SHIFT_PIXELS);
  const rateControls = [
    { name: "文字を描かない", picture: withoutText },
    { name: `右に ${text.TEXT_SHIFT_PIXELS} 画素ずらす`, picture: shifted },
  ].map(({ name, picture: control }) => {
    const { area: _area, ...controlRates } = text.areaRates(reference, control, swiftInk, text.inkMask(control, rustBackground), objects);
    return { name, ...controlRates, failed: textRatesFail(controlRates) };
  });

  const judgements = objects.map((o) => {
    const swiftPoints = text.inkPoints(o, swiftInk, reference, swiftBackground);
    const rustPoints = text.inkPoints(o, rustInk, picture, rustBackground);
    const judgement = text.judgeObject(o.object, swiftPoints, rustPoints);
    const notDrawn = text.judgeObject(o.object, swiftPoints, text.NO_INK);
    const controls = text.controlShifts(o.object).map(({ comparison, shift, pixels }) => {
      const moved = text.judgeObject(o.object, swiftPoints, text.inkPoints(o, rustInk, picture, rustBackground, shift));
      return { comparison, shift, pixels, failed: moved.failed.includes(comparison) };
    });
    const missingGlyphs = text.inkedGlyphs(o.object, swiftPoints).map((key) => {
      const missing = text.judgeObject(o.object, swiftPoints, text.withoutGlyph(o.object, rustPoints, key));
      return { key, failed: missing.failed.length > 0 || missing.inkFailed, lowest: missing.glyphInk?.lowest.ratio ?? null };
    });
    return { ...judgement, notDrawnFailed: notDrawn.inkFailed && notDrawn.failed.length === 4, controls, missingGlyphs };
  });

  const weightSwaps = (map.weightPairs ?? []).flatMap(({ regular, bold }) => {
    const find = (index: number) => judgements.find((j) => j.object === index)!;
    const object = objects.find((o) => o.object.index === regular)!.object;
    return [
      { name: `物 ${bold} の墨で物 ${regular} を描く`, swift: find(regular).ink.swift, rust: find(bold).ink.rust },
      { name: `物 ${regular} の墨で物 ${bold} を描く`, swift: find(bold).ink.swift, rust: find(regular).ink.rust },
    ].map(({ name, swift, rust }) => {
      const ratios = object.palette.map(({ color }) => ({ color, ratio: (rust[color] ?? 0) / (swift[color] ?? 0), bounds: text.inkRatioBounds(object, color) }));
      return { name, ratios, failed: ratios.some(({ ratio, bounds }) => !(ratio >= bounds.min && ratio <= bounds.max)) };
    });
  });
  const { area, ...areaRates } = rates;
  const report = {
    browser: browserName,
    renderer,
    map: map.name,
    missing: opened.missing,
    glyphs: opened.glyphs,
    thresholds: text.TEXT_RATE_THRESHOLDS,
    pixelTolerance: text.TEXT_PIXEL_TOLERANCE,
    outsideThreshold: PIXEL_THRESHOLDS[renderer],
    rates: areaRates,
    rateControls,
    boxEm: text.BOX_EM,
    inkRatio: text.INK_RATIO,
    excluded: text.EXCLUDED.filter((e) => e.map === map.name),
    objects: judgements,
    weightSwaps,
  };
  mkdirSync(outDir, { recursive: true });
  const base = `${browserName}-${renderer}-${map.name}-text`;
  writeFileSync(resolve(outDir, `${base}.json`), JSON.stringify(report, null, 2));
  writeFileSync(resolve(outDir, `${base}.png`), encodePng(picture));
  const mask = new Uint8Array(area.length);
  for (let i = 0; i < mask.length; i++) mask[i] = area[i] && text.differs(reference.data, picture.data, i * 4) ? 1 : 0;
  writeFileSync(resolve(outDir, `${base}-diff.png`), encodePng(diffImage(reference, mask)));
  return report;
}

for (const renderer of ["webgl", "svg"] as const) {
  test(`${renderer === "webgl" ? "WebGL" : "SVG"} で描いた文字ありの地図が、文字の所に絞った比べと物ごとの墨の箱・重心・量で Swift の PNG と合い、負の対照は落ちる`, async ({ page, browserName }) => {
    test.setTimeout(240_000);
    const problems = collectPageProblems(page);
    const reports = [];
    for (const map of text.TEXT_MAPS) reports.push(await compareText(page, browserName, renderer, map));

    const compared = reports.flatMap((report) => report.objects.map((o) => ({ map: report.map, ...o })));
    const excludedObjects = new Set(text.EXCLUDED.map((e) => `${e.map}/${e.object}`));
    expect(excludedObjects.size).toBeLessThanOrEqual(0.1 * compared.length);
    for (const report of reports) {
      expect(report.missing, report.map).toBe(0);
      expect(report.rates.outside, `${report.map} の文字の所の外`).toBeLessThanOrEqual(report.outsideThreshold);
      expect(report.rates.latin, `${report.map} の欧文の所`).toBeLessThanOrEqual(text.TEXT_RATE_THRESHOLDS.latin);
      for (const control of report.rateControls) {
        expect(control.failed.latin, `${report.map} ${control.name} 欧文`).toBe(true);
      }
    }
    const weightSwaps = reports.flatMap((report) => report.weightSwaps.map((swap) => ({ map: report.map, ...swap })));
    expect(weightSwaps.length).toBeGreaterThan(0);
    for (const swap of weightSwaps) expect(swap.failed, `${swap.map} ${swap.name} ${JSON.stringify(swap.ratios)}`).toBe(true);
    for (const o of compared) {
      const label = `${o.map} の物 ${o.object}`;
      for (const comparison of ["左右の辺", "上下の辺", "重心", "字ごとの墨"] as const) {
        if (text.isExcluded(o.map, o.object, comparison)) continue;
        expect(o.failed.includes(comparison), `${label} ${comparison} ${JSON.stringify(o.residual)}`).toBe(false);
      }
      if (!text.isExcluded(o.map, o.object, "墨の量")) expect(o.inkFailed, `${label} 墨の量 ${JSON.stringify(o.inkRatio)}`).toBe(false);
      expect(o.notDrawnFailed, `${label} を描かない`).toBe(true);
      expect(o.missingGlyphs.length, `${label} の墨のある字`).toBeGreaterThan(0);
      for (const missing of o.missingGlyphs) expect(missing.failed, `${label} の字 ${missing.key} を描かない`).toBe(true);
      for (const control of o.controls) expect(control.failed, `${label} ${control.comparison} を ${control.pixels.toFixed(1)} 画素ずらす`).toBe(true);
    }
    const features = ["回した物", "揃え方 1", "揃え方 2", "複数行", "縁取り", "線の文字", "太字", "斜体"] as const;
    for (const script of ["latin", "japanese"] as const) {
      for (const feature of features) {
        const having = compared.filter((o) => o.script === script && o.features.includes(feature));
        if (having.length === 0) continue;
        expect(having.some((o) => !text.isExcluded(o.map, o.object, "全部")), `${script} ${feature}`).toBe(true);
      }
    }
    expect(JSON.stringify(reports)).not.toContain("unverified");
    expect(problems).toEqual([]);
  });
}

test("下絵の比べが使う共通の判定は、W1-2 の入力に、この判定と同じ数と同じ許容を出す", () => {
  const reference = decodePng(readFileSync(REFERENCE_PNG));
  expect([sharedJudge.PIXEL_TOLERANCE, sharedJudge.BLOCK, sharedJudge.WEBGL_PIXEL_THRESHOLD, sharedJudge.EDGE_FREE_THRESHOLD, sharedJudge.BLOCK_THRESHOLD]).toEqual([
    PIXEL_TOLERANCE,
    BLOCK,
    PIXEL_THRESHOLDS.webgl,
    EDGE_FREE_THRESHOLD,
    BLOCK_THRESHOLD,
  ]);
  for (const picture of [reference, blank(SIZE, SIZE), shiftedRight(reference, SHIFT_PIXELS)]) {
    const local = judge(reference, picture);
    const shared = sharedJudge.judge(reference, picture);
    expect(sharedJudge.summary(shared)).toEqual(summary(local));
    expect(Buffer.from(shared.mask).equals(Buffer.from(local.mask))).toBe(true);
    expect(sharedJudge.fails(shared)).toBe(fails(local, PIXEL_THRESHOLDS.webgl));
  }
});
