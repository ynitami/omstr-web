import type { Page } from "@playwright/test";
import type { RgbaImage } from "./png.ts";

export type CssRect = { left: number; top: number; width: number; height: number };

export async function overlayPixels(pane: Page, rect: CssRect, pixelsPerCssPixel: "css" | "backing"): Promise<RgbaImage> {
  const pixels = await pane.evaluate(
    ({ rect, perCss }) => {
      const overlay = document.querySelector<HTMLCanvasElement>('[data-testid="map-overlay"]')!;
      const ratio = overlay.width / overlay.getBoundingClientRect().width;
      const rowLength = Math.round(rect.width * ratio);
      const rows = Math.round(rect.height * ratio);
      const backing = overlay.getContext("2d")!.getImageData(Math.round(rect.left * ratio), Math.round(rect.top * ratio), rowLength, rows).data;
      const step = perCss === "css" ? Math.round(ratio) : 1;
      const width = Math.floor(rowLength / step);
      const height = Math.floor(rows / step);
      const out = new Uint8Array(width * height * 4);
      for (let y = 0; y < height; y++) {
        for (let x = 0; x < width; x++) {
          const sums = [0, 0, 0];
          for (let dy = 0; dy < step; dy++) {
            for (let dx = 0; dx < step; dx++) {
              const offset = ((y * step + dy) * rowLength + x * step + dx) * 4;
              const alpha = backing[offset + 3] / 255;
              for (let channel = 0; channel < 3; channel++) sums[channel] += backing[offset + channel] * alpha + 255 * (1 - alpha);
            }
          }
          const at = (y * width + x) * 4;
          for (let channel = 0; channel < 3; channel++) out[at + channel] = Math.round(sums[channel] / (step * step));
          out[at + 3] = 255;
        }
      }
      let binary = "";
      for (let start = 0; start < out.length; start += 0x8000) binary += String.fromCharCode(...out.subarray(start, start + 0x8000));
      return { width, height, pixels: btoa(binary) };
    },
    { rect, perCss: pixelsPerCssPixel },
  );
  return { width: pixels.width, height: pixels.height, data: new Uint8Array(Buffer.from(pixels.pixels, "base64")) };
}
