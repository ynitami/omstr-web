import { AnnotationMode, getDocument, PDFWorker, type PDFPageProxy } from "pdfjs-dist";
import pdfWorkerUrl from "pdfjs-dist/build/pdf.worker.min.mjs?url";
import jbig2Url from "pdfjs-dist/wasm/jbig2.wasm?url";
import openjpegUrl from "pdfjs-dist/wasm/openjpeg.wasm?url";
import qcmsUrl from "pdfjs-dist/wasm/qcms_bg.wasm?url";
import type { RectFields, UnderlayTile } from "../heavy/protocol";
import { drawTiles } from "./underlayRaster";

const BUNDLED_WASM: Record<string, string> = {
  "jbig2.wasm": jbig2Url,
  "openjpeg.wasm": openjpegUrl,
  "qcms_bg.wasm": qcmsUrl,
};

type RenderParameters = Parameters<PDFPageProxy["render"]>[0];

type CanvasPair = { canvas: OffscreenCanvas | null; context: OffscreenCanvasRenderingContext2D | null };

class OffscreenCanvasFactory {
  constructor(_options: unknown) {}

  create(width: number, height: number): CanvasPair {
    const canvas = new OffscreenCanvas(width, height);
    return { canvas, context: canvas.getContext("2d", { willReadFrequently: true }) };
  }

  reset(pair: CanvasPair, width: number, height: number) {
    if (!pair.canvas) throw new Error("画布がありません");
    pair.canvas.width = width;
    pair.canvas.height = height;
  }

  destroy(pair: CanvasPair) {
    if (pair.canvas) pair.canvas.width = pair.canvas.height = 0;
    pair.canvas = null;
    pair.context = null;
  }
}

class WithoutSvgFilters {
  constructor(_options: unknown) {}
  addFilter() {
    return "none";
  }
  addHCMFilter() {
    return "none";
  }
  addAlphaFilter() {
    return "none";
  }
  addLuminosityFilter() {
    return "none";
  }
  addKnockoutFilter() {
    return "none";
  }
  addHighlightHCMFilter() {
    return "none";
  }
  addSelectionHCMFilter() {
    return "none";
  }
  addSelectionFilter() {
    return "none";
  }
  createSelectionStyle() {
    return null;
  }
  destroy() {}
}

class BundledBinaryData {
  constructor(_options: unknown) {}

  async fetch({ kind, filename }: { kind: string; filename: string }): Promise<Uint8Array> {
    const url = kind === "wasmUrl" ? BUNDLED_WASM[filename] : undefined;
    if (!url) throw new Error(`PDF の部品の ${filename} は同梱していません`);
    const response = await fetch(url);
    if (!response.ok) throw new Error(`${filename} を取れませんでした（${response.status}）`);
    return new Uint8Array(await response.arrayBuffer());
  }
}

export async function renderPdfTiles(
  bytes: ArrayBuffer,
  pageIndex: number,
  mediaBoxPt: RectFields,
  raster: { width: number; height: number },
  tileLimit: number,
): Promise<UnderlayTile[]> {
  const parser = new Worker(pdfWorkerUrl, { type: "module", name: "omstr-pdf-parser" });
  const pdfWorker = new PDFWorker({ port: parser as unknown as null });
  const loading = getDocument({
    data: new Uint8Array(bytes),
    worker: pdfWorker,
    CanvasFactory: OffscreenCanvasFactory,
    FilterFactory: WithoutSvgFilters,
    BinaryDataFactory: BundledBinaryData,
    wasmUrl: "bundled/",
    disableFontFace: true,
    isOffscreenCanvasSupported: true,
    disableWorkerRendering: true,
    useWorkerFetch: false,
    useSystemFonts: false,
    enableXfa: false,
  });
  try {
    const document = await loading.promise;
    const page = await document.getPage(pageIndex + 1);
    const viewport = page.getViewport({ scale: 1 / page.userUnit, rotation: 0 });
    const [viewMinX, , , viewMaxY] = page.view;
    const [minX, minY, maxX, maxY] = mediaBoxPt;
    const scaleX = raster.width / (maxX - minX);
    const scaleY = raster.height / (maxY - minY);
    const tiles = await drawTiles(raster.width, raster.height, tileLimit, async (context, tile) => {
      await page.render({
        canvasContext: context as unknown as RenderParameters["canvasContext"],
        canvas: null,
        viewport,
        transform: [scaleX, 0, 0, scaleY, scaleX * (viewMinX - minX) - tile.x, scaleY * (maxY - viewMaxY) - tile.y],
        background: "rgba(0, 0, 0, 0)",
        annotationMode: AnnotationMode.DISABLE,
      }).promise;
    });
    page.cleanup();
    return tiles;
  } finally {
    await loading.destroy();
    pdfWorker.destroy();
    parser.terminate();
  }
}
