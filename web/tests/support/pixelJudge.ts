import type { RgbaImage } from "./png.ts";

export type Judgement = { rate: number; edgeFreeRate: number; blockRate: number };

export const PIXEL_TOLERANCE = 16;
export const BLOCK = 8;
export const WEBGL_PIXEL_THRESHOLD = 0.03;
export const EDGE_FREE_THRESHOLD = 0.001;
export const BLOCK_THRESHOLD = 0.005;

export function pixelDiffers(a: Uint8Array, b: Uint8Array, offset: number) {
  for (let channel = 0; channel < 3; channel++) {
    if (Math.abs(a[offset + channel] - b[offset + channel]) > PIXEL_TOLERANCE) return true;
  }
  return false;
}

function sameColor(data: Uint8Array, a: number, b: number) {
  return data[a] === data[b] && data[a + 1] === data[b + 1] && data[a + 2] === data[b + 2];
}

export function isFlatAround(reference: RgbaImage, x: number, y: number) {
  const centre = (y * reference.width + x) * 4;
  for (let dy = -1; dy <= 1; dy++) {
    for (let dx = -1; dx <= 1; dx++) {
      const nx = x + dx;
      const ny = y + dy;
      if (nx < 0 || ny < 0 || nx >= reference.width || ny >= reference.height) continue;
      if (!sameColor(reference.data, centre, (ny * reference.width + nx) * 4)) return false;
    }
  }
  return true;
}

export function blockDiffers(reference: RgbaImage, picture: RgbaImage, bx: number, by: number) {
  const sums = [0, 0, 0, 0, 0, 0];
  for (let y = by * BLOCK; y < (by + 1) * BLOCK; y++) {
    for (let x = bx * BLOCK; x < (bx + 1) * BLOCK; x++) {
      const offset = (y * reference.width + x) * 4;
      for (let channel = 0; channel < 3; channel++) {
        sums[channel] += reference.data[offset + channel];
        sums[3 + channel] += picture.data[offset + channel];
      }
    }
  }
  const area = BLOCK * BLOCK;
  return [0, 1, 2].some((channel) => Math.abs(sums[channel] - sums[3 + channel]) / area > PIXEL_TOLERANCE);
}

export function judge(reference: RgbaImage, picture: RgbaImage): Judgement & { mask: Uint8Array } {
  const pixels = reference.width * reference.height;
  const mask = new Uint8Array(pixels);
  let differing = 0;
  let edgeFree = 0;
  for (let y = 0; y < reference.height; y++) {
    for (let x = 0; x < reference.width; x++) {
      const index = y * reference.width + x;
      if (!pixelDiffers(reference.data, picture.data, index * 4)) continue;
      mask[index] = 1;
      differing++;
      if (isFlatAround(reference, x, y)) edgeFree++;
    }
  }
  const columns = reference.width / BLOCK;
  const rows = reference.height / BLOCK;
  let blocks = 0;
  for (let by = 0; by < rows; by++) for (let bx = 0; bx < columns; bx++) if (blockDiffers(reference, picture, bx, by)) blocks++;
  return { rate: differing / pixels, edgeFreeRate: edgeFree / pixels, blockRate: blocks / (columns * rows), mask };
}

export function fails(judgement: Judgement, threshold = WEBGL_PIXEL_THRESHOLD) {
  return judgement.rate > threshold || judgement.edgeFreeRate > EDGE_FREE_THRESHOLD || judgement.blockRate > BLOCK_THRESHOLD;
}

export function summary(judgement: Judgement): Judgement {
  return { rate: judgement.rate, edgeFreeRate: judgement.edgeFreeRate, blockRate: judgement.blockRate };
}
