import type { CanvasView, MapPoint, ScreenPoint } from "./coordinates";

export type OverlayCommand = ["M", number, number] | ["L", number, number] | ["Q", number, number, number, number] | ["C", number, number, number, number, number, number] | ["Z"];
export type OverlayPart = { anchor: [number, number] | null; d: OverlayCommand[] };
export type OverlayRgba = [number, number, number, number];
export type OverlayItem = {
  kind: string;
  parts: OverlayPart[];
  fill: { color: OverlayRgba; rule: CanvasFillRule } | null;
  stroke: { color: OverlayRgba; width: number; dash: number[]; round: boolean } | null;
  clipOut: OverlayPart[];
};

export function overlayPoint(view: CanvasView, anchor: MapPoint, offset: ScreenPoint): ScreenPoint {
  return {
    x: view.cssWidth / 2 + (anchor.x - view.centre.x) * view.pointsPerMm + offset.x,
    y: view.cssHeight / 2 - ((anchor.y - view.centre.y) * view.pointsPerMm + offset.y),
  };
}

function cssPoint(view: CanvasView, part: OverlayPart, x: number, y: number): ScreenPoint {
  if (part.anchor) return overlayPoint(view, { x: part.anchor[0], y: part.anchor[1] }, { x, y });
  return overlayPoint(view, { x, y }, { x: 0, y: 0 });
}

function traceParts(path: Path2D, view: CanvasView, parts: OverlayPart[]) {
  for (const part of parts) {
    const at = (x: number, y: number) => cssPoint(view, part, x, y);
    for (const command of part.d) {
      if (command[0] === "M") {
        const p = at(command[1], command[2]);
        path.moveTo(p.x, p.y);
      } else if (command[0] === "L") {
        const p = at(command[1], command[2]);
        path.lineTo(p.x, p.y);
      } else if (command[0] === "Q") {
        const c = at(command[1], command[2]);
        const p = at(command[3], command[4]);
        path.quadraticCurveTo(c.x, c.y, p.x, p.y);
      } else if (command[0] === "C") {
        const a = at(command[1], command[2]);
        const b = at(command[3], command[4]);
        const p = at(command[5], command[6]);
        path.bezierCurveTo(a.x, a.y, b.x, b.y, p.x, p.y);
      } else {
        path.closePath();
      }
    }
  }
}

function cssColor([red, green, blue, alpha]: OverlayRgba) {
  return `rgba(${Math.round(red * 255)}, ${Math.round(green * 255)}, ${Math.round(blue * 255)}, ${alpha})`;
}

export function overlayPath(view: CanvasView, parts: OverlayPart[]): Path2D {
  const path = new Path2D();
  traceParts(path, view, parts);
  return path;
}

export function paintOverlay(context: CanvasRenderingContext2D, view: CanvasView, devicePixelRatio: number, items: OverlayItem[]) {
  context.save();
  context.setTransform(devicePixelRatio, 0, 0, devicePixelRatio, 0, 0);
  context.clearRect(0, 0, view.cssWidth, view.cssHeight);
  for (const item of items) {
    const path = overlayPath(view, item.parts);
    context.save();
    if (item.clipOut.length > 0) {
      const clip = new Path2D();
      clip.rect(0, 0, view.cssWidth, view.cssHeight);
      traceParts(clip, view, item.clipOut);
      context.clip(clip, "evenodd");
    }
    if (item.fill) {
      context.fillStyle = cssColor(item.fill.color);
      context.fill(path, item.fill.rule);
    }
    if (item.stroke) {
      context.strokeStyle = cssColor(item.stroke.color);
      context.lineWidth = item.stroke.width;
      context.setLineDash(item.stroke.dash);
      context.lineJoin = item.stroke.round ? "round" : "miter";
      context.lineCap = item.stroke.round ? "round" : "butt";
      context.stroke(path);
    }
    context.restore();
  }
  context.restore();
}
