import { resolve } from "node:path";
import { expect, type Locator, type Page } from "@playwright/test";
import { screensDir } from "./environment.ts";

export async function takeScreen(page: Page, name: string, ...shown: Locator[]): Promise<void> {
  const viewport = await page.evaluate(() => ({ width: window.innerWidth, height: window.innerHeight }));
  for (const locator of shown) {
    const box = await locator.boundingBox();
    expect(box, `${name} に写す物がある`).not.toBeNull();
    expect(box!.x, `${name} の左端が画面の中`).toBeGreaterThanOrEqual(-0.5);
    expect(box!.y, `${name} の上端が画面の中`).toBeGreaterThanOrEqual(-0.5);
    expect(box!.x + box!.width, `${name} の右端が画面の中`).toBeLessThanOrEqual(viewport.width + 0.5);
    expect(box!.y + box!.height, `${name} の下端が画面の中`).toBeLessThanOrEqual(viewport.height + 0.5);
  }
  await page.screenshot({ path: resolve(screensDir, `${name}.png`) });
}
