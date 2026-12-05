import { runInWorker } from "./runInWorker";
import { DEFAULT_IMAGE_PIXELS_PER_MILLIMETRE, type AffineFields, type OpenedUnderlay, type UnderlayPlacing, type UnderlaySourceKind } from "./protocol";

export const DEFAULT_PDF_PIXELS_PER_MM = 12;
export const UNDERLAY_PIXEL_LIMIT = 16 * 1024 * 1024;
export { DEFAULT_IMAGE_PIXELS_PER_MILLIMETRE };

export type UnderlayOpenRequest = {
  bytes: ArrayBuffer;
  kind: UnderlaySourceKind;
  pdfPage: number;
  pixelsPerMillimetre: number | null;
  toReference: AffineFields;
  placing?: UnderlayPlacing | null;
  tileLimit: number;
  pixelLimit?: number;
  pdfPixelsPerMm?: number;
};

export function openUnderlay(request: UnderlayOpenRequest): Promise<OpenedUnderlay> {
  return runInWorker(
    "openUnderlay",
    {
      ...request,
      placing: request.placing ?? null,
      pixelLimit: request.pixelLimit ?? UNDERLAY_PIXEL_LIMIT,
      pdfPixelsPerMm: request.pdfPixelsPerMm ?? DEFAULT_PDF_PIXELS_PER_MM,
    },
    [request.bytes],
  );
}

export async function contentHash(bytes: ArrayBuffer): Promise<string> {
  const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
  return `sha256:${Array.from(digest, (byte) => byte.toString(16).padStart(2, "0")).join("")}`;
}
