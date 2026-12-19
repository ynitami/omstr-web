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

export const PAPER_KIND = "paper";
const PAPER_SHADOW = { offsetDown: 2, blur: 6, color: "rgba(0, 0, 0, 0.3)" };

export type PaperSize = { width: number; height: number };

export function paperSizeOf(items: OverlayItem[]): PaperSize | null {
  const paper = items.find((item) => item.kind === PAPER_KIND);
  const points = paper?.parts.flatMap((part) => part.d.flatMap((command) => (command[0] === "M" || command[0] === "L" ? [[command[1], command[2]]] : []))) ?? [];
  if (points.length === 0) return null;
  return { width: Math.max(...points.map(([x]) => x)) - Math.min(...points.map(([x]) => x)), height: Math.max(...points.map(([, y]) => y)) - Math.min(...points.map(([, y]) => y)) };
}

const PAPER_SHADOW_MARGIN = PAPER_SHADOW.blur * 2 + PAPER_SHADOW.offsetDown;

type PaperShadow = { width: number; height: number; devicePixelRatio: number; image: OffscreenCanvas };

let keptPaperShadow: PaperShadow | null = null;

function paperShadow(width: number, height: number, devicePixelRatio: number): OffscreenCanvas {
  const kept = keptPaperShadow;
  if (kept && kept.width === width && kept.height === height && kept.devicePixelRatio === devicePixelRatio) return kept.image;
  const margin = PAPER_SHADOW_MARGIN;
  const image = new OffscreenCanvas(Math.ceil((width + margin * 2) * devicePixelRatio), Math.ceil((height + margin * 2) * devicePixelRatio));
  const context = image.getContext("2d")!;
  context.setTransform(devicePixelRatio, 0, 0, devicePixelRatio, 0, 0);
  context.shadowOffsetY = PAPER_SHADOW.offsetDown * devicePixelRatio;
  context.shadowBlur = PAPER_SHADOW.blur * devicePixelRatio;
  context.shadowColor = PAPER_SHADOW.color;
  context.fillStyle = "white";
  context.fillRect(margin, margin, width, height);
  keptPaperShadow = { width, height, devicePixelRatio, image };
  return image;
}

function paintPaper(context: CanvasRenderingContext2D, view: CanvasView, devicePixelRatio: number, paper: Path2D, size: PaperSize, picture: CanvasImageSource | null) {
  const topLeft = overlayPoint(view, { x: 0, y: size.height }, { x: 0, y: 0 });
  const shadow = paperShadow(size.width * view.pointsPerMm, size.height * view.pointsPerMm, devicePixelRatio);
  context.drawImage(shadow, topLeft.x - PAPER_SHADOW_MARGIN, topLeft.y - PAPER_SHADOW_MARGIN, shadow.width / devicePixelRatio, shadow.height / devicePixelRatio);
  context.fillStyle = "white";
  context.fill(paper);
  if (!picture) return;
  context.save();
  context.imageSmoothingQuality = "high";
  context.drawImage(picture, topLeft.x, topLeft.y, size.width * view.pointsPerMm, size.height * view.pointsPerMm);
  context.restore();
}

export function paintOverlay(context: CanvasRenderingContext2D, view: CanvasView, devicePixelRatio: number, items: OverlayItem[], paperPicture: CanvasImageSource | null = null) {
  context.save();
  context.setTransform(devicePixelRatio, 0, 0, devicePixelRatio, 0, 0);
  context.clearRect(0, 0, view.cssWidth, view.cssHeight);
  for (const item of items) {
    const path = overlayPath(view, item.parts);
    const paper = item.kind === PAPER_KIND ? paperSizeOf([item]) : null;
    if (paper) {
      paintPaper(context, view, devicePixelRatio, path, paper, paperPicture);
      continue;
    }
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
