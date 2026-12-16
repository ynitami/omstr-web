import { getDocument, GlobalWorkerOptions, OPS, type PDFDocumentProxy } from "pdfjs-dist";
import pdfWorkerUrl from "pdfjs-dist/build/pdf.worker.min.mjs?url";

GlobalWorkerOptions.workerSrc = pdfWorkerUrl;

type PaperRect = [number, number, number, number];
type RasterRequest = { pdf: string; page: number; pixelsPerMm: number; paper?: PaperRect };
type Raster = { width: number; height: number; pixels: string };
type TextItem = { page: number; text: string; transform: number[]; width: number; height: number; font: string };
type PageBox = { page: number; view: number[] };
type Drawing = { page: number; textFills: string[]; fills: string[]; strokes: string[]; states: string[]; images: number; filledPaths: number; strokedPaths: number; forms: number };

const POINTS_PER_MM = 72 / 25.4;
const CMAP_URL = "/node_modules/pdfjs-dist/cmaps/";
const STANDARD_FONTS_URL = "/node_modules/pdfjs-dist/standard_fonts/";
const status = document.querySelector<HTMLParagraphElement>("[data-testid=pdf-check-status]")!;

function fromBase64(text: string) {
  const binary = atob(text);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i += 1) bytes[i] = binary.charCodeAt(i);
  return bytes;
}

function toBase64(bytes: Uint8Array) {
  let binary = "";
  for (let i = 0; i < bytes.length; i += 0x8000) binary += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(binary);
}

async function withPdf<T>(pdf: string, use: (pdfDocument: PDFDocumentProxy) => Promise<T>): Promise<T> {
  const loading = getDocument({ data: fromBase64(pdf), isEvalSupported: false, fontExtraProperties: true, cMapUrl: CMAP_URL, cMapPacked: true, standardFontDataUrl: STANDARD_FONTS_URL });
  try {
    return await use(await loading.promise);
  } finally {
    await loading.destroy();
  }
}

async function raster(request: RasterRequest): Promise<Raster> {
  return withPdf(request.pdf, async (pdfDocument) => {
    const page = await pdfDocument.getPage(request.page);
    const [, , pageWidth, pageHeight] = page.view;
    const scale = request.pixelsPerMm / POINTS_PER_MM;
    const [x, y, width, height] = request.paper ?? [0, 0, pageWidth / POINTS_PER_MM, pageHeight / POINTS_PER_MM];
    const pixelWidth = Math.round(width * request.pixelsPerMm);
    const pixelHeight = Math.round(height * request.pixelsPerMm);
    const viewport = page.getViewport({ scale, offsetX: -x * request.pixelsPerMm, offsetY: -(pageHeight / POINTS_PER_MM - y - height) * request.pixelsPerMm });
    const canvas = new OffscreenCanvas(pixelWidth, pixelHeight);
    const context = canvas.getContext("2d", { willReadFrequently: true })!;
    context.fillStyle = "#ffffff";
    context.fillRect(0, 0, pixelWidth, pixelHeight);
    await page.render({ canvas: null, canvasContext: context as unknown as CanvasRenderingContext2D, viewport, background: "#ffffff" }).promise;
    const data = context.getImageData(0, 0, pixelWidth, pixelHeight).data;
    return { width: pixelWidth, height: pixelHeight, pixels: toBase64(new Uint8Array(data.buffer, data.byteOffset, data.byteLength)) };
  });
}

function withoutGlyphs(context: OffscreenCanvasRenderingContext2D): OffscreenCanvasRenderingContext2D {
  const skipped = new Set<PropertyKey>(["fillText", "strokeText"]);
  return new Proxy(context, {
    get(target, key) {
      if (skipped.has(key)) return () => undefined;
      const value = Reflect.get(target, key, target) as unknown;
      return typeof value === "function" ? (value as (...args: unknown[]) => unknown).bind(target) : value;
    },
    set(target, key, value) {
      return Reflect.set(target, key, value, target);
    },
  });
}

async function rasterWithoutText(request: RasterRequest): Promise<Raster> {
  return withPdf(request.pdf, async (pdfDocument) => {
    const page = await pdfDocument.getPage(request.page);
    const [, , pageWidth, pageHeight] = page.view;
    const scale = request.pixelsPerMm / POINTS_PER_MM;
    const [x, y, width, height] = request.paper ?? [0, 0, pageWidth / POINTS_PER_MM, pageHeight / POINTS_PER_MM];
    const pixelWidth = Math.round(width * request.pixelsPerMm);
    const pixelHeight = Math.round(height * request.pixelsPerMm);
    const viewport = page.getViewport({ scale, offsetX: -x * request.pixelsPerMm, offsetY: -(pageHeight / POINTS_PER_MM - y - height) * request.pixelsPerMm });
    const canvas = new OffscreenCanvas(pixelWidth, pixelHeight);
    const context = canvas.getContext("2d", { willReadFrequently: true })!;
    context.fillStyle = "#ffffff";
    context.fillRect(0, 0, pixelWidth, pixelHeight);
    await page.render({ canvas: null, canvasContext: withoutGlyphs(context) as unknown as CanvasRenderingContext2D, viewport, background: "#ffffff" }).promise;
    const data = context.getImageData(0, 0, pixelWidth, pixelHeight).data;
    return { width: pixelWidth, height: pixelHeight, pixels: toBase64(new Uint8Array(data.buffer, data.byteOffset, data.byteLength)) };
  });
}

async function text(pdf: string): Promise<TextItem[]> {
  return withPdf(pdf, async (pdfDocument) => {
    const items: TextItem[] = [];
    for (let index = 1; index <= pdfDocument.numPages; index += 1) {
      const page = await pdfDocument.getPage(index);
      const content = await page.getTextContent();
      for (const item of content.items) {
        if (!("str" in item) || item.str.trim() === "") continue;
        items.push({ page: index, text: item.str, transform: item.transform as number[], width: item.width, height: item.height, font: content.styles[item.fontName]?.fontFamily ?? item.fontName });
      }
    }
    return items;
  });
}

async function textWithFonts(pdf: string): Promise<TextItem[]> {
  return withPdf(pdf, async (pdfDocument) => {
    const items: TextItem[] = [];
    for (let index = 1; index <= pdfDocument.numPages; index += 1) {
      const page = await pdfDocument.getPage(index);
      await page.getOperatorList();
      const content = await page.getTextContent();
      for (const item of content.items) {
        if (!("str" in item) || item.str.trim() === "") continue;
        const loaded = page.commonObjs.has(item.fontName) ? (page.commonObjs.get(item.fontName) as { name?: string }) : undefined;
        items.push({ page: index, text: item.str, transform: item.transform as number[], width: item.width, height: item.height, font: loaded?.name ?? item.fontName });
      }
    }
    return items;
  });
}

async function pages(pdf: string): Promise<PageBox[]> {
  return withPdf(pdf, async (pdfDocument) => {
    const boxes: PageBox[] = [];
    for (let index = 1; index <= pdfDocument.numPages; index += 1) boxes.push({ page: index, view: (await pdfDocument.getPage(index)).view });
    return boxes;
  });
}

function colorKey(color: unknown): string {
  if (typeof color === "string") return color.toLowerCase();
  if (isNumberList(color)) return `#${Array.from(color, (value) => Math.round(Number(value)).toString(16).padStart(2, "0")).join("")}`;
  return String(color);
}

function isNumberList(value: unknown): value is ArrayLike<number> {
  return typeof value === "object" && value !== null && "length" in value;
}

const FILLING = new Set<number>([OPS.fill, OPS.eoFill, OPS.fillStroke, OPS.eoFillStroke, OPS.closeFillStroke, OPS.closeEOFillStroke]);
const STROKING = new Set<number>([OPS.stroke, OPS.closeStroke, OPS.fillStroke, OPS.eoFillStroke, OPS.closeFillStroke, OPS.closeEOFillStroke]);
const TEXTS = new Set<number>([OPS.showText, OPS.showSpacedText, OPS.nextLineShowText, OPS.nextLineSetSpacingShowText]);
const IMAGES = new Set<number>([OPS.paintImageXObject, OPS.paintInlineImageXObject, OPS.paintImageXObjectRepeat, OPS.paintImageMaskXObject]);

async function drawing(pdf: string): Promise<Drawing[]> {
  return withPdf(pdf, async (pdfDocument) => {
    const drawings: Drawing[] = [];
    for (let index = 1; index <= pdfDocument.numPages; index += 1) {
      const list = await (await pdfDocument.getPage(index)).getOperatorList();
      const fills = new Set<string>();
      const textFills = new Set<string>();
      const strokes = new Set<string>();
      const states = new Set<string>();
      const counts = { images: 0, filledPaths: 0, strokedPaths: 0, forms: 0 };
      let fill = "#000000";
      let stroke = "#000000";
      list.fnArray.forEach((fn, at) => {
        const args = list.argsArray[at] as unknown[];
        if (fn === OPS.setFillRGBColor) fill = colorKey(args.length === 1 ? args[0] : args);
        else if (fn === OPS.setStrokeRGBColor) stroke = colorKey(args.length === 1 ? args[0] : args);
        else if (fn === OPS.setGState) {
          const entries = (args[0] as [string, unknown][]).filter(([key]) => key === "BM" || key === "ca" || key === "CA");
          if (entries.length > 0) states.add(entries.map(([key, value]) => `${key}=${String(value)}`).sort().join(" "));
        } else if (fn === OPS.paintFormXObjectBegin) counts.forms += 1;
        else if (IMAGES.has(fn)) counts.images += 1;
        else if (TEXTS.has(fn)) textFills.add(fill);
        else if (fn === OPS.constructPath || FILLING.has(fn) || STROKING.has(fn)) {
          const paint = fn === OPS.constructPath ? (args[0] as number) : fn;
          if (FILLING.has(paint)) {
            counts.filledPaths += 1;
            fills.add(fill);
          }
          if (STROKING.has(paint)) {
            counts.strokedPaths += 1;
            strokes.add(stroke);
          }
        }
      });
      drawings.push({ page: index, textFills: [...textFills].sort(), fills: [...fills].sort(), strokes: [...strokes].sort(), states: [...states].sort(), ...counts });
    }
    return drawings;
  });
}

type Matrix = [number, number, number, number, number, number];
type DrawnPath = { paint: "fill" | "stroke" | "fillStroke"; points: number; bbox: [number, number, number, number]; lineWidth: number };

function multiply(m: Matrix, n: Matrix): Matrix {
  return [m[0] * n[0] + m[2] * n[1], m[1] * n[0] + m[3] * n[1], m[0] * n[2] + m[2] * n[3], m[1] * n[2] + m[3] * n[3], m[0] * n[4] + m[2] * n[5] + m[4], m[1] * n[4] + m[3] * n[5] + m[5]];
}

function pathPoints(data: ArrayLike<number>): [number, number][] {
  const points: [number, number][] = [];
  let at = 0;
  while (at < data.length) {
    const op = data[at];
    at += 1;
    const count = op === 0 || op === 1 ? 1 : op === 2 ? 3 : op === 3 ? 2 : 0;
    for (let index = 0; index < count; index += 1) {
      points.push([data[at], data[at + 1]]);
      at += 2;
    }
  }
  return points;
}

async function paths(pdf: string): Promise<DrawnPath[][]> {
  return withPdf(pdf, async (pdfDocument) => {
    const pages: DrawnPath[][] = [];
    for (let index = 1; index <= pdfDocument.numPages; index += 1) {
      const list = await (await pdfDocument.getPage(index)).getOperatorList();
      const drawn: DrawnPath[] = [];
      const stack: { matrix: Matrix; lineWidth: number }[] = [];
      let matrix: Matrix = [1, 0, 0, 1, 0, 0];
      let lineWidth = 1;
      list.fnArray.forEach((fn, at) => {
        const args = list.argsArray[at] as unknown[];
        if (fn === OPS.save || fn === OPS.paintFormXObjectBegin) {
          stack.push({ matrix, lineWidth });
          if (fn === OPS.paintFormXObjectBegin && args[0]) matrix = multiply(matrix, Array.from(args[0] as ArrayLike<number>) as Matrix);
        } else if (fn === OPS.restore || fn === OPS.paintFormXObjectEnd) {
          const top = stack.pop();
          if (top) ({ matrix, lineWidth } = top);
        } else if (fn === OPS.transform) matrix = multiply(matrix, args as Matrix);
        else if (fn === OPS.setLineWidth) lineWidth = args[0] as number;
        else if (fn === OPS.setGState) {
          const width = (args[0] as [string, unknown][]).find(([key]) => key === "LW");
          if (width) lineWidth = width[1] as number;
        } else if (fn === OPS.constructPath) {
          const paint = args[0] as number;
          const filling = FILLING.has(paint);
          const stroking = STROKING.has(paint);
          if (!filling && !stroking) return;
          const data = (args[1] as ArrayLike<number>[])[0];
          const points = pathPoints(data).map(([x, y]) => [(matrix[0] * x + matrix[2] * y + matrix[4]) / POINTS_PER_MM, (matrix[1] * x + matrix[3] * y + matrix[5]) / POINTS_PER_MM]);
          if (points.length === 0) return;
          const xs = points.map(([x]) => x);
          const ys = points.map(([, y]) => y);
          const scale = Math.sqrt(Math.abs(matrix[0] * matrix[3] - matrix[1] * matrix[2])) / POINTS_PER_MM;
          drawn.push({ paint: filling && stroking ? "fillStroke" : filling ? "fill" : "stroke", points: points.length, bbox: [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)], lineWidth: lineWidth * scale });
        }
      });
      pages.push(drawn);
    }
    return pages;
  });
}

declare global {
  interface Window {
    omstrPdfCheck: { raster: typeof raster; rasterWithoutText: typeof rasterWithoutText; text: typeof text; textWithFonts: typeof textWithFonts; paths: typeof paths; pages: typeof pages; drawing: typeof drawing };
  }
}

window.omstrPdfCheck = { raster, rasterWithoutText, text, textWithFonts, paths, pages, drawing };
status.textContent = "準備ができました";
status.dataset.ready = "true";
