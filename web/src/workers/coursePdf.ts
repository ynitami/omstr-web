import { CoursePdfWork, underlay_pdf_page_box } from "../pkg/omstr_wasm.js";
import type { CoursePdfRequest, HeavyTaskResult, PdfTarget, PdfUnderlaySource, RectFields, WrittenCoursePdf } from "../heavy/protocol";
import { renderPdfTiles } from "./pdfPages";
import { decodeImage } from "./underlayRaster";

const MILLIMETRES_PER_POINT = 25.4 / 72;
const PDF_RASTER_TILE_LIMIT = 4096;

const PNG_SIGNATURE = [0x89, 0x50, 0x4e, 0x47];

const isPng = (bytes: Uint8Array) => PNG_SIGNATURE.every((value, index) => bytes[index] === value);

async function rgbaOf(bytes: Uint8Array): Promise<{ width: number; height: number; rgba: Uint8Array }> {
  const bitmap = await decodeImage(bytes.slice().buffer, { premultiplyAlpha: "none" });
  try {
    const canvas = new OffscreenCanvas(bitmap.width, bitmap.height);
    const context = canvas.getContext("2d")!;
    context.drawImage(bitmap, 0, 0);
    const data = context.getImageData(0, 0, bitmap.width, bitmap.height).data;
    return { width: bitmap.width, height: bitmap.height, rgba: new Uint8Array(data.buffer, data.byteOffset, data.byteLength) };
  } finally {
    bitmap.close();
  }
}

async function pdfPageRaster(bytes: Uint8Array, pageIndex: number): Promise<{ width: number; height: number; rgba: Uint8Array; mediaBox: RectFields }> {
  const box = underlay_pdf_page_box(bytes, pageIndex);
  const mediaBox: RectFields = [box[0], box[1], box[2], box[3]];
  const pixelsPerPoint = CoursePdfWork.pdf_raster_pixels_per_millimetre() * MILLIMETRES_PER_POINT;
  const width = Math.max(1, Math.round((mediaBox[2] - mediaBox[0]) * pixelsPerPoint));
  const height = Math.max(1, Math.round((mediaBox[3] - mediaBox[1]) * pixelsPerPoint));
  const tiles = await renderPdfTiles(bytes.slice().buffer, pageIndex, mediaBox, { width, height }, PDF_RASTER_TILE_LIMIT);
  const canvas = new OffscreenCanvas(width, height);
  const context = canvas.getContext("2d")!;
  for (const tile of tiles) {
    context.drawImage(tile.bitmap, tile.x, tile.y);
    tile.bitmap.close();
  }
  const data = context.getImageData(0, 0, width, height).data;
  return { width, height, rgba: new Uint8Array(data.buffer, data.byteOffset, data.byteLength), mediaBox };
}

async function addPdf(work: CoursePdfWork, source: PdfUnderlaySource): Promise<void> {
  if (work.add_pdf(source.id, source.bytes)) return;
  const raster = await pdfPageRaster(source.bytes, work.pdf_page_index(source.id));
  work.add_pdf_raster(source.id, raster.width, raster.height, raster.rgba, new Float64Array(raster.mediaBox));
}

function write(work: CoursePdfWork, target: PdfTarget) {
  switch (target.kind) {
    case "course":
      return work.course_pdf(target.course);
    case "everyCourse":
      return work.every_course_zip(target.name);
    case "sheet":
      return work.sheet_pdf(target.sheet);
    case "sheets":
      return work.sheets_zip(target.sheets, target.name);
    case "descriptions":
      return work.descriptions_pdf();
    case "assignment":
      return work.assignment_pdf(target.competitionClass);
  }
}

async function addUnderlay(work: CoursePdfWork, source: PdfUnderlaySource): Promise<void> {
  if (source.kind === "ocad") return work.add_ocad(source.id, source.bytes);
  if (source.kind === "pdf") return addPdf(work, source);
  if (isPng(source.bytes)) return work.add_png(source.id, source.bytes);
  const { width, height, rgba } = await rgbaOf(source.bytes);
  work.add_rgba(source.id, width, height, rgba);
}

export async function writtenCoursePdf(input: CoursePdfRequest): Promise<WrittenCoursePdf> {
  const work = new CoursePdfWork(input.projectJson, input.fonts?.regular, input.fonts?.bold);
  try {
    for (const source of input.underlays) await addUnderlay(work, source);
    const written = write(work, input.target);
    try {
      return { bytes: written.take_bytes(), name: written.name(), notice: written.notice() ?? null };
    } finally {
      written.free();
    }
  } finally {
    work.free();
  }
}

export async function writeCoursePdf(input: CoursePdfRequest): Promise<HeavyTaskResult<"writeCoursePdf">> {
  const output = await writtenCoursePdf(input);
  return { output, transfer: [output.bytes.buffer] };
}
