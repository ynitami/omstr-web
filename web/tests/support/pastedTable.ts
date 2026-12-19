import type { Point } from "./mapPage.ts";

export const DESCRIPTION_MARGIN_MM = 5;
export const TABLE_COLUMNS = 8;
export const TABLE_OUTLINE_GROWTH_PT = 3;
export const PAPER_DISTANCE_MM = 0.05;

export type Corner = "topLeft" | "topRight" | "bottomLeft" | "bottomRight";
export type PaperRectMm = { minX: number; minY: number; maxX: number; maxY: number };
export type Page = { paper: [number, number]; printArea: PaperRectMm; paperPerCanonical: number };

export function paperOfMap(page: Page, point: Point): Point {
  const midX = (page.printArea.minX + page.printArea.maxX) / 2;
  const midY = (page.printArea.minY + page.printArea.maxY) / 2;
  return { x: page.paper[0] / 2 + page.paperPerCanonical * (point.x - midX), y: page.paper[1] / 2 + page.paperPerCanonical * (point.y - midY) };
}

export function mapOfPaper(page: Page, point: Point): Point {
  const midX = (page.printArea.minX + page.printArea.maxX) / 2;
  const midY = (page.printArea.minY + page.printArea.maxY) / 2;
  return { x: (point.x - page.paper[0] / 2) / page.paperPerCanonical + midX, y: (point.y - page.paper[1] / 2) / page.paperPerCanonical + midY };
}

export function cornerTopLeftOnPaper(page: Page, corner: Corner, rows: number, cell: number): Point {
  const width = TABLE_COLUMNS * cell;
  const height = rows * cell;
  const left = corner === "topLeft" || corner === "bottomLeft";
  const top = corner === "topLeft" || corner === "topRight";
  return { x: left ? DESCRIPTION_MARGIN_MM : page.paper[0] - DESCRIPTION_MARGIN_MM - width, y: top ? page.paper[1] - DESCRIPTION_MARGIN_MM : DESCRIPTION_MARGIN_MM + height };
}

export function pastedFrameOnPaper(page: Page, topLeft: Point, rows: number, cell: number): PaperRectMm {
  const width = TABLE_COLUMNS * cell;
  const perColumn = Math.max(Math.floor((topLeft.y - DESCRIPTION_MARGIN_MM) / cell), 1);
  const columns = Math.ceil(rows / perColumn);
  const rightward = topLeft.x + width * columns <= page.paper[0] - DESCRIPTION_MARGIN_MM;
  const tallest = Math.min(rows, perColumn);
  const left = rightward ? topLeft.x : topLeft.x - width * (columns - 1);
  return { minX: left, minY: topLeft.y - cell * tallest, maxX: left + width * columns, maxY: topLeft.y };
}

export function farthestMm(a: PaperRectMm, b: PaperRectMm): number {
  return Math.max(Math.abs(a.minX - b.minX), Math.abs(a.minY - b.minY), Math.abs(a.maxX - b.maxX), Math.abs(a.maxY - b.maxY));
}

export function grown(rect: PaperRectMm, by: number): PaperRectMm {
  return { minX: rect.minX - by, minY: rect.minY - by, maxX: rect.maxX + by, maxY: rect.maxY + by };
}
