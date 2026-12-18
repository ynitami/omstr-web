import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import type { Locator, Page } from "@playwright/test";
import { PIXELS_PER_MM } from "./coursePdf.ts";
import { testOutDir } from "./environment.ts";
import type { RgbaImage } from "./png.ts";

export const PAINTER_DISTANCE_MM = 0.01;

export const SWIFT_PICTURE_PT = {
  cardField: 40 - 2,
  cardFieldBox: 40,
  gridTile: 30,
  wideGridTile: 16,
  listCell: 20 - 2,
  panelTableCell: 24,
} as const;

export type PainterElement = { op: "M" | "L" | "Q" | "C" | "Z"; points: [number, number][] };
export type PainterMark = { fill: boolean; elements: PainterElement[]; width?: number; cap?: string; join?: string };
export type PainterSymbol = { id: string; wide: boolean; marks: PainterMark[] };
export type PainterOutput = { cell: number; ids: string[]; symbols: PainterSymbol[] };

export function painterOutput(): PainterOutput {
  return JSON.parse(readFileSync(resolve(testOutDir, "description-symbols/painter.json"), "utf8")) as PainterOutput;
}

type ScreenPath = { d: string; fill: string | null; stroke: string | null; strokeWidth: number; cap: string | null; join: string | null; ctm: [number, number, number, number, number, number] };
export type ScreenPicture = { id: string; box: { left: number; top: number; width: number; height: number }; paths: ScreenPath[] };

export async function screenPictures(scope: Locator): Promise<ScreenPicture[]> {
  return scope.locator("svg[data-symbol-picture]").evaluateAll((pictures) =>
    pictures.map((picture) => {
      const box = picture.getBoundingClientRect();
      const paths = [...picture.querySelectorAll("path")].map((path) => {
        const ctm = path.getScreenCTM()!;
        return {
          d: path.getAttribute("d") ?? "",
          fill: path.getAttribute("fill"),
          stroke: path.getAttribute("stroke"),
          strokeWidth: Number(path.getAttribute("stroke-width") ?? "0"),
          cap: path.getAttribute("stroke-linecap"),
          join: path.getAttribute("stroke-linejoin"),
          ctm: [ctm.a, ctm.b, ctm.c, ctm.d, ctm.e, ctm.f] as [number, number, number, number, number, number],
        };
      });
      return { id: (picture as SVGSVGElement).dataset.symbolPicture!, box: { left: box.left, top: box.top, width: box.width, height: box.height }, paths };
    }),
  );
}

function parsePath(d: string): PainterElement[] {
  const tokens = d.match(/[MLQCZ]|-?[\d.]+(?:e-?\d+)?/g) ?? [];
  const elements: PainterElement[] = [];
  let index = 0;
  const counts = { M: 1, L: 1, Q: 2, C: 3, Z: 0 } as const;
  while (index < tokens.length) {
    const op = tokens[index++] as PainterElement["op"];
    const points: [number, number][] = [];
    for (let point = 0; point < counts[op]; point++) {
      points.push([Number(tokens[index]), Number(tokens[index + 1])]);
      index += 2;
    }
    elements.push({ op, points });
  }
  return elements;
}

export function onPaper(picture: ScreenPicture, cellMm: number): PainterMark[] {
  return marksOnPaper(picture, cellMm, picture.box.height, [picture.box.left + picture.box.width / 2, picture.box.top + picture.box.height / 2]);
}

function marksOnPaper(picture: ScreenPicture, cellMm: number, cellPx: number, [centreX, centreY]: [number, number]): PainterMark[] {
  const toMm = (x: number, y: number, ctm: ScreenPath["ctm"]): [number, number] => {
    const screenX = ctm[0] * x + ctm[2] * y + ctm[4];
    const screenY = ctm[1] * x + ctm[3] * y + ctm[5];
    return [((screenX - centreX) / cellPx) * cellMm, (-(screenY - centreY) / cellPx) * cellMm];
  };
  return picture.paths.map((path) => {
    const elements = parsePath(path.d).map((element) => ({ op: element.op, points: element.points.map(([x, y]) => toMm(x, y, path.ctm)) }));
    const scale = Math.sqrt(Math.abs(path.ctm[0] * path.ctm[3] - path.ctm[1] * path.ctm[2]));
    const fill = path.fill !== null && path.fill !== "none";
    return fill ? { fill, elements } : { fill, elements, width: ((path.strokeWidth * scale) / cellPx) * cellMm, cap: path.cap ?? "butt", join: path.join ?? "miter" };
  });
}

export function differencesFromPainter(id: string, screen: PainterMark[], painter: PainterMark[]): string[] {
  if (screen.length !== painter.length) return [`${id}: 印の数 ${screen.length}（描き手 ${painter.length}）`];
  return painter.flatMap((mark, index) => {
    const shown = screen[index];
    const where = `${id} の印 ${index}`;
    if (shown.fill !== mark.fill) return [`${where}: 塗りか線かが違う`];
    const ops = shown.elements.map((element) => element.op).join("");
    if (ops !== mark.elements.map((element) => element.op).join("")) return [`${where}: 点の並び ${ops}`];
    const ours = shown.elements.flatMap((element) => element.points);
    const theirs = mark.elements.flatMap((element) => element.points);
    const furthest = Math.max(0, ...ours.map(([x, y], at) => Math.hypot(x - theirs[at][0], y - theirs[at][1])));
    const found = furthest <= PAINTER_DISTANCE_MM ? [] : [`${where}: 点が ${furthest.toFixed(4)} mm 離れる`];
    if (mark.fill) return found;
    if (Math.abs(shown.width! - mark.width!) > PAINTER_DISTANCE_MM) found.push(`${where}: 線の太さ ${shown.width!.toFixed(4)} mm（描き手 ${mark.width!.toFixed(4)} mm）`);
    if (shown.cap !== mark.cap || shown.join !== mark.join) found.push(`${where}: cap と join ${shown.cap}・${shown.join}（描き手 ${mark.cap}・${mark.join}）`);
    return found;
  });
}

export function mirrorsUpright(marks: PainterMark[]): boolean {
  const points = marks.flatMap((mark) => mark.elements.flatMap((element) => element.points));
  return points.every(([x, y]) => points.some(([otherX, otherY]) => Math.hypot(otherX - x, otherY + y) <= PAINTER_DISTANCE_MM));
}

export type TablePicture = { columns: number; rows: number; box: ScreenPicture["box"]; marks: PainterMark[] };

export async function panelTablePicture(scope: Locator, cellMm: number): Promise<TablePicture> {
  const picture = scope.getByTestId("description-table-picture");
  const viewBox = (await picture.getAttribute("viewBox"))!.split(" ").map(Number);
  const [shown] = await scope.locator('[data-testid="description-table-picture"]').evaluateAll((pictures) =>
    pictures.map((element) => {
      const box = element.getBoundingClientRect();
      const paths = [...element.querySelectorAll("path")].map((path) => {
        const ctm = path.getScreenCTM()!;
        return {
          d: path.getAttribute("d") ?? "",
          fill: path.getAttribute("fill"),
          stroke: path.getAttribute("stroke"),
          strokeWidth: Number(path.getAttribute("stroke-width") ?? "0"),
          cap: path.getAttribute("stroke-linecap"),
          join: path.getAttribute("stroke-linejoin"),
          ctm: [ctm.a, ctm.b, ctm.c, ctm.d, ctm.e, ctm.f] as [number, number, number, number, number, number],
        };
      });
      return { id: "table", box: { left: box.left, top: box.top, width: box.width, height: box.height }, paths };
    }),
  );
  const [columns, rows] = [viewBox[2], viewBox[3]];
  return { columns, rows, box: shown.box, marks: marksOnPaper(shown, cellMm, shown.box.height / rows, [shown.box.left, shown.box.top + shown.box.height]) };
}

export function translatedMatches(table: PainterMark[], painter: PainterMark[]): { at: number; offset: [number, number] }[] {
  const ops = (mark: PainterMark) => `${mark.fill}${mark.elements.map((element) => element.op).join("")}`;
  const wanted = painter.map(ops);
  const found: { at: number; offset: [number, number] }[] = [];
  for (let at = 0; at + painter.length <= table.length; at++) {
    if (wanted.some((op, index) => ops(table[at + index]) !== op)) continue;
    const [shownX, shownY] = table[at].elements[0].points[0];
    const [paintedX, paintedY] = painter[0].elements[0].points[0];
    const offset: [number, number] = [shownX - paintedX, shownY - paintedY];
    const moved = table.slice(at, at + painter.length).map((mark) => ({ ...mark, elements: mark.elements.map((element) => ({ op: element.op, points: element.points.map(([x, y]) => [x - offset[0], y - offset[1]] as [number, number]) })) }));
    if (differencesFromPainter("", moved, painter).length === 0) found.push({ at, offset });
  }
  return found;
}

export async function pictureFromTable(scope: Locator, id: string, at: number, count: number, offsetCells: [number, number]): Promise<void> {
  await scope.getByTestId("description-table-picture").evaluate(
    (table, { id, at, count, offsetCells }) => {
      const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
      svg.setAttribute("viewBox", "-0.5 -0.5 1 1");
      svg.dataset.symbolPicture = id;
      const flipped = document.createElementNS("http://www.w3.org/2000/svg", "g");
      flipped.setAttribute("transform", table.querySelector("g")!.getAttribute("transform")!.replace(/translate\([^)]*\)\s*/, ""));
      const centred = document.createElementNS("http://www.w3.org/2000/svg", "g");
      centred.setAttribute("transform", `translate(${-offsetCells[0]} ${-offsetCells[1]})`);
      centred.append(...[...table.querySelectorAll("path")].slice(at, at + count).map((path) => path.cloneNode(true)));
      flipped.append(centred);
      svg.append(flipped);
      const hidden = document.createElement("div");
      hidden.hidden = true;
      hidden.append(svg);
      table.parentElement!.append(hidden);
    },
    { id, at, count, offsetCells },
  );
}

export type PictureRaster = { id: string; upright: RgbaImage; flipped: RgbaImage };

export function cropSize(boxMm: [number, number]): [number, number] {
  const fit = (mm: number) => Math.floor((mm * PIXELS_PER_MM - 6) / 8) * 8;
  return [fit(boxMm[0]), fit(boxMm[1])];
}

export async function rasterizePictures(page: Page, scope: Locator, sizes: Record<string, { box: [number, number]; crop: [number, number] }>): Promise<PictureRaster[]> {
  const pictures = await scope.locator("svg[data-symbol-picture]").evaluateAll(
    async (elements, { sizes, pixelsPerMm }) => {
      const draw = async (svg: SVGSVGElement, box: [number, number], crop: [number, number]) => {
        const width = box[0] * pixelsPerMm;
        const height = box[1] * pixelsPerMm;
        svg.setAttribute("width", String(width));
        svg.setAttribute("height", String(height));
        const image = new Image();
        image.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(new XMLSerializer().serializeToString(svg))}`;
        await image.decode();
        const canvas = document.createElement("canvas");
        canvas.width = crop[0];
        canvas.height = crop[1];
        const context = canvas.getContext("2d")!;
        context.fillStyle = "#fff";
        context.fillRect(0, 0, crop[0], crop[1]);
        context.drawImage(image, crop[0] / 2 - width / 2, crop[1] / 2 - height / 2, width, height);
        return Array.from(context.getImageData(0, 0, crop[0], crop[1]).data);
      };
      const found = [];
      for (const element of elements as SVGSVGElement[]) {
        const id = element.dataset.symbolPicture!;
        const size = sizes[id];
        if (!size) continue;
        const upright = element.cloneNode(true) as SVGSVGElement;
        const flipped = element.cloneNode(true) as SVGSVGElement;
        flipped.querySelector("g")!.setAttribute("transform", "scale(1 1)");
        found.push({ id, upright: await draw(upright, size.box, size.crop), flipped: await draw(flipped, size.box, size.crop), crop: size.crop });
      }
      return found;
    },
    { sizes, pixelsPerMm: PIXELS_PER_MM },
  );
  const image = (data: number[], crop: [number, number]): RgbaImage => ({ width: crop[0], height: crop[1], data: Uint8Array.from(data) });
  return pictures.map((picture) => ({ id: picture.id, upright: image(picture.upright, picture.crop), flipped: image(picture.flipped, picture.crop) }));
}

export function cropAround(png: RgbaImage, centrePx: [number, number], crop: [number, number]): RgbaImage {
  const left = Math.round(centrePx[0] - crop[0] / 2);
  const top = Math.round(centrePx[1] - crop[1] / 2);
  const data = new Uint8Array(crop[0] * crop[1] * 4);
  for (let y = 0; y < crop[1]; y++) {
    const from = ((top + y) * png.width + left) * 4;
    data.set(png.data.subarray(from, from + crop[0] * 4), y * crop[0] * 4);
  }
  return { width: crop[0], height: crop[1], data };
}
