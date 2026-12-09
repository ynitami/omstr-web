import type { Frame, Script, TableEntry, TableGlyph } from "./textCheck.ts";
import { pixelRect, type CustomText, type PixelRect, type SceneRecord, type SwiftScene } from "./canvasScenes.ts";

export type SwiftTextPiece = {
  kind: "text";
  object: string;
  anchor: [number, number];
  alignmentFactor: number;
  lineSpacing: number;
  rotationDegrees: number;
  color: [number, number, number, number];
  lines: { width: number; ascent: number; descent: number; fonts: string[] }[];
};

export type SwiftSceneWithCustom = SwiftScene & { custom?: { pieces: ({ kind: string } & Partial<SwiftTextPiece>)[] } };

const CELL_BELOW = 0.35;
const CELL_HEIGHT = 1.45;
const ASCENT_OF_SIZE = 1.1;
const DESCENT_OF_SIZE = 0.35;
const NUMBER_INDEX_BASE = 1000;

export function swiftTextPieces(swift: SwiftSceneWithCustom | null): SwiftTextPiece[] {
  return (swift?.custom?.pieces ?? []).filter((piece): piece is SwiftTextPiece => piece.kind === "text");
}

export function pictureFrame(record: SceneRecord): Frame {
  const [width, height] = record.size;
  const mmPerPixel = 1 / record.pixelsPerMm;
  const [cx, cy] = record.centre;
  return {
    region: { minX: cx - (width / 2) * mmPerPixel, maxX: cx + (width / 2) * mmPerPixel, minY: cy - (height / 2) * mmPerPixel, maxY: cy + (height / 2) * mmPerPixel },
    width,
    height,
    mmPerPixel,
  };
}

function boxGlyph(box: [number, number, number, number], anchor: [number, number]): TableGlyph {
  const [minX, minY, maxX, maxY] = box;
  const size = (maxY - minY) / CELL_HEIGHT;
  return { line: 0, x: minX - anchor[0], y: minY - anchor[1] + CELL_BELOW * size, advance: maxX - minX, size, area: (maxX - minX) * (maxY - minY) };
}

export function numberEntries(rustBoxes: number[], swift: SwiftScene | null, rgb: [number, number, number]): TableEntry[] {
  const entries: TableEntry[] = [];
  for (let at = 0; at < rustBoxes.length; at += 5) {
    const [index, minX, minY, maxX, maxY] = rustBoxes.slice(at, at + 5);
    const other = swift?.courseItems?.[index]?.boundingBox;
    if (!other) throw new Error(`番号 ${index} の Swift の箱が無い`);
    const anchor: [number, number] = [minX, minY];
    entries.push({
      index: NUMBER_INDEX_BASE + index,
      script: "latin",
      angle: 0,
      anchor,
      rgb,
      rust: [boxGlyph([minX, minY, maxX, maxY], anchor)],
      swift: [boxGlyph([other[0], other[1], other[0] + other[2], other[1] + other[3]], anchor)],
    });
  }
  return entries;
}

function lineGlyphs(lines: { width: number }[], sizes: number[], alignmentFactor: number, lineSpacing: number): TableGlyph[] {
  return lines.flatMap((line, index) =>
    line.width > 0 ? [{ line: index, x: -line.width * alignmentFactor, y: -index * lineSpacing, advance: line.width, size: sizes[index], area: line.width * sizes[index] }] : [],
  );
}

export function customEntries(rust: CustomText[], swift: SwiftTextPiece[]): TableEntry[] {
  return rust.map((text, index) => {
    const partner = swift.find((piece) => piece.object === text.object);
    if (!partner) throw new Error(`カスタムの文字 ${text.object} が Swift の正解に無い`);
    const sizes = text.lines.map((line) => line.size);
    if (!text.lines.some((line) => line.width > 0)) throw new Error(`カスタムの文字 ${text.object} に幅のある行が無い: ${JSON.stringify(text)}`);
    const script: Script = partner.lines.some((line) => line.fonts.some((font) => font.startsWith("Hiragino"))) ? "japanese" : "latin";
    return {
      index,
      script,
      angle: text.rotationDegrees,
      anchor: text.anchor,
      rgb: [Math.round(text.color[0] * 255), Math.round(text.color[1] * 255), Math.round(text.color[2] * 255)],
      rust: lineGlyphs(text.lines, sizes, text.alignmentFactor, text.lineSpacing),
      swift: lineGlyphs(partner.lines, sizes, partner.alignmentFactor, partner.lineSpacing),
    };
  });
}

function rotatedBox(anchor: [number, number], degrees: number, local: { minX: number; maxX: number; minY: number; maxY: number }): [number, number, number, number] {
  const theta = (degrees * Math.PI) / 180;
  const corners = [
    [local.minX, local.minY],
    [local.maxX, local.minY],
    [local.maxX, local.maxY],
    [local.minX, local.maxY],
  ].map(([x, y]) => [anchor[0] + x * Math.cos(theta) - y * Math.sin(theta), anchor[1] + x * Math.sin(theta) + y * Math.cos(theta)]);
  const xs = corners.map(([x]) => x);
  const ys = corners.map(([, y]) => y);
  return [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)];
}

export function customTextRects(rust: CustomText[], swift: SwiftTextPiece[], record: SceneRecord, grow: number): PixelRect[] {
  const rects: PixelRect[] = [];
  for (const text of rust) {
    const glyphs = lineGlyphs(text.lines, text.lines.map((line) => line.size), text.alignmentFactor, text.lineSpacing);
    const partner = swift.find((piece) => piece.object === text.object);
    const swiftGlyphs = partner ? lineGlyphs(partner.lines, text.lines.map((line) => line.size), partner.alignmentFactor, partner.lineSpacing) : [];
    const all = [...glyphs, ...swiftGlyphs];
    if (all.length === 0) continue;
    const local = {
      minX: Math.min(...all.map((glyph) => glyph.x)),
      maxX: Math.max(...all.map((glyph) => glyph.x + glyph.advance)),
      minY: Math.min(...all.map((glyph) => glyph.y - DESCENT_OF_SIZE * glyph.size)),
      maxY: Math.max(...all.map((glyph) => glyph.y + ASCENT_OF_SIZE * glyph.size)),
    };
    rects.push(pixelRect(rotatedBox(text.anchor, text.rotationDegrees, local), record, grow));
  }
  return rects;
}
