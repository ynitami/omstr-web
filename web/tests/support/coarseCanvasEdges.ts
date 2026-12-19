import { test } from "@playwright/test";

export const COARSE_CANVAS_EDGES = "Linux の WebKit は画面の canvas の縁を粗い段の濃さで描くので、この画素の比べは Mac の WebKit と Linux の Chromium で代える";

export function comparesScreenCanvasPixels(browserName: string): boolean {
  return !(process.platform === "linux" && browserName === "webkit");
}

export function expectScreenCanvasPixels(browserName: string, compare: () => void): void {
  if (comparesScreenCanvasPixels(browserName)) {
    compare();
    return;
  }
  test.info().annotations.push({ type: "画素の比べを飛ばした", description: COARSE_CANVAS_EDGES });
}
