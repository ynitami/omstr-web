import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { repositoryRoot, testOutDir, urls } from "./support/environment.ts";
import { collectPageProblems } from "./support/pageProblems.ts";
import { decodePng, encodePng, type RgbaImage } from "./support/png.ts";
import { BLOCK_THRESHOLD, EDGE_FREE_THRESHOLD, fails, judge, summary, WEBGL_PIXEL_THRESHOLD } from "./support/pixelJudge.ts";

type Rect = { min_x: number; min_y: number; max_x: number; max_y: number };
type Transform = { a: number; b: number; c: number; d: number; tx: number; ty: number };
type Display = { dim_percent: number; grayscale: boolean };
type RecordedUnderlay = {
  id: string;
  kind: "ocad" | "pdf" | "image";
  file: string;
  to_reference: Transform;
  display: Display;
  purple_blend: "insert" | "multiply";
  pdf_page: number | null;
  pixels_per_millimetre: number | null;
  read_pixels_per_millimetre: number | null;
  native_bounds: Rect;
  reference_bounds: Rect;
  media_box_pt: Rect | null;
  image_size: { width: number; height: number } | null;
};
type Sample = {
  name: string;
  png: string;
  width: number;
  height: number;
  region: Rect;
  pixels_per_mm: number;
  purple_mode: "insert" | "multiply_on_top";
  order: string[];
  underlays: RecordedUnderlay[];
};
type Fields = [number, number, number, number];
type Affine = [number, number, number, number, number, number];
type DisplayFields = { dimPercent: number; grayscale: boolean };
type OpenedSummary = {
  nativeBounds: Fields;
  referenceBounds: Fields;
  mediaBoxPt: Fields | null;
  pageRotation: number | null;
  pageCount: number | null;
  imageSize: [number, number] | null;
  filePixelsPerMillimetre: number | null;
  tileCount: number;
  rasterWidth: number;
  rasterHeight: number;
  requestedPixels: number;
  reduced: boolean;
  liveWorkers: number;
};
type Region = { minX: number; minY: number; maxX: number; maxY: number };
type CompositionLayer = { map: true } | { underlay: string; toReference: Affine; display: DisplayFields };
type OpenInput = {
  id: string;
  base64: string;
  fileName: string;
  pdfPage: number;
  pixelsPerMillimetre: number | null;
  toReference: Affine;
  tileLimit?: number;
  pixelLimit?: number;
};

type UnderlayCheckApi = {
  open(base64: string): unknown;
  openUnderlay(input: OpenInput): Promise<OpenedSummary>;
  renderComposition(request: { region: Region; width: number; height: number; layers: CompositionLayer[] }): { pixels: string };
  underlayOrder(ids: string[], kinds: string[], insertsPurple: boolean[]): { insertsPurple: boolean; ids: string[] };
  liveWorkerCount(): number;
};

type UnderlayWindow = { omstrRenderCheck: UnderlayCheckApi };

const folder = resolve(repositoryRoot, "fixtures/underlay");
const outDir = resolve(testOutDir, "underlay-check");
const BOUNDS_TOLERANCE_MM = 1e-6;
const SHIFT_PIXELS = 3;
const SPLIT_TILE_LIMIT = 100;
const samples: Sample[] = readdirSync(folder)
  .filter((name) => name.endsWith(".json") && name !== "dpi.json" && name !== "pdf-boxes.json")
  .sort()
  .map((name) => JSON.parse(readFileSync(resolve(folder, name), "utf8")));

const fields = (rect: Rect): Fields => [rect.min_x, rect.min_y, rect.max_x, rect.max_y];
const affine = (t: Transform): Affine => [t.a, t.b, t.c, t.d, t.tx, t.ty];
const displayOf = (display: Display): DisplayFields => ({ dimPercent: display.dim_percent, grayscale: display.grayscale });
const base64Of = (file: string) => readFileSync(resolve(folder, file)).toString("base64");
const regionOf = (rect: Rect): Region => ({ minX: rect.min_x, minY: rect.min_y, maxX: rect.max_x, maxY: rect.max_y });

function expectNear(label: string, actual: Fields, expected: Fields) {
  const worst = Math.max(...actual.map((value, index) => Math.abs(value - expected[index])));
  expect(worst, `${label}: ${JSON.stringify(actual)} と ${JSON.stringify(expected)}`).toBeLessThanOrEqual(BOUNDS_TOLERANCE_MM);
}

async function openPage(page: Page) {
  await page.goto(`${urls.devWithoutMaps}/render-check.html`);
  await expect(page.getByTestId("render-check-status")).toHaveAttribute("data-ready", "true");
}

function openUnderlay(page: Page, input: OpenInput) {
  return page.evaluate((request) => (window as unknown as UnderlayWindow).omstrRenderCheck.openUnderlay(request), input);
}

function rasterUnderlays(sample: Sample) {
  return sample.underlays.filter((underlay): underlay is RecordedUnderlay & { kind: "pdf" | "image" } => underlay.kind !== "ocad");
}

function openInput(underlay: RecordedUnderlay & { kind: "pdf" | "image" }, overrides: Partial<OpenInput> = {}): OpenInput {
  return {
    id: underlay.id,
    base64: base64Of(underlay.file),
    fileName: underlay.file,
    pdfPage: underlay.pdf_page ?? 0,
    pixelsPerMillimetre: underlay.pixels_per_millimetre,
    toReference: affine(underlay.to_reference),
    ...overrides,
  };
}

async function openSample(page: Page, sample: Sample, tileLimit?: number) {
  if (sample.underlays.some((underlay) => underlay.kind === "ocad")) {
    const ocad = sample.underlays.find((underlay) => underlay.kind === "ocad")!;
    await page.evaluate((bytes) => (window as unknown as UnderlayWindow).omstrRenderCheck.open(bytes), base64Of(ocad.file));
  }
  const opened = new Map<string, OpenedSummary>();
  for (const underlay of rasterUnderlays(sample)) {
    opened.set(underlay.id, await openUnderlay(page, openInput(underlay, tileLimit ? { tileLimit } : {})));
  }
  return opened;
}

function flippedVertically(toReference: Affine, nativeBounds: Fields): Affine {
  const [a, b, c, d, tx, ty] = toReference;
  const across = nativeBounds[1] + nativeBounds[3];
  return [a, b, -c, -d, tx + c * across, ty + d * across];
}

function shiftedRight(toReference: Affine, millimetres: number): Affine {
  const [a, b, c, d, tx, ty] = toReference;
  return [a, b, c, d, tx + millimetres, ty];
}

type Variant = {
  order?: string[];
  skipUnderlays?: boolean;
  transform?: (underlay: RecordedUnderlay, toReference: Affine) => Affine;
  plainDisplay?: boolean;
  substitute?: Map<string, string>;
};

function layersOf(sample: Sample, order: string[], variant: Variant = {}): CompositionLayer[] {
  return (variant.order ?? order).flatMap((id): CompositionLayer[] => {
    const underlay = sample.underlays.find((candidate) => candidate.id === id)!;
    if (underlay.kind === "ocad") return [{ map: true }];
    if (variant.skipUnderlays) return [];
    const toReference = affine(underlay.to_reference);
    return [
      {
        underlay: variant.substitute?.get(id) ?? id,
        toReference: variant.transform ? variant.transform(underlay, toReference) : toReference,
        display: variant.plainDisplay ? { dimPercent: 0, grayscale: false } : displayOf(underlay.display),
      },
    ];
  });
}

async function render(page: Page, sample: Sample, layers: CompositionLayer[]): Promise<RgbaImage> {
  const rendered = await page.evaluate((request) => (window as unknown as UnderlayWindow).omstrRenderCheck.renderComposition(request), {
    region: regionOf(sample.region),
    width: sample.width,
    height: sample.height,
    layers,
  });
  return { width: sample.width, height: sample.height, data: new Uint8Array(Buffer.from(rendered.pixels, "base64")) };
}

function hasDisplay(sample: Sample) {
  return rasterUnderlays(sample).some((underlay) => underlay.display.grayscale || underlay.display.dim_percent > 0);
}

for (const sample of samples) {
  test(`下絵を描く: Swift の正解の見本 ${sample.name} と W1 の三つの判定で合い、負の対照は落ちる`, async ({ page, browserName }) => {
    const problems = collectPageProblems(page);
    await openPage(page);
    const opened = await openSample(page, sample);
    for (const underlay of rasterUnderlays(sample)) {
      const result = opened.get(underlay.id)!;
      expectNear(`${underlay.id} の native_bounds`, result.nativeBounds, fields(underlay.native_bounds));
      expectNear(`${underlay.id} の reference_bounds`, result.referenceBounds, fields(underlay.reference_bounds));
      if (underlay.media_box_pt) expect(result.mediaBoxPt).toEqual(fields(underlay.media_box_pt));
      if (underlay.image_size) expect(result.imageSize).toEqual([underlay.image_size.width, underlay.image_size.height]);
      if (underlay.kind === "image") expect(result.filePixelsPerMillimetre).toBe(underlay.read_pixels_per_millimetre);
    }
    expect(await page.evaluate(() => (window as unknown as UnderlayWindow).omstrRenderCheck.liveWorkerCount())).toBe(0);

    const order = await page.evaluate(
      ([ids, kinds, inserts]) => (window as unknown as UnderlayWindow).omstrRenderCheck.underlayOrder(ids, kinds, inserts),
      [sample.underlays.map((u) => u.id), sample.underlays.map((u) => u.kind), sample.underlays.map((u) => u.purple_blend === "insert")] as const,
    );
    expect(order).toEqual({ insertsPurple: sample.purple_mode === "insert", ids: sample.order });

    const reference = decodePng(readFileSync(resolve(folder, sample.png)));
    const picture = await render(page, sample, layersOf(sample, order.ids));
    const result = judge(reference, picture);

    const controls: { name: string; picture: RgbaImage }[] = [];
    controls.push({ name: "下絵を描かない", picture: await render(page, sample, layersOf(sample, order.ids, { skipUnderlays: true })) });
    const shiftMm = SHIFT_PIXELS / sample.pixels_per_mm;
    controls.push({
      name: `下絵を右に ${SHIFT_PIXELS} 画素ずらす`,
      picture: await render(page, sample, layersOf(sample, order.ids, { transform: (_u, t) => shiftedRight(t, shiftMm) })),
    });
    controls.push({
      name: "下絵を上下逆さにする",
      picture: await render(
        page,
        sample,
        layersOf(sample, order.ids, { transform: (u, t) => flippedVertically(t, opened.get(u.id)!.nativeBounds) }),
      ),
    });
    if (hasDisplay(sample)) {
      controls.push({ name: "表示の調整を付けない", picture: await render(page, sample, layersOf(sample, order.ids, { plainDisplay: true })) });
    }
    const pdfWithPage = rasterUnderlays(sample).find((underlay) => underlay.kind === "pdf" && (underlay.pdf_page ?? 0) > 0);
    if (pdfWithPage) {
      await openUnderlay(page, openInput(pdfWithPage, { id: `${pdfWithPage.id}-first-page`, pdfPage: 0 }));
      controls.push({
        name: "頁を取り違える（0 頁目を描く）",
        picture: await render(page, sample, layersOf(sample, order.ids, { substitute: new Map([[pdfWithPage.id, `${pdfWithPage.id}-first-page`]]) })),
      });
    }
    if (sample.underlays.length > 1) {
      controls.push({ name: "重ねる順を逆にする", picture: await render(page, sample, layersOf(sample, order.ids, { order: [...order.ids].reverse() })) });
    }
    const negativeControls = controls.map(({ name, picture: control }) => {
      const judgement = judge(reference, control);
      return { name, ...summary(judgement), failed: fails(judgement) };
    });

    mkdirSync(outDir, { recursive: true });
    writeFileSync(
      resolve(outDir, `${browserName}-${sample.name}.json`),
      JSON.stringify(
        {
          browser: browserName,
          sample: sample.name,
          ...summary(result),
          threshold: WEBGL_PIXEL_THRESHOLD,
          edgeFreeThreshold: EDGE_FREE_THRESHOLD,
          blockThreshold: BLOCK_THRESHOLD,
          passed: !fails(result),
          negativeControls,
          underlays: Object.fromEntries(opened),
        },
        null,
        2,
      ),
    );
    writeFileSync(resolve(outDir, `${browserName}-${sample.name}.png`), encodePng(picture));

    expect(result.rate).toBeLessThanOrEqual(WEBGL_PIXEL_THRESHOLD);
    expect(result.edgeFreeRate).toBeLessThanOrEqual(EDGE_FREE_THRESHOLD);
    expect(result.blockRate).toBeLessThanOrEqual(BLOCK_THRESHOLD);
    expect(negativeControls.filter((control) => !control.failed).map((control) => control.name)).toEqual([]);
    expect(problems).toEqual([]);
  });
}

test("テクスチャの上限を小さくして升に分けた下絵も、基準 PNG と同じ判定で合う", async ({ page, browserName }) => {
  const problems = collectPageProblems(page);
  await openPage(page);
  for (const name of ["pdf-gray-dim", "tiff-field"]) {
    const sample = samples.find((candidate) => candidate.name === name)!;
    const opened = await openSample(page, sample, SPLIT_TILE_LIMIT);
    for (const result of opened.values()) expect(result.tileCount).toBeGreaterThan(1);
    const picture = await render(page, sample, layersOf(sample, sample.order));
    const result = judge(decodePng(readFileSync(resolve(folder, sample.png))), picture);
    mkdirSync(outDir, { recursive: true });
    writeFileSync(resolve(outDir, `${browserName}-${name}-split.json`), JSON.stringify({ ...summary(result), tiles: [...opened.values()].map((o) => o.tileCount) }, null, 2));
    expect(fails(result), JSON.stringify(summary(result))).toBe(false);
  }
  expect(problems).toEqual([]);
});

test("Worker が読む画像の解像度と PDF の頁の箱が、ImageIO と CoreGraphics の値と等しい", async ({ page }) => {
  const problems = collectPageProblems(page);
  await openPage(page);
  const dpi: { read_pixels_per_millimetre: Record<string, number | null> } = JSON.parse(readFileSync(resolve(folder, "dpi.json"), "utf8"));
  for (const [file, expected] of Object.entries(dpi.read_pixels_per_millimetre)) {
    const result = await openUnderlay(page, { id: file, base64: base64Of(file), fileName: file, pdfPage: 0, pixelsPerMillimetre: null, toReference: [1, 0, 0, 1, 0, 0] });
    expect(result.filePixelsPerMillimetre, file).toBe(expected);
  }
  const boxes: { pages: { index: number; media_box_pt: Rect; rotation_angle: number }[] } = JSON.parse(readFileSync(resolve(folder, "pdf-boxes.json"), "utf8"));
  for (const box of boxes.pages) {
    const result = await openUnderlay(page, { id: `page-${box.index}`, base64: base64Of("pages.pdf"), fileName: "pages.pdf", pdfPage: box.index, pixelsPerMillimetre: null, toReference: [1, 0, 0, 1, 0, 0] });
    expect(result.mediaBoxPt, `頁 ${box.index}`).toEqual(fields(box.media_box_pt));
    expect(result.pageRotation, `頁 ${box.index}`).toBe(box.rotation_angle);
    expect(result.pageCount).toBe(boxes.pages.length);
  }
  expect(await page.evaluate(() => (window as unknown as UnderlayWindow).omstrRenderCheck.liveWorkerCount())).toBe(0);
  expect(problems).toEqual([]);
});

test("画素の上限を超える下絵は縦横の比を保って上限の中に縮め、上限までの下絵は縮めない", async ({ page }) => {
  const problems = collectPageProblems(page);
  await openPage(page);
  for (const file of ["pages.pdf", "image-a.png"]) {
    const input: OpenInput = { id: file, base64: base64Of(file), fileName: file, pdfPage: 0, pixelsPerMillimetre: null, toReference: [1, 0, 0, 1, 0, 0] };
    const whole = await openUnderlay(page, input);
    expect(whole.reduced, file).toBe(false);
    expect(whole.rasterWidth * whole.rasterHeight, file).toBe(whole.requestedPixels);
    const atLimit = await openUnderlay(page, { ...input, pixelLimit: whole.requestedPixels });
    expect([atLimit.reduced, atLimit.rasterWidth, atLimit.rasterHeight], file).toEqual([false, whole.rasterWidth, whole.rasterHeight]);
    const pixelLimit = Math.floor(whole.requestedPixels / 5);
    const shrunk = await openUnderlay(page, { ...input, pixelLimit });
    expect(shrunk.reduced, file).toBe(true);
    expect(shrunk.requestedPixels, file).toBe(whole.requestedPixels);
    expect(shrunk.rasterWidth * shrunk.rasterHeight, file).toBeLessThanOrEqual(pixelLimit);
    expect(shrunk.rasterWidth * shrunk.rasterHeight, file).toBeGreaterThan(pixelLimit * 0.98);
    expect(Math.abs(shrunk.rasterWidth / shrunk.rasterHeight - whole.rasterWidth / whole.rasterHeight), file).toBeLessThan(2 / Math.min(shrunk.rasterWidth, shrunk.rasterHeight));
    expect(shrunk.nativeBounds, file).toEqual(whole.nativeBounds);
  }
  expect(problems).toEqual([]);
});
