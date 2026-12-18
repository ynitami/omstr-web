import init, { underlay_pdf_page_box } from "../pkg/omstr_wasm.js";
import type { HeavyTaskResult, PaperPictureRequest, RectFields } from "../heavy/protocol";
import { writtenCoursePdf } from "./coursePdf";
import { renderPdfTiles } from "./pdfPages";

const MILLIMETRES_PER_POINT = 25.4 / 72;
const PAPER_TILE_LIMIT = 4096;

export async function paperPicture(input: PaperPictureRequest): Promise<HeavyTaskResult<"paperPicture">> {
  if (input.holdMs > 0) await new Promise((resolve) => setTimeout(resolve, input.holdMs));
  const started = performance.now();
  const { bytes } = await writtenCoursePdf(input.pdf);
  const written = performance.now();
  const box = underlay_pdf_page_box(bytes, 0);
  const mediaBox: RectFields = [box[0], box[1], box[2], box[3]];
  const width = Math.max(1, Math.round((mediaBox[2] - mediaBox[0]) * MILLIMETRES_PER_POINT * input.pixelsPerMillimetre));
  const height = Math.max(1, Math.round((mediaBox[3] - mediaBox[1]) * MILLIMETRES_PER_POINT * input.pixelsPerMillimetre));
  const tiles = await renderPdfTiles(bytes.slice().buffer, 0, mediaBox, { width, height }, PAPER_TILE_LIMIT);
  const canvas = new OffscreenCanvas(width, height);
  const context = canvas.getContext("2d")!;
  for (const tile of tiles) {
    context.drawImage(tile.bitmap, tile.x, tile.y);
    tile.bitmap.close();
  }
  const bitmap = canvas.transferToImageBitmap();
  const wasm = await init();
  const output = { bitmap, pixelsPerMillimetre: input.pixelsPerMillimetre, timings: { pdfMs: written - started, rasterMs: performance.now() - written }, wasmMemoryBytes: wasm.memory.buffer.byteLength };
  return { output, transfer: [bitmap] };
}
