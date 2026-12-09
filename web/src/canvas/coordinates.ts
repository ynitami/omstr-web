export const PICK_TOLERANCE_POINTS = 4;

export type MapPoint = { x: number; y: number };
export type ScreenPoint = { x: number; y: number };

export type CanvasView = {
  centre: MapPoint;
  pointsPerMm: number;
  cssWidth: number;
  cssHeight: number;
};

export function mapPoint(view: CanvasView, screen: ScreenPoint): MapPoint {
  return {
    x: view.centre.x + (screen.x - view.cssWidth / 2) / view.pointsPerMm,
    y: view.centre.y - (screen.y - view.cssHeight / 2) / view.pointsPerMm,
  };
}

export function screenPoint(view: CanvasView, map: MapPoint): ScreenPoint {
  return {
    x: view.cssWidth / 2 + (map.x - view.centre.x) * view.pointsPerMm,
    y: view.cssHeight / 2 - (map.y - view.centre.y) * view.pointsPerMm,
  };
}

export function pickTolerance(view: CanvasView): number {
  return PICK_TOLERANCE_POINTS / view.pointsPerMm;
}

export function backingSize(view: CanvasView, devicePixelRatio: number): { width: number; height: number; pixelsPerMm: number } {
  return {
    width: Math.round(view.cssWidth * devicePixelRatio),
    height: Math.round(view.cssHeight * devicePixelRatio),
    pixelsPerMm: view.pointsPerMm * devicePixelRatio,
  };
}
