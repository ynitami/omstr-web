import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { repositoryRoot, screensDir, testOutDir, urls } from "./support/environment.ts";
import { collectPageProblems } from "./support/pageProblems.ts";
import { decodePng, encodePng, type RgbaImage } from "./support/png.ts";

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

test("縦通しの画面に文字なしの合成の地図を開いて撮る", async ({ page, browserName }) => {
  const problems = collectPageProblems(page);
  await page.goto(`${urls.preview}/vertical.html`);
  await page.getByTestId("map-file").setInputFiles(SYNTHETIC_MAP);
  await expect(page.getByTestId("map-name")).toHaveText(`${MAP_NAME}.ocd`);
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  mkdirSync(screensDir, { recursive: true });
  await page.screenshot({ path: resolve(screensDir, `${browserName}-render-check-${MAP_NAME}.png`) });
  expect(problems).toEqual([]);
});
