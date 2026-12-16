import { inflateSync } from "node:zlib";

export const WHITE = "#ffffff";

export function table(font: Buffer, tag: string): Buffer {
  const count = font.readUInt16BE(4);
  for (let index = 0; index < count; index += 1) {
    const at = 12 + index * 16;
    if (font.toString("latin1", at, at + 4) === tag) return font.subarray(font.readUInt32BE(at + 8), font.readUInt32BE(at + 8) + font.readUInt32BE(at + 12));
  }
  throw new Error(`${tag} がありません`);
}

export function glyphCount(font: Buffer) {
  return table(font, "maxp").readUInt16BE(4);
}

export function nearSet(web: string[], swift: string[]) {
  const channels = (hex: string) => [1, 3, 5].map((at) => Number.parseInt(hex.slice(at, at + 2), 16));
  const near = (a: string, b: string) => channels(a).every((value, index) => Math.abs(value - channels(b)[index]) <= 1);
  return web.every((colour) => swift.some((other) => near(colour, other))) && swift.every((colour) => web.some((other) => near(colour, other)));
}

export function objectAt(pdf: Buffer, number: number) {
  const start = pdf.indexOf(`\n${number} 0 obj`);
  return pdf.subarray(start, pdf.indexOf("endobj", start));
}

export function streamOf(object: Buffer) {
  const length = Number(/\/Length (\d+)/u.exec(object.toString("latin1"))![1]);
  const start = object.indexOf("stream") + "stream".length + 1;
  const raw = object.subarray(start, start + length);
  return object.toString("latin1").includes("/FlateDecode") ? inflateSync(raw) : raw;
}

export function embeddedFonts(pdf: Buffer) {
  const text = pdf.toString("latin1");
  const fonts: { baseFont: string; glyphs: number; hasToUnicode: boolean }[] = [];
  for (const match of text.matchAll(/\/FontFile2 (\d+) 0 R/gu)) {
    const descriptorStart = text.lastIndexOf(" obj", match.index);
    const descriptor = text.slice(descriptorStart, text.indexOf("endobj", match.index));
    const fontName = /\/FontName \/([A-Za-z0-9+-]+)/u.exec(descriptor)![1];
    const type0 = [...text.matchAll(new RegExp(`/BaseFont /${fontName.replace("+", "\\+")}[\\s\\S]*?endobj`, "gu"))].map((found) => found[0]);
    fonts.push({ baseFont: fontName, glyphs: glyphCount(streamOf(objectAt(pdf, Number(match[1])))), hasToUnicode: type0.some((object) => object.includes("/ToUnicode")) });
  }
  return fonts;
}

export function isNotPlain(state: string) {
  return state !== "BM=source-over";
}
