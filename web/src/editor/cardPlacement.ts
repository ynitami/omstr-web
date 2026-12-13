import type { ScreenPoint } from "../canvas/coordinates";

export const CARD_GAP = 28;
export const CARD_SAMPLE_STEPS = 8;

export type Rect = { x: number; y: number; width: number; height: number };
export type Size = { width: number; height: number };
export type Offset = { x: number; y: number };

export type CardSurroundings = {
  size: Size;
  visible: Rect;
  keptVisible: ScreenPoint[];
  keptVisibleFirst: ScreenPoint[];
};

export function sampled(points: ScreenPoint[]): ScreenPoint[] {
  const between = points.slice(1).flatMap((next, index) => samples(points[index], next));
  return [...points, ...between];
}

export function samples(a: ScreenPoint, b: ScreenPoint): ScreenPoint[] {
  return Array.from({ length: CARD_SAMPLE_STEPS - 1 }, (_, index) => {
    const t = (index + 1) / CARD_SAMPLE_STEPS;
    return { x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t };
  });
}

function placements(xs: number[], ys: number[], size: Size): Rect[] {
  return ys.flatMap((y) => xs.map((x) => ({ x, y, width: size.width, height: size.height })));
}

export function bounds(points: ScreenPoint[]): Rect | null {
  if (points.length === 0) return null;
  const xs = points.map((point) => point.x);
  const ys = points.map((point) => point.y);
  const minX = Math.min(...xs);
  const minY = Math.min(...ys);
  return { x: minX, y: minY, width: Math.max(...xs) - minX, height: Math.max(...ys) - minY };
}

export function cardPlacements(point: ScreenPoint, around: CardSurroundings): Rect[] {
  const { size } = around;
  const ys = [point.y - size.height / 2, point.y + CARD_GAP / 2, point.y - CARD_GAP / 2 - size.height];
  const besidePoint = placements([point.x + CARD_GAP, point.x - CARD_GAP - size.width], ys, size);
  const box = around.keptVisibleFirst.length > 0 ? bounds(around.keptVisible) : null;
  if (!box) return besidePoint;
  const besideBox = placements([box.x + box.width + CARD_GAP, box.x - CARD_GAP - size.width], ys, size);
  const aboveOrBelow = placements([point.x - size.width / 2], [box.y + box.height + CARD_GAP, box.y - CARD_GAP - size.height], size);
  return [...besidePoint, ...besideBox, ...aboveOrBelow];
}

function along(low: number, high: number, min: number, max: number): number {
  if (low < min) return min - low;
  if (high > max) return max - high;
  return 0;
}

export function shift(frame: Rect, visible: Rect): Offset {
  return {
    x: along(frame.x, frame.x + frame.width, visible.x, visible.x + visible.width),
    y: along(frame.y, frame.y + frame.height, visible.y, visible.y + visible.height),
  };
}

export function contains(outer: Rect, inner: Rect): boolean {
  return inner.x >= outer.x && inner.y >= outer.y && inner.x + inner.width <= outer.x + outer.width && inner.y + inner.height <= outer.y + outer.height;
}

function holds(frame: Rect, point: ScreenPoint): boolean {
  return point.x >= frame.x && point.x < frame.x + frame.width && point.y >= frame.y && point.y < frame.y + frame.height;
}

export function covers(frame: Rect, points: ScreenPoint[]): boolean {
  return points.some((point) => holds(frame, point));
}

export function cardFrame(point: ScreenPoint, around: CardSurroundings, offset: Offset): Rect {
  const { visible, keptVisible, keptVisibleFirst } = around;
  const clamped = cardPlacements(point, around).map((frame) => ({ ...frame, y: frame.y + shift(frame, visible).y }));
  const side =
    clamped.find((frame) => contains(visible, frame) && !covers(frame, keptVisible)) ??
    clamped.find((frame) => keptVisibleFirst.length > 0 && contains(visible, frame) && !covers(frame, keptVisibleFirst)) ??
    clamped.slice(0, 2).find((frame) => frame.x + frame.width <= visible.x + visible.width) ??
    clamped[1];
  return { ...side, x: side.x + offset.x, y: side.y + offset.y };
}

export function revealShift(point: ScreenPoint, around: CardSurroundings, offset: Offset): Offset | null {
  const { visible, keptVisible } = around;
  if (!covers(cardFrame(point, around, offset), keptVisible) && holds(visible, point)) return null;
  const fitting = cardPlacements(point, around).filter((frame) => frame.width <= visible.width && frame.height <= visible.height);
  const free = fitting.find((frame) => !covers(frame, keptVisible));
  if (free) {
    const x = Math.min(free.x, point.x);
    const y = Math.min(free.y, point.y);
    const union = { x, y, width: Math.max(free.x + free.width, point.x) - x, height: Math.max(free.y + free.height, point.y) - y };
    return shift(union, visible);
  }
  return { x: visible.x + visible.width * 0.3 - point.x, y: visible.y + visible.height / 2 - point.y };
}
