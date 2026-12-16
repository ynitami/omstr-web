import { CoursePdfWork } from "../pkg/omstr_wasm.js";
import type { CoursePdfRequest, HeavyTaskResult, PdfUnderlaySource } from "../heavy/protocol";
import { decodeImage } from "./underlayRaster";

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

async function addUnderlay(work: CoursePdfWork, source: PdfUnderlaySource): Promise<void> {
  if (source.kind === "ocad") return work.add_ocad(source.id, source.bytes);
  if (isPng(source.bytes)) return work.add_png(source.id, source.bytes);
  const { width, height, rgba } = await rgbaOf(source.bytes);
  work.add_rgba(source.id, width, height, rgba);
}

export async function writeCoursePdf(input: CoursePdfRequest): Promise<HeavyTaskResult<"writeCoursePdf">> {
  const work = new CoursePdfWork(input.projectJson, input.fonts?.regular, input.fonts?.bold);
  try {
    for (const source of input.underlays) await addUnderlay(work, source);
    const written = input.target.kind === "course" ? work.course_pdf(input.target.course) : work.every_course_zip(input.target.name);
    try {
      const output = { bytes: written.take_bytes(), name: written.name(), notice: written.notice() ?? null };
      return { output, transfer: [output.bytes.buffer] };
    } finally {
      written.free();
    }
  } finally {
    work.free();
  }
}
