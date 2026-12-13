import { mapPoint, type CanvasView, type MapPoint, type ScreenPoint } from "../canvas/coordinates";

export const ACTUAL_SIZE_POINTS_PER_MM = 72 / 25.4;
export const ZOOM_RANGE = { lower: 0.05, upper: 64 } as const;
const FIT_MARGIN = 0.95;

export type Obstructions = { left: number; top: number; right: number; bottom: number };
export type MapRect = [minX: number, minY: number, maxX: number, maxY: number];

export function clampedScale(pointsPerMm: number): number {
  return Math.min(ACTUAL_SIZE_POINTS_PER_MM * ZOOM_RANGE.upper, Math.max(ACTUAL_SIZE_POINTS_PER_MM * ZOOM_RANGE.lower, pointsPerMm));
}

export class MapView {
  centre: MapPoint = { x: 0, y: 0 };
  pointsPerMm = ACTUAL_SIZE_POINTS_PER_MM;
  cssWidth = 0;
  cssHeight = 0;

  get canvasView(): CanvasView {
    return { centre: { ...this.centre }, pointsPerMm: this.pointsPerMm, cssWidth: this.cssWidth, cssHeight: this.cssHeight };
  }

  resize(cssWidth: number, cssHeight: number): void {
    this.cssWidth = cssWidth;
    this.cssHeight = cssHeight;
  }

  setViewport(centre: MapPoint, pointsPerMm: number): void {
    this.centre = { ...centre };
    this.pointsPerMm = clampedScale(pointsPerMm);
  }

  zoomBy(factor: number, around: ScreenPoint): void {
    const anchor = mapPoint(this.canvasView, around);
    const scale = clampedScale(this.pointsPerMm * factor);
    this.setViewport({ x: anchor.x - (around.x - this.cssWidth / 2) / scale, y: anchor.y + (around.y - this.cssHeight / 2) / scale }, scale);
  }

  panByScreen(dx: number, dy: number): void {
    this.setViewport({ x: this.centre.x - dx / this.pointsPerMm, y: this.centre.y + dy / this.pointsPerMm }, this.pointsPerMm);
  }

  fit([minX, minY, maxX, maxY]: MapRect, obstructions: Obstructions): void {
    const width = maxX - minX;
    const height = maxY - minY;
    const visibleWidth = this.cssWidth - obstructions.left - obstructions.right;
    const visibleHeight = this.cssHeight - obstructions.top - obstructions.bottom;
    const middle = { x: (minX + maxX) / 2, y: (minY + maxY) / 2 };
    if (visibleWidth <= 0 || visibleHeight <= 0 || width <= 0 || height <= 0) {
      this.setViewport(middle, this.pointsPerMm);
      return;
    }
    const scale = clampedScale(Math.min(visibleWidth / width, visibleHeight / height) * FIT_MARGIN);
    const visibleMiddleX = obstructions.left + visibleWidth / 2;
    const visibleMiddleY = obstructions.top + visibleHeight / 2;
    this.setViewport({ x: middle.x - (visibleMiddleX - this.cssWidth / 2) / scale, y: middle.y + (visibleMiddleY - this.cssHeight / 2) / scale }, scale);
  }
}
