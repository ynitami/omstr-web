import type { ScreenPoint } from "../canvas/coordinates";
import type { Rect } from "./cardPlacement";

export const EDGE_MARGIN = 24;
export const EDGE_MAX_STEP = 12;
export const EDGE_INTERVAL_MS = 1000 / 30;

function axis(value: number, low: number, high: number): number {
  if (value < low + EDGE_MARGIN) return -EDGE_MAX_STEP * Math.min(1, (low + EDGE_MARGIN - value) / EDGE_MARGIN);
  if (value > high - EDGE_MARGIN) return EDGE_MAX_STEP * Math.min(1, (value - (high - EDGE_MARGIN)) / EDGE_MARGIN);
  return 0;
}

export function edgeStep(point: ScreenPoint, visible: Rect): ScreenPoint {
  return { x: axis(point.x, visible.x, visible.x + visible.width), y: axis(point.y, visible.y, visible.y + visible.height) };
}

export const isStill = (step: ScreenPoint): boolean => step.x === 0 && step.y === 0;
