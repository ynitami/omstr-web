import { getDocument, GlobalWorkerOptions, type PDFDocumentProxy } from "pdfjs-dist";
import pdfWorkerUrl from "pdfjs-dist/build/pdf.worker.min.mjs?url";

GlobalWorkerOptions.workerSrc = pdfWorkerUrl;

type PaperRect = [number, number, number, number];
type RasterRequest = { pdf: string; page: number; pixelsPerMm: number; paper?: PaperRect };
type Raster = { width: number; height: number; pixels: string };
type TextItem = { page: number; text: string; transform: number[]; width: number; height: number; font: string };
type PageBox = { page: number; view: number[] };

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

async function pages(pdf: string): Promise<PageBox[]> {
  return withPdf(pdf, async (pdfDocument) => {
    const boxes: PageBox[] = [];
    for (let index = 1; index <= pdfDocument.numPages; index += 1) boxes.push({ page: index, view: (await pdfDocument.getPage(index)).view });
    return boxes;
  });
}

declare global {
  interface Window {
    omstrPdfCheck: { raster: typeof raster; text: typeof text; pages: typeof pages };
  }
}

window.omstrPdfCheck = { raster, text, pages };
status.textContent = "準備ができました";
status.dataset.ready = "true";
