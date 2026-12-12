import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import type { RgbaImage } from "./png.ts";
import { repositoryRoot } from "./environment.ts";

export type Region = { minX: number; minY: number; maxX: number; maxY: number };
export type Script = "latin" | "japanese";
export type Feature = "回した物" | "揃え方 1" | "揃え方 2" | "複数行" | "縁取り" | "線の文字" | "太字" | "斜体";

export type TextMap = {
  name: string;
  ocd: string;
  reference: string;
  region: Region;
  without?: { ocd: string; reference: string };
  swift?: string;
  weightPairs?: { regular: number; bold: number }[];
};

const fixture = (path: string) => resolve(repositoryRoot, "fixtures", path);

export const TEXT_MAPS: TextMap[] = [
  {
    name: "synthetic-with-text",
    ocd: fixture("ocad/synthetic-with-text.ocd"),
    reference: fixture("ocad/synthetic-with-text.png"),
    region: { minX: -0.8, minY: -0.8, maxX: 100.8, maxY: 100.8 },
    without: { ocd: fixture("ocad/synthetic-without-text.ocd"), reference: fixture("ocad/synthetic-without-text.png") },
  },
  {
    name: "text-points",
    ocd: fixture("text/text-points.ocd"),
    reference: fixture("text/text-points.png"),
    region: { minX: -0.8, minY: -0.8, maxX: 200.8, maxY: 150.8 },
    swift: "text-points",
    weightPairs: [{ regular: 12, bold: 14 }],
  },
  {
    name: "text-lines",
    ocd: fixture("text/text-lines.ocd"),
    reference: fixture("text/text-lines.png"),
    region: { minX: -0.8, minY: -0.8, maxX: 80.8, maxY: 40.8 },
    swift: "text-lines",
  },
];

export const DPI = 200;
export const MM_PER_PIXEL = 25.4 / DPI;
export const TEXT_PIXEL_TOLERANCE = 16;
export const TEXT_RATE_THRESHOLDS = { latin: 0.3 };
export const TEXT_SHIFT_PIXELS = 3;
export const DILATE_PIXELS = 3;
export const BOX_EM: Record<Script | "cornerBrackets", { across: number; along: number }> = {
  latin: { along: 0.25, across: 0.06 },
  japanese: { along: 0.25, across: 0.06 },
  cornerBrackets: { along: 0.25, across: 0.23 },
};
export const EDGE_QUANTUM_PIXELS = 1;
export const CENTROID_PIXELS = 2;
export const CONTROL_EXTRA_PIXELS = 3;
export const REGION_MARGIN_PIXELS = 4;
export const INK_RATIO: Record<Script | "framing", { min: number; max: number }> = {
  latin: { min: 0.75, max: 1.1 },
  japanese: { min: 0.75, max: 1.1 },
  framing: { min: 0.9, max: 1.3 },
};

export function inkRatioBounds(object: TextObject, color: number) {
  const framingOnly = object.rust.filter((glyph) => glyph.color === color).every((glyph) => glyph.outline > 0);
  return INK_RATIO[framingOnly ? "framing" : object.script];
}

export const GLYPH_INK_RATIO = { min: 0.5, max: 2 };
export const GLYPH_SEARCH_PIXELS = 8;

export type Excluded = { map: string; object: number; comparison: string; reason: string };
export const EXCLUDED: Excluded[] = [];

export function pixelSize(region: Region) {
  return {
    width: Math.round(((region.maxX - region.minX) * DPI) / 25.4),
    height: Math.round(((region.maxY - region.minY) * DPI) / 25.4),
  };
}

type Glyph = {
  object: number;
  run: number;
  line: number;
  utf16: number;
  script: Script;
  x: number;
  y: number;
  advance: number;
  size: number;
  angle: number;
  anchor: [number, number];
  area: number;
  outline: number;
  color: number;
  rgb: [number, number, number];
};

type SwiftGlyph = { line: number; utf16: number; script: Script; x: number; y: number; advance: number; size: number; outline: number; blank: boolean };

export type TextObject = {
  index: number;
  script: Script;
  features: Feature[];
  size: number;
  angle: number;
  anchor: [number, number];
  rust: Glyph[];
  swift: SwiftGlyph[];
  palette: { color: number; rgb: [number, number, number] }[];
  cornerBrackets: boolean;
  mmPerPixel: number;
};

export function parseGlyphs(stride: number, fields: number[]): Glyph[] {
  const glyphs: Glyph[] = [];
  for (let i = 0; i < fields.length; i += stride) {
    const f = fields.slice(i, i + stride);
    glyphs.push({
      object: f[0],
      run: f[1],
      line: f[2],
      utf16: f[3],
      script: f[4] === 1 ? "japanese" : "latin",
      x: f[5],
      y: f[6],
      advance: f[7],
      size: f[8],
      angle: f[9],
      anchor: [f[10], f[11]],
      area: f[12],
      outline: f[13],
      color: f[14],
      rgb: [Math.round(f[15] * 255), Math.round(f[16] * 255), Math.round(f[17] * 255)],
    });
  }
  return glyphs;
}

type SwiftPlacedGlyph = { stringIndex: number; position: [number, number]; advance: [number, number] };
type SwiftFontRun = { font: string; glyphs: SwiftPlacedGlyph[] };
type SwiftLine = { width: number; runs: SwiftFontRun[] };
type SwiftRun = { origin: [number, number]; horizontalAlignment: number; lineSpacing: number; sizeMm: number; outlineWidth: number; lines: SwiftLine[] };
type SwiftTextObject = { index: number; text: string; runs: SwiftRun[]; textSymbol: { weight: number; italic: boolean } };
type SwiftTextMap = { name: string; objects: SwiftTextObject[] };

function swiftMap(name: string): SwiftTextMap {
  const runs = JSON.parse(readFileSync(fixture("text/runs.json"), "utf8")) as { maps: SwiftTextMap[] };
  const map = runs.maps.find((candidate) => candidate.name === name);
  if (!map) throw new Error(`runs.json に ${name} が無い`);
  return map;
}

function alignmentFactor(alignment: number) {
  return alignment === 1 ? 0.5 : alignment === 2 ? 1 : 0;
}

function swiftGlyphs(object: SwiftTextObject): SwiftGlyph[] {
  const glyphs: SwiftGlyph[] = [];
  const lineTexts = object.text.split(/\r\n|\r|\n/);
  object.runs.forEach((run) => {
    run.lines.forEach((line, lineIndex) => {
      const start = run.origin[0] - line.width * alignmentFactor(run.horizontalAlignment);
      const y = run.origin[1] - lineIndex * run.lineSpacing;
      for (const fontRun of line.runs) {
        const script: Script = fontRun.font.startsWith("Hiragino") ? "japanese" : "latin";
        for (const glyph of fontRun.glyphs) {
          const blank = /\s/.test(lineTexts[lineIndex]?.[glyph.stringIndex] ?? "");
          glyphs.push({ line: lineIndex, utf16: glyph.stringIndex, script, x: start + glyph.position[0], y: y + glyph.position[1], advance: glyph.advance[0], size: run.sizeMm, outline: run.outlineWidth, blank });
        }
      }
    });
  });
  return glyphs;
}

export function textObjects(map: TextMap, glyphs: Glyph[]): TextObject[] {
  const swift = map.swift ? swiftMap(map.swift) : null;
  const byObject = new Map<number, Glyph[]>();
  for (const glyph of glyphs) byObject.set(glyph.object, [...(byObject.get(glyph.object) ?? []), glyph]);
  const objects: TextObject[] = [];
  for (const [index, rust] of [...byObject.entries()].sort((a, b) => a[0] - b[0])) {
    if (rust.every((glyph) => glyph.area === 0)) continue;
    const swiftObject = swift ? swift.objects.find((candidate) => candidate.index === index) : undefined;
    if (swift && !swiftObject) throw new Error(`${map.name} の物 ${index} が runs.json に無い`);
    const features: Feature[] = [];
    const angle = rust[0].angle;
    if (angle !== 0) features.push("回した物");
    if (rust.some((glyph) => glyph.line > 0)) features.push("複数行");
    if (rust.some((glyph) => glyph.outline > 0)) features.push("縁取り");
    if (map.name === "text-lines") features.push("線の文字");
    if (swiftObject) {
      const alignment = swiftObject.runs[0].horizontalAlignment;
      if (alignment === 1) features.push("揃え方 1");
      if (alignment === 2) features.push("揃え方 2");
      if (swiftObject.textSymbol.weight >= 500) features.push("太字");
      if (swiftObject.textSymbol.italic) features.push("斜体");
    }
    objects.push({
      index,
      script: rust.some((glyph) => glyph.script === "japanese") ? "japanese" : "latin",
      features,
      size: Math.max(...rust.map((glyph) => glyph.size)),
      angle,
      anchor: rust[0].anchor,
      rust,
      swift: swiftObject ? swiftGlyphs(swiftObject) : [],
      cornerBrackets: /[「」]/.test(swiftObject?.text ?? ""),
      palette: [...new Map(rust.map((glyph) => [glyph.color, glyph.rgb] as const)).entries()].map(([color, rgb]) => ({ color, rgb })),
      mmPerPixel: MM_PER_PIXEL,
    });
  }
  return objects;
}

export type Frame = { region: Region; width: number; height: number; mmPerPixel: number };

export function frameOf(map: TextMap): Frame {
  return { region: map.region, ...pixelSize(map.region), mmPerPixel: MM_PER_PIXEL };
}

export type TableGlyph = { line: number; x: number; y: number; advance: number; size: number; area: number };
export type TableEntry = { index: number; script: Script; angle: number; anchor: [number, number]; rgb: [number, number, number]; rust: TableGlyph[]; swift: TableGlyph[] };

export function tableObjects(entries: TableEntry[], mmPerPixel: number): TextObject[] {
  return entries.map((entry) => ({
    index: entry.index,
    script: entry.script,
    features: [],
    size: Math.max(...entry.rust.map((glyph) => glyph.size)),
    angle: entry.angle,
    anchor: entry.anchor,
    rust: entry.rust.map((glyph) => ({ ...glyph, object: entry.index, run: 0, utf16: 0, script: entry.script, angle: entry.angle, anchor: entry.anchor, outline: 0, color: 0, rgb: entry.rgb })),
    swift: entry.swift.map((glyph) => ({ ...glyph, utf16: 0, script: entry.script, outline: 0, blank: false })),
    palette: [{ color: 0, rgb: entry.rgb }],
    cornerBrackets: false,
    mmPerPixel,
  }));
}

function pixelCentre(frame: Frame, px: number, py: number): [number, number] {
  return [frame.region.minX + (px + 0.5) * frame.mmPerPixel, frame.region.maxY - (py + 0.5) * frame.mmPerPixel];
}

function toLocal(object: TextObject, x: number, y: number): [number, number] {
  const theta = (object.angle * Math.PI) / 180;
  const dx = x - object.anchor[0];
  const dy = y - object.anchor[1];
  return [dx * Math.cos(theta) + dy * Math.sin(theta), -dx * Math.sin(theta) + dy * Math.cos(theta)];
}

function toMap(object: TextObject, lx: number, ly: number): [number, number] {
  const theta = (object.angle * Math.PI) / 180;
  return [object.anchor[0] + lx * Math.cos(theta) - ly * Math.sin(theta), object.anchor[1] + lx * Math.sin(theta) + ly * Math.cos(theta)];
}

type Rect = { minX: number; maxX: number; minY: number; maxY: number };

function cell(glyph: { x: number; y: number; advance: number; size: number }, outline = 0): Rect {
  const pad = outline / 2;
  return { minX: glyph.x - pad, maxX: glyph.x + glyph.advance + pad, minY: glyph.y - 0.35 * glyph.size - pad, maxY: glyph.y + 1.1 * glyph.size + pad };
}

function union(rects: Rect[]): Rect {
  return rects.reduce((a, b) => ({ minX: Math.min(a.minX, b.minX), maxX: Math.max(a.maxX, b.maxX), minY: Math.min(a.minY, b.minY), maxY: Math.max(a.maxY, b.maxY) }));
}

function grow(rect: Rect, by: number): Rect {
  return { minX: rect.minX - by, maxX: rect.maxX + by, minY: rect.minY - by, maxY: rect.maxY + by };
}

function inside(rect: Rect, x: number, y: number) {
  return x >= rect.minX && x <= rect.maxX && y >= rect.minY && y <= rect.maxY;
}

export function tolerances(object: TextObject) {
  const em = BOX_EM[object.cornerBrackets ? "cornerBrackets" : object.script];
  const quantum = EDGE_QUANTUM_PIXELS * object.mmPerPixel;
  return { along: em.along * object.size + quantum, across: em.across * object.size + quantum, centroid: CENTROID_PIXELS * object.mmPerPixel };
}

function objectRect(object: TextObject): Rect {
  const cells = [...object.rust.map((glyph) => cell(glyph, glyph.outline)), ...object.swift.map((glyph) => cell(glyph, glyph.outline))];
  const t = tolerances(object);
  return grow(union(cells), Math.max(t.along, t.across) + (CONTROL_EXTRA_PIXELS + REGION_MARGIN_PIXELS) * object.mmPerPixel);
}

export type ObjectPixels = { object: TextObject; rect: Rect; cells: Rect[]; pixels: number[]; local: Float64Array; japanese: Uint8Array; owned: Uint8Array };

export function objectPixels(frame: Frame, object: TextObject): ObjectPixels {
  const rect = objectRect(object);
  const corners = [
    toMap(object, rect.minX, rect.minY),
    toMap(object, rect.maxX, rect.minY),
    toMap(object, rect.maxX, rect.maxY),
    toMap(object, rect.minX, rect.maxY),
  ];
  const xs = corners.map(([x]) => (x - frame.region.minX) / frame.mmPerPixel);
  const ys = corners.map(([, y]) => (frame.region.maxY - y) / frame.mmPerPixel);
  const japaneseCells = [
    ...object.rust.filter((glyph) => glyph.script === "japanese").map((glyph) => cell(glyph, glyph.outline)),
    ...object.swift.filter((glyph) => glyph.script === "japanese").map((glyph) => cell(glyph)),
  ].map((r) => grow(r, DILATE_PIXELS * frame.mmPerPixel));
  const pixels: number[] = [];
  const local: number[] = [];
  const japanese: number[] = [];
  for (let py = Math.max(0, Math.floor(Math.min(...ys))); py <= Math.min(frame.height - 1, Math.ceil(Math.max(...ys))); py++) {
    for (let px = Math.max(0, Math.floor(Math.min(...xs))); px <= Math.min(frame.width - 1, Math.ceil(Math.max(...xs))); px++) {
      const [x, y] = pixelCentre(frame, px, py);
      const [lx, ly] = toLocal(object, x, y);
      if (!inside(rect, lx, ly)) continue;
      pixels.push(py * frame.width + px);
      local.push(lx, ly);
      japanese.push(japaneseCells.some((r) => inside(r, lx, ly)) ? 1 : 0);
    }
  }
  const cells = [...object.rust.map((glyph) => cell(glyph, glyph.outline)), ...object.swift.map((glyph) => cell(glyph, glyph.outline))];
  return { object, rect, cells, pixels, local: Float64Array.from(local), japanese: Uint8Array.from(japanese), owned: new Uint8Array(pixels.length).fill(1) };
}

function distanceToCells(cells: Rect[], lx: number, ly: number) {
  return Math.min(...cells.map((r) => Math.hypot(Math.max(r.minX - lx, 0, lx - r.maxX), Math.max(r.minY - ly, 0, ly - r.maxY))));
}

export function withOwners(objects: ObjectPixels[]): ObjectPixels[] {
  const nearest = new Map<number, { object: number; distance: number }>();
  const distances = objects.map((o) =>
    o.pixels.map((pixel, k) => {
      const distance = distanceToCells(o.cells, o.local[2 * k], o.local[2 * k + 1]);
      const best = nearest.get(pixel);
      if (!best || distance < best.distance) nearest.set(pixel, { object: o.object.index, distance });
      return distance;
    }),
  );
  return objects.map((o, i) => ({ ...o, owned: Uint8Array.from(o.pixels, (pixel, k) => (nearest.get(pixel)!.distance >= distances[i][k] ? 1 : 0)) }));
}

export function differs(a: Uint8Array, b: Uint8Array, offset: number) {
  for (let channel = 0; channel < 3; channel++) if (Math.abs(a[offset + channel] - b[offset + channel]) > TEXT_PIXEL_TOLERANCE) return true;
  return false;
}

export function inkMask(picture: RgbaImage, background: RgbaImage | null): Uint8Array {
  const mask = new Uint8Array(picture.width * picture.height);
  for (let index = 0; index < mask.length; index++) {
    const offset = index * 4;
    if (background) {
      mask[index] = differs(picture.data, background.data, offset) ? 1 : 0;
    } else {
      mask[index] = [0, 1, 2].some((channel) => 255 - picture.data[offset + channel] > TEXT_PIXEL_TOLERANCE) ? 1 : 0;
    }
  }
  return mask;
}

export function dilate(mask: Uint8Array, width: number, height: number, by: number): Uint8Array {
  const horizontal = new Uint8Array(mask.length);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      if (!mask[y * width + x]) continue;
      for (let dx = Math.max(0, x - by); dx <= Math.min(width - 1, x + by); dx++) horizontal[y * width + dx] = 1;
    }
  }
  const out = new Uint8Array(mask.length);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      if (!horizontal[y * width + x]) continue;
      for (let dy = Math.max(0, y - by); dy <= Math.min(height - 1, y + by); dy++) out[dy * width + x] = 1;
    }
  }
  return out;
}

export type AreaRates = { latin: number; japanese: number; latinPixels: number; japanesePixels: number; outside: number };

export function areaRates(reference: RgbaImage, picture: RgbaImage, referenceInk: Uint8Array, pictureInk: Uint8Array, objects: ObjectPixels[]): AreaRates & { area: Uint8Array } {
  const { width, height } = reference;
  const union = new Uint8Array(referenceInk.length);
  for (let i = 0; i < union.length; i++) union[i] = referenceInk[i] | pictureInk[i];
  const area = dilate(union, width, height, DILATE_PIXELS);
  const japaneseArea = new Uint8Array(area.length);
  for (const o of objects) o.pixels.forEach((pixel, k) => (japaneseArea[pixel] |= o.japanese[k]));
  const counts = { latin: 0, latinDiff: 0, japanese: 0, japaneseDiff: 0, outside: 0, outsideDiff: 0 };
  for (let index = 0; index < area.length; index++) {
    const different = differs(reference.data, picture.data, index * 4);
    if (!area[index]) {
      counts.outside++;
      if (different) counts.outsideDiff++;
    } else if (japaneseArea[index]) {
      counts.japanese++;
      if (different) counts.japaneseDiff++;
    } else {
      counts.latin++;
      if (different) counts.latinDiff++;
    }
  }
  return {
    latin: counts.latinDiff / Math.max(1, counts.latin),
    japanese: counts.japaneseDiff / Math.max(1, counts.japanese),
    latinPixels: counts.latin,
    japanesePixels: counts.japanese,
    outside: counts.outsideDiff / Math.max(1, counts.outside),
    area,
  };
}

export type InkPoints = { xs: number[]; ys: number[]; gx: number[]; gy: number[]; ws: number[]; colors: number[]; touchesEdge: boolean; byColor: Record<number, number> };

export const NO_INK: InkPoints = { xs: [], ys: [], gx: [], gy: [], ws: [], colors: [], touchesEdge: false, byColor: {} };

function localToPixels(object: TextObject, [lx, ly]: [number, number]): [number, number] {
  const [mx, my] = toMap(object, lx, ly);
  const [ox, oy] = object.anchor;
  return [(mx - ox) / object.mmPerPixel, -(my - oy) / object.mmPerPixel];
}

function pixelsToLocal(object: TextObject, [dx, dy]: [number, number]): [number, number] {
  const [x, y] = toLocal(object, object.anchor[0] + dx * object.mmPerPixel, object.anchor[1] - dy * object.mmPerPixel);
  return [x, y];
}

function coverage(picture: RgbaImage, background: RgbaImage | null, offset: number, rgb: [number, number, number]) {
  const base = [0, 1, 2].map((channel) => (background ? background.data[offset + channel] : 255));
  const towards = [0, 1, 2].map((channel) => rgb[channel] - base[channel]);
  const length = towards.reduce((sum, v) => sum + v * v, 0);
  if (length === 0) return { amount: 0, miss: Infinity };
  const moved = [0, 1, 2].map((channel) => picture.data[offset + channel] - base[channel]);
  const amount = Math.min(1, Math.max(0, moved.reduce((sum, v, channel) => sum + v * towards[channel], 0) / length));
  const miss = moved.reduce((sum, v, channel) => sum + (v - amount * towards[channel]) ** 2, 0);
  return { amount, miss };
}

export function inkPoints(o: ObjectPixels, ink: Uint8Array, picture: RgbaImage, background: RgbaImage | null, shift: [number, number] = [0, 0]): InkPoints {
  const xs: number[] = [];
  const ys: number[] = [];
  const ws: number[] = [];
  const gx: number[] = [];
  const gy: number[] = [];
  const colors: number[] = [];
  const byColor: Record<number, number> = {};
  let touchesEdge = false;
  const edge = 1.5 * o.object.mmPerPixel;
  const [sx, sy] = localToPixels(o.object, shift);
  o.pixels.forEach((pixel, k) => {
    if (!ink[pixel] || !o.owned[k]) return;
    const lx = o.local[2 * k] + shift[0];
    const ly = o.local[2 * k + 1] + shift[1];
    if (lx - o.rect.minX < edge || o.rect.maxX - lx < edge || ly - o.rect.minY < edge || o.rect.maxY - ly < edge) touchesEdge = true;
    const offset = pixel * 4;
    const best = o.object.palette
      .map(({ color, rgb }) => ({ color, ...coverage(picture, background, offset, rgb) }))
      .reduce((a, b) => (b.miss < a.miss ? b : a));
    xs.push(lx);
    ys.push(ly);
    gx.push((pixel % picture.width) + sx);
    gy.push(Math.floor(pixel / picture.width) + sy);
    ws.push(best.amount);
    colors.push(best.color);
    byColor[best.color] = (byColor[best.color] ?? 0) + best.amount;
  });
  return { xs, ys, gx, gy, ws, colors, touchesEdge, byColor };
}

export type InkShape = { count: number; left: number; right: number; bottom: number; top: number; cx: number; cy: number };

export function shapeOf(points: InkPoints): InkShape {
  const n = points.xs.length;
  if (n === 0) return { count: 0, left: NaN, right: NaN, bottom: NaN, top: NaN, cx: NaN, cy: NaN };
  let [left, right, bottom, top, sx, sy, sw] = [Infinity, -Infinity, Infinity, -Infinity, 0, 0, 0];
  for (let i = 0; i < n; i++) {
    left = Math.min(left, points.xs[i]);
    right = Math.max(right, points.xs[i]);
    bottom = Math.min(bottom, points.ys[i]);
    top = Math.max(top, points.ys[i]);
    sx += points.xs[i] * points.ws[i];
    sy += points.ys[i] * points.ws[i];
    sw += points.ws[i];
  }
  return { count: n, left, right, bottom, top, cx: sx / sw, cy: sy / sw };
}

export type Expected = { left: number; right: number; cx: number };

type GlyphCell = { key: string; x: number; y: number; advance: number; size: number };

const glyphKey = (glyph: { line: number; utf16: number }) => `${glyph.line}/${glyph.utf16}`;

type CellGlyph = { line: number; utf16: number; x: number; y: number; advance: number; size: number; outline: number; blank?: boolean; area?: number };

function cellsOf(glyphs: CellGlyph[]): GlyphCell[] {
  return glyphs
    .filter((glyph) => glyph.outline === 0 && !glyph.blank && glyph.area !== 0)
    .map((glyph) => ({ key: glyphKey(glyph), x: glyph.x, y: glyph.y, advance: glyph.advance, size: glyph.size }));
}

function swiftCellsOf(object: TextObject) {
  return object.swift.length > 0 ? cellsOf(object.swift) : cellsOf(object.rust);
}

function nearestCell(cells: GlyphCell[], lx: number, ly: number) {
  let owner = cells[0];
  let best = Infinity;
  for (const c of cells) {
    const distance = Math.hypot(Math.max(c.x - lx, 0, lx - c.x - c.advance), Math.max(c.y - 0.35 * c.size - ly, 0, ly - c.y - 1.1 * c.size)) * 1e3 + Math.abs(lx - c.x - c.advance / 2);
    if (distance < best) {
      best = distance;
      owner = c;
    }
  }
  return owner;
}

function inkByGlyph(points: InkPoints, cells: GlyphCell[]) {
  const amounts = new Map<string, number>(cells.map((c) => [c.key, 0]));
  for (let i = 0; i < points.xs.length; i++) {
    const key = nearestCell(cells, points.xs[i], points.ys[i]).key;
    amounts.set(key, amounts.get(key)! + points.ws[i]);
  }
  return amounts;
}

export function withoutGlyph(object: TextObject, points: InkPoints, key: string): InkPoints {
  const cells = cellsOf(object.rust);
  const keep = points.xs.map((x, i) => nearestCell(cells, x, points.ys[i]).key !== key);
  const pick = <T,>(values: T[]) => values.filter((_, i) => keep[i]);
  const colors = pick(points.colors);
  const ws = pick(points.ws);
  const byColor: Record<number, number> = {};
  colors.forEach((color, i) => (byColor[color] = (byColor[color] ?? 0) + ws[i]));
  return { xs: pick(points.xs), ys: pick(points.ys), gx: pick(points.gx), gy: pick(points.gy), ws, colors, touchesEdge: points.touchesEdge, byColor };
}

export function inkedGlyphs(object: TextObject, swiftPoints: InkPoints) {
  return [...inkByGlyph(swiftPoints, swiftCellsOf(object)).entries()].filter(([, amount]) => amount > 0).map(([key]) => key);
}

const GRID_SPAN = 1 << 15;

function grid(points: InkPoints, select: (i: number) => boolean = () => true, shift: [number, number] = [0, 0]) {
  const cells = new Map<number, number>();
  for (let i = 0; i < points.xs.length; i++) {
    if (!select(i)) continue;
    const index = (Math.round(points.gx[i] + shift[0]) + GRID_SPAN / 2) * GRID_SPAN + Math.round(points.gy[i] + shift[1]) + GRID_SPAN / 2;
    cells.set(index, (cells.get(index) ?? 0) + points.ws[i]);
  }
  return cells;
}

function peak(scores: number[]) {
  const best = scores.indexOf(Math.max(...scores));
  if (best <= 0 || best >= scores.length - 1) return best;
  const [a, b, c] = [scores[best - 1], scores[best], scores[best + 1]];
  const curve = a - 2 * b + c;
  return curve < 0 ? best + (a - c) / (2 * curve) : best;
}

function glyphOffset(swift: Map<number, number>, rust: Map<number, number>) {
  const reach = GLYPH_SEARCH_PIXELS;
  if (swift.size === 0) return null;
  const size = 2 * reach + 1;
  const scores = new Float64Array(size * size);
  for (let dx = -reach; dx <= reach; dx++) {
    for (let dy = -reach; dy <= reach; dy++) {
      let score = 0;
      let energy = 0;
      for (const [index, w] of swift) {
        const r = rust.get(index + dx * GRID_SPAN + dy) ?? 0;
        score += w * r;
        energy += r * r;
      }
      scores[(dx + reach) * size + dy + reach] = energy > 0 ? score / Math.sqrt(energy) : 0;
    }
  }
  const top = Math.max(...scores);
  if (!(top > 0)) return { x: NaN, y: NaN };
  const best = scores.indexOf(top);
  const [bx, by] = [Math.floor(best / size), best % size];
  const x = peak(Array.from({ length: size }, (_, i) => scores[i * size + by]));
  const y = peak(Array.from({ length: size }, (_, i) => scores[bx * size + i]));
  return { x: x - reach, y: y - reach };
}

export function glyphMeasures(object: TextObject, swiftPoints: InkPoints, rustPoints: InkPoints) {
  const swiftCells = swiftCellsOf(object);
  const rustCells = cellsOf(object.rust);
  const rustAt = new Map(rustCells.map((c) => [c.key, c]));
  const swiftInk = inkByGlyph(swiftPoints, swiftCells);
  const rustInk = inkByGlyph(rustPoints, rustCells);
  const inked = swiftCells.filter((c) => swiftInk.get(c.key)! > 0);
  const ratios = inked.map((c) => ({ key: c.key, ratio: (rustInk.get(c.key) ?? 0) / swiftInk.get(c.key)! }));
  const lowest = ratios.reduce((a, b) => (b.ratio < a.ratio ? b : a), { key: "", ratio: Infinity });
  const highest = ratios.reduce((a, b) => (b.ratio > a.ratio ? b : a), { key: "", ratio: -Infinity });
  const swiftOwners = swiftPoints.xs.map((x, i) => nearestCell(swiftCells, x, swiftPoints.ys[i]).key);
  const rustGrids = new Map(
    inked.map((c) => {
      const partner = rustAt.get(c.key);
      const expected = partner ? c.x - partner.x : 0;
      const [ex, ey] = localToPixels(object, [expected, 0]);
      return [c.key, grid(rustPoints, () => true, [ex, ey])] as const;
    }),
  );
  const scriptOf = new Map(object.rust.map((glyph) => [glyphKey(glyph), glyph.script]));
  const offsets = inked.map((c) => {
    const partner = rustAt.get(c.key);
    const expected = partner ? c.x - partner.x : 0;
    const swiftGlyph = grid(swiftPoints, (i) => swiftOwners[i] === c.key);
    const found = glyphOffset(swiftGlyph, rustGrids.get(c.key) ?? grid(NO_INK));
    const [x, y] = found ? pixelsToLocal(object, [found.x, found.y]) : [NaN, NaN];
    return { key: c.key, script: scriptOf.get(c.key) ?? object.script, expected, x, y };
  });
  const byScript = (["latin", "japanese"] as const)
    .map((script) => {
      const own = offsets.filter((o) => o.script === script);
      const median = (f: (o: (typeof own)[number]) => number) => {
        const values = own.map(f).sort((a, b) => a - b);
        if (values.some(Number.isNaN)) return NaN;
        const middle = values.length >> 1;
        return values.length % 2 ? values[middle] : (values[middle - 1] + values[middle]) / 2;
      };
      return { script, glyphs: own.length, x: median((o) => o.x), y: median((o) => o.y) };
    })
    .filter((s) => s.glyphs > 0);
  const largest = (f: (s: (typeof byScript)[number]) => number) => byScript.map(f).reduce((a, b) => (!(Math.abs(b) <= Math.abs(a)) ? b : a), 0);
  return {
    expected: offsets.length > 0 ? offsets.reduce((sum, o) => sum + o.expected, 0) / offsets.length : 0,
    cx: -largest((s) => s.x),
    cy: -largest((s) => s.y),
    byScript,
    offsets,
    glyphs: inked.length,
    lowest,
    highest,
  };
}

export function expectedDifferences(object: TextObject): Expected {
  if (object.swift.length === 0) return { left: 0, right: 0, cx: 0 };
  const key = glyphKey;
  const swift = new Map(object.swift.filter((glyph) => glyph.outline === 0).map((glyph) => [key(glyph), glyph]));
  const shifts = object.rust
    .filter((glyph) => glyph.outline === 0 && glyph.area > 0)
    .map((glyph) => {
      const partner = swift.get(key(glyph));
      if (!partner) throw new Error(`物 ${object.index} の字 ${key(glyph)} が Swift の正解に無い`);
      return { glyph, shift: partner.x - glyph.x };
    });
  const leftmost = shifts.reduce((a, b) => (b.glyph.x < a.glyph.x ? b : a));
  const rightmost = shifts.reduce((a, b) => (b.glyph.x + b.glyph.advance > a.glyph.x + a.glyph.advance ? b : a));
  const weight = shifts.reduce((sum, s) => sum + s.glyph.area, 0);
  return { left: leftmost.shift, right: rightmost.shift, cx: shifts.reduce((sum, s) => sum + s.shift * s.glyph.area, 0) / weight };
}

export type Comparison = "左右の辺" | "上下の辺" | "重心" | "字ごとの墨";

export type ObjectJudgement = {
  object: number;
  script: Script;
  features: Feature[];
  swift: InkShape;
  rust: InkShape;
  expected: Expected;
  residual: { left: number; right: number; bottom: number; top: number; cx: number; cy: number };
  tolerance: { along: number; across: number; centroid: number };
  inkRatio: Record<number, number>;
  byScript: { script: Script; glyphs: number; x: number; y: number }[];
  glyphOffsets: { key: string; script: Script; expected: number; x: number; y: number }[];
  glyphInk: { glyphs: number; lowest: { key: string; ratio: number }; highest: { key: string; ratio: number } } | null;
  ink: { swift: Record<number, number>; rust: Record<number, number> };
  touchesEdge: boolean;
  failed: Comparison[];
  inkFailed: boolean;
};

export function judgeObject(object: TextObject, swiftPoints: InkPoints, rustPoints: InkPoints): ObjectJudgement {
  const swift = shapeOf(swiftPoints);
  const rust = shapeOf(rustPoints);
  const expected = expectedDifferences(object);
  const t = tolerances(object);
  const empty = swift.count === 0 || rust.count === 0;
  const byGlyph = empty ? null : glyphMeasures(object, swiftPoints, rustPoints);
  if (byGlyph) expected.cx = byGlyph.expected;
  const residual = {
    left: swift.left - rust.left - expected.left,
    right: swift.right - rust.right - expected.right,
    bottom: swift.bottom - rust.bottom,
    top: swift.top - rust.top,
    cx: byGlyph ? byGlyph.cx : NaN,
    cy: byGlyph ? byGlyph.cy : NaN,
  };
  const failed: Comparison[] = [];
  const edge = swiftPoints.touchesEdge || rustPoints.touchesEdge;
  const over = (value: number, limit: number) => !(Math.abs(value) <= limit);
  if (empty || edge || over(residual.left, t.along) || over(residual.right, t.along)) failed.push("左右の辺");
  if (empty || edge || over(residual.bottom, t.across) || over(residual.top, t.across)) failed.push("上下の辺");
  if (empty || edge || over(residual.cx, t.centroid) || over(residual.cy, t.centroid)) failed.push("重心");
  const glyphInk = byGlyph ? { glyphs: byGlyph.glyphs, lowest: byGlyph.lowest, highest: byGlyph.highest } : null;
  if (!glyphInk || !(glyphInk.lowest.ratio >= GLYPH_INK_RATIO.min && glyphInk.highest.ratio <= GLYPH_INK_RATIO.max)) failed.push("字ごとの墨");
  const inkRatio: Record<number, number> = {};
  let inkFailed = empty;
  for (const { color } of object.palette) {
    const ratio = (rustPoints.byColor[color] ?? 0) / (swiftPoints.byColor[color] ?? 0);
    const bounds = inkRatioBounds(object, color);
    inkRatio[color] = ratio;
    if (!(ratio >= bounds.min && ratio <= bounds.max)) inkFailed = true;
  }
  return { object: object.index, script: object.script, features: object.features, swift, rust, expected, residual, tolerance: t, inkRatio, byScript: byGlyph?.byScript ?? [], glyphOffsets: byGlyph?.offsets ?? [], glyphInk, ink: { swift: swiftPoints.byColor, rust: rustPoints.byColor }, touchesEdge: edge, failed, inkFailed };
}

export function controlShifts(object: TextObject): { comparison: Comparison; shift: [number, number]; pixels: number }[] {
  const t = tolerances(object);
  const extra = CONTROL_EXTRA_PIXELS * object.mmPerPixel;
  const along = t.along + extra;
  const across = t.across + extra;
  const centroid = t.centroid + extra;
  return [
    { comparison: "左右の辺", shift: [along, 0], pixels: along / object.mmPerPixel },
    { comparison: "左右の辺", shift: [-along, 0], pixels: along / object.mmPerPixel },
    { comparison: "上下の辺", shift: [0, across], pixels: across / object.mmPerPixel },
    { comparison: "上下の辺", shift: [0, -across], pixels: across / object.mmPerPixel },
    { comparison: "重心", shift: [centroid, 0], pixels: centroid / object.mmPerPixel },
    { comparison: "重心", shift: [0, -centroid], pixels: centroid / object.mmPerPixel },
  ];
}

export function isExcluded(map: string, object: number, comparison: string) {
  return EXCLUDED.some((e) => e.map === map && e.object === object && (e.comparison === comparison || e.comparison === "全部"));
}
