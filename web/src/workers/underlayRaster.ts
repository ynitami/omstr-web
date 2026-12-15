import * as UTIF from "utif2";
import {
  underlay_image_native_bounds,
  underlay_image_pixels_per_millimetre,
  underlay_jpeg_without_orientation,
  underlay_kind_of,
  underlay_pdf_native_bounds,
  underlay_pdf_page_box,
  underlay_reference_bounds,
} from "../pkg/omstr_wasm.js";
import {
  DEFAULT_IMAGE_PIXELS_PER_MILLIMETRE,
  type AffineFields,
  type HeavyTaskResult,
  type OpenedUnderlay,
  type RectFields,
  type UnderlayRasterRequest,
  type UnderlayTile,
} from "../heavy/protocol";
import { renderPdfTiles } from "./pdfPages";

const MILLIMETRES_PER_POINT = 25.4 / 72;

type Raster = { width: number; height: number; requestedPixels: number; reduced: boolean };
type TileDrawer = (context: OffscreenCanvasRenderingContext2D, tile: Omit<UnderlayTile, "bitmap">) => void | Promise<void>;

function rect(fields: ArrayLike<number>): RectFields {
  return [fields[0], fields[1], fields[2], fields[3]];
}

function placedTransform(request: UnderlayRasterRequest, nativeBounds: RectFields): AffineFields {
  const near = request.placing?.near;
  if (!request.placing || !near) return request.toReference;
  const [minX, minY, maxX, maxY] = nativeBounds;
  return [1, 0, 0, 1, near[0] - (minX + maxX) / 2, near[1] - (minY + maxY) / 2];
}

function placed(request: UnderlayRasterRequest, nativeBounds: RectFields) {
  const toReference = placedTransform(request, nativeBounds);
  return { toReference, referenceBounds: rect(underlay_reference_bounds(new Float64Array(nativeBounds), new Float64Array(toReference))) };
}

export function rasterSize(width: number, height: number, pixelLimit: number): Raster {
  const requestedPixels = width * height;
  if (requestedPixels <= pixelLimit) return { width, height, requestedPixels, reduced: false };
  const shrink = Math.sqrt(pixelLimit / requestedPixels);
  return {
    width: Math.max(1, Math.floor(width * shrink)),
    height: Math.max(1, Math.floor(height * shrink)),
    requestedPixels,
    reduced: true,
  };
}

export function tileGrid(width: number, height: number, tileLimit: number): Omit<UnderlayTile, "bitmap">[] {
  const tiles: Omit<UnderlayTile, "bitmap">[] = [];
  for (let y = 0; y < height; y += tileLimit) {
    for (let x = 0; x < width; x += tileLimit) {
      tiles.push({ x, y, width: Math.min(tileLimit, width - x), height: Math.min(tileLimit, height - y) });
    }
  }
  return tiles;
}

export async function drawTiles(width: number, height: number, tileLimit: number, draw: TileDrawer): Promise<UnderlayTile[]> {
  const tiles: UnderlayTile[] = [];
  for (const tile of tileGrid(width, height, tileLimit)) {
    const canvas = new OffscreenCanvas(tile.width, tile.height);
    const context = canvas.getContext("2d");
    if (!context) throw new Error("Worker の中で 2D の描画が使えません");
    await draw(context, tile);
    tiles.push({ ...tile, bitmap: canvas.transferToImageBitmap() });
  }
  return tiles;
}

function decodeTiff(bytes: ArrayBuffer): ImageData {
  const [first] = UTIF.decode(bytes);
  if (!first) throw new Error("TIFF に画像がありません");
  UTIF.decodeImage(bytes, first);
  const rgba = UTIF.toRGBA8(first);
  return new ImageData(new Uint8ClampedArray(rgba), first.width, first.height);
}

const isTiff = (head: Uint8Array) => (head[0] === 0x49 && head[1] === 0x49) || (head[0] === 0x4d && head[1] === 0x4d);

async function decodeImage(bytes: ArrayBuffer): Promise<ImageBitmap> {
  const head = new Uint8Array(bytes, 0, Math.min(4, bytes.byteLength));
  const options: ImageBitmapOptions = { premultiplyAlpha: "premultiply" };
  if (isTiff(head)) return createImageBitmap(decodeTiff(bytes), options);
  const upright = underlay_jpeg_without_orientation(new Uint8Array(bytes));
  return createImageBitmap(new Blob([upright as Uint8Array<ArrayBuffer>]), options);
}

async function openImage(request: UnderlayRasterRequest, started: number): Promise<OpenedUnderlay> {
  const bitmap = await decodeImage(request.bytes);
  const decoded = performance.now();
  const { width, height } = bitmap;
  const raster = rasterSize(width, height, request.pixelLimit);
  const tiles =
    !raster.reduced && width <= request.tileLimit && height <= request.tileLimit
      ? [{ x: 0, y: 0, width, height, bitmap }]
      : await drawTiles(raster.width, raster.height, request.tileLimit, (context, tile) => {
          context.imageSmoothingQuality = "high";
          const scaleX = width / raster.width;
          const scaleY = height / raster.height;
          context.drawImage(bitmap, tile.x * scaleX, tile.y * scaleY, tile.width * scaleX, tile.height * scaleY, 0, 0, tile.width, tile.height);
        });
  if (tiles[0].bitmap !== bitmap) bitmap.close();
  const filePixelsPerMillimetre = underlay_image_pixels_per_millimetre(new Uint8Array(request.bytes)) ?? null;
  const pixelsPerMillimetre = request.placing ? (request.pixelsPerMillimetre ?? filePixelsPerMillimetre ?? DEFAULT_IMAGE_PIXELS_PER_MILLIMETRE) : request.pixelsPerMillimetre;
  const nativeBounds = rect(underlay_image_native_bounds(width, height, pixelsPerMillimetre ?? undefined));
  return {
    kind: "image",
    rasterWidth: raster.width,
    rasterHeight: raster.height,
    requestedPixels: raster.requestedPixels,
    reduced: raster.reduced,
    nativeBounds,
    ...placed(request, nativeBounds),
    mediaBoxPt: null,
    pageRotation: null,
    pageCount: null,
    imageSize: [width, height],
    filePixelsPerMillimetre,
    pixelsPerMillimetre,
    tiles,
    timings: { decodeMs: decoded - started, totalMs: performance.now() - started },
  };
}

async function openPdf(request: UnderlayRasterRequest, started: number): Promise<OpenedUnderlay> {
  const pageBox = underlay_pdf_page_box(new Uint8Array(request.bytes), request.pdfPage);
  const mediaBoxPt = rect(pageBox);
  const [minX, minY, maxX, maxY] = mediaBoxPt;
  const pixelsPerPoint = request.pdfPixelsPerMm * MILLIMETRES_PER_POINT;
  const raster = rasterSize(Math.max(1, Math.round((maxX - minX) * pixelsPerPoint)), Math.max(1, Math.round((maxY - minY) * pixelsPerPoint)), request.pixelLimit);
  const tiles = await renderPdfTiles(request.bytes, request.pdfPage, mediaBoxPt, raster, request.tileLimit);
  const decoded = performance.now();
  const nativeBounds = rect(underlay_pdf_native_bounds(new Float64Array(mediaBoxPt)));
  return {
    kind: "pdf",
    rasterWidth: raster.width,
    rasterHeight: raster.height,
    requestedPixels: raster.requestedPixels,
    reduced: raster.reduced,
    nativeBounds,
    ...placed(request, nativeBounds),
    mediaBoxPt,
    pageRotation: pageBox[4],
    pageCount: pageBox[5],
    imageSize: null,
    filePixelsPerMillimetre: null,
    pixelsPerMillimetre: null,
    tiles,
    timings: { decodeMs: decoded - started, totalMs: performance.now() - started },
  };
}

function openByKind(request: UnderlayRasterRequest, started: number): Promise<OpenedUnderlay> {
  switch (underlay_kind_of(request.fileName)) {
    case "pdf":
      return openPdf(request, started);
    case "image":
      return openImage(request, started);
    case undefined:
    default:
      throw new Error("PDF・PNG・JPEG・TIFF のどれでもありません");
  }
}

export async function openUnderlay(request: UnderlayRasterRequest): Promise<HeavyTaskResult<"openUnderlay">> {
  const started = performance.now();
  const output = await openByKind(request, started);
  return { output, transfer: output.tiles.map((tile) => tile.bitmap) };
}
