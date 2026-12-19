import { descriptionSymbolPictures } from "./sessionAnswers";
import type { DescriptionMarkJson, DescriptionSymbolPictureJson, DescriptionTablePictureJson } from "./wasmTypes";

const SVG = "http://www.w3.org/2000/svg";
const WIDE_CELLS = 8;

let pictures: Map<string, DescriptionSymbolPictureJson> | null = null;

function pictureOf(id: string): DescriptionSymbolPictureJson | undefined {
  pictures ??= new Map(descriptionSymbolPictures().map((picture) => [picture.id, picture]));
  return pictures.get(id);
}

function markPath(mark: DescriptionMarkJson): SVGPathElement {
  const path = document.createElementNS(SVG, "path");
  path.setAttribute("d", mark.d);
  if (mark.fill) {
    path.setAttribute("fill", mark.color);
    return path;
  }
  path.setAttribute("fill", "none");
  path.setAttribute("stroke", mark.color);
  path.setAttribute("stroke-width", String(mark.width));
  path.setAttribute("stroke-linecap", mark.cap);
  path.setAttribute("stroke-linejoin", mark.join);
  path.setAttribute("stroke-miterlimit", String(mark.miterLimit));
  return path;
}

type Frame = { x: number; y: number; width: number; height: number };

function paperPicture(frame: Frame, cell: number, upward: string, marks: DescriptionMarkJson[]): SVGSVGElement {
  const svg = document.createElementNS(SVG, "svg");
  svg.setAttribute("class", "symbol-picture");
  svg.setAttribute("viewBox", `${frame.x} ${frame.y} ${frame.width} ${frame.height}`);
  svg.setAttribute("width", String(cell * frame.width));
  svg.setAttribute("height", String(cell * frame.height));
  const ground = document.createElementNS(SVG, "rect");
  ground.setAttribute("x", String(frame.x));
  ground.setAttribute("y", String(frame.y));
  ground.setAttribute("width", String(frame.width));
  ground.setAttribute("height", String(frame.height));
  ground.setAttribute("fill", "#fff");
  const flipped = document.createElementNS(SVG, "g");
  flipped.setAttribute("transform", upward);
  flipped.append(...marks.map(markPath));
  svg.append(ground, flipped);
  return svg;
}

export function descriptionSymbolPicture(id: string, cell: number): SVGSVGElement | null {
  const picture = pictureOf(id);
  if (!picture) return null;
  const cells = picture.wide ? WIDE_CELLS : 1;
  const svg = paperPicture({ x: -cells / 2, y: -0.5, width: cells, height: 1 }, cell, "scale(1 -1)", picture.marks);
  svg.dataset.symbolPicture = id;
  return svg;
}

export function descriptionTablePicture(picture: DescriptionTablePictureJson, cell: number): SVGSVGElement {
  const svg = paperPicture({ x: 0, y: 0, width: picture.columns, height: picture.rows }, cell, `translate(0 ${picture.rows}) scale(1 -1)`, picture.marks);
  svg.dataset.testid = "description-table-picture";
  return svg;
}
