import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { POINTS_PER_MM, type TextItem } from "./coursePdf.ts";
import { repositoryRoot } from "./environment.ts";

export const TEXT_POSITION_TOLERANCE_MM = 0.05;
export const ASCII_WIDTH_TOLERANCE_MM = 0.05;
export const JAPANESE_WIDTH_SHARE = 0.15;

export const SWIFT_CAP_HEIGHT = { regular: 0.71728515625, bold: 0.7197265625 } as const;

function table(font: Buffer, tag: string): Buffer {
  const count = font.readUInt16BE(4);
  for (let index = 0; index < count; index += 1) {
    const at = 12 + index * 16;
    if (font.toString("latin1", at, at + 4) === tag) return font.subarray(font.readUInt32BE(at + 8), font.readUInt32BE(at + 8) + font.readUInt32BE(at + 12));
  }
  throw new Error(`${tag} がありません`);
}

function capHeightOf(file: string) {
  const font = readFileSync(resolve(repositoryRoot, "fonts", file));
  return table(font, "OS/2").readInt16BE(88) / table(font, "head").readUInt16BE(18);
}

export const WEB_CAP_HEIGHT = { regular: capHeightOf("Arimo-Regular.ttf"), bold: capHeightOf("Arimo-Bold.ttf") } as const;

export function isAscii(text: string) {
  return Array.from(text, (character) => character.codePointAt(0)!).every((code) => code < 0x80);
}

export function fontSizeMm(item: TextItem) {
  return Math.hypot(item.transform[2], item.transform[3]) / POINTS_PER_MM;
}

export function isBoldFont(item: TextItem) {
  return /Bold/u.test(item.font);
}

export function centredTextBaselineShiftMm(swift: TextItem, web: TextItem, bold: boolean) {
  const weight = bold ? "bold" : "regular";
  return (SWIFT_CAP_HEIGHT[weight] * fontSizeMm(swift) - WEB_CAP_HEIGHT[weight] * fontSizeMm(web)) / 2;
}

export type TextMismatch = { text: string; what: string; value: number };

export function centredTextMismatches(swift: TextItem, web: TextItem, bold: boolean): TextMismatch[] {
  const mismatches: TextMismatch[] = [];
  const centre = (item: TextItem) => (item.transform[4] + item.width / 2) / POINTS_PER_MM;
  const centreDifference = Math.abs(centre(web) - centre(swift));
  if (!(centreDifference <= TEXT_POSITION_TOLERANCE_MM)) mismatches.push({ text: web.text, what: "centre", value: centreDifference });
  const baseline = Math.abs((web.transform[5] - swift.transform[5]) / POINTS_PER_MM - centredTextBaselineShiftMm(swift, web, bold));
  if (!(baseline <= TEXT_POSITION_TOLERANCE_MM)) mismatches.push({ text: web.text, what: "baseline", value: baseline });
  mismatches.push(...widthMismatches(swift, web));
  return mismatches;
}

export function leftTextMismatches(swift: TextItem, web: TextItem): TextMismatch[] {
  const mismatches: TextMismatch[] = [];
  const x = Math.abs((web.transform[4] - swift.transform[4]) / POINTS_PER_MM);
  if (!(x <= TEXT_POSITION_TOLERANCE_MM)) mismatches.push({ text: web.text, what: "x", value: x });
  const y = Math.abs((web.transform[5] - swift.transform[5]) / POINTS_PER_MM);
  if (!(y <= TEXT_POSITION_TOLERANCE_MM)) mismatches.push({ text: web.text, what: "baseline", value: y });
  mismatches.push(...widthMismatches(swift, web));
  return mismatches;
}

function widthMismatches(swift: TextItem, web: TextItem): TextMismatch[] {
  if (isAscii(web.text)) {
    const difference = Math.abs(web.width - swift.width) / POINTS_PER_MM;
    return difference <= ASCII_WIDTH_TOLERANCE_MM ? [] : [{ text: web.text, what: "width", value: difference }];
  }
  const share = Math.abs(web.width - swift.width) / swift.width;
  return share <= JAPANESE_WIDTH_SHARE ? [] : [{ text: web.text, what: "width share", value: share }];
}
