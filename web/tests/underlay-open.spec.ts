import { createHash } from "node:crypto";
import { mkdirSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { repositoryRoot, screensDir, urls } from "./support/environment.ts";
import { collectPageProblems } from "./support/pageProblems.ts";
import { A1_POINTS, largeLinePdf } from "./support/largePdf.ts";

const folder = resolve(repositoryRoot, "fixtures/underlay");
const map = resolve(repositoryRoot, "fixtures/ocad/synthetic-without-text.ocd");
const readResolution: Record<string, number | null> = JSON.parse(readFileSync(resolve(folder, "dpi.json"), "utf8")).read_pixels_per_millimetre;

async function openVertical(page: Page) {
  await page.goto(`${urls.devWithoutMaps}/vertical.html`);
  await page.getByTestId("map-file").setInputFiles(map);
  await expect(page.getByTestId("map-name")).toHaveText("synthetic-without-text.ocd");
}

async function openUnderlay(page: Page, file: string) {
  await page.getByTestId("underlay-file").setInputFiles(resolve(folder, file));
  await expect(page.getByTestId("underlay-name")).toHaveText(file);
  await expect(page.getByTestId("underlay-status")).toContainText("開きました");
}

function mapCentre(extent: string) {
  const [minX, minY, maxX, maxY] = extent.split(",").map(Number);
  return [(minX + maxX) / 2, (minY + maxY) / 2];
}

test("下絵の内容の hash は sha256: と小文字の 16 進で、変換した計画と同じ形になる", async ({ page }) => {
  const problems = collectPageProblems(page);
  await openVertical(page);
  await openUnderlay(page, "image-b.jpg");
  const expected = `sha256:${createHash("sha256").update(readFileSync(resolve(folder, "image-b.jpg"))).digest("hex")}`;
  await expect(page.getByTestId("underlay-status")).toHaveAttribute("data-hash", expected);
  expect(problems).toEqual([]);
});

test("縦通しで開いた下絵は、地図の範囲の中央に、読めた解像度か 300 dpi で置かれ、薄くと白黒を変えられる", async ({ page, browserName }) => {
  const problems = collectPageProblems(page);
  await openVertical(page);
  const centre = mapCentre((await page.getByTestId("map-canvas").getAttribute("data-extent"))!);
  for (const [file, expected] of [
    ["image-a.png", readResolution["image-a.png"]],
    ["dpi-png-unit0.png", 300 / 25.4],
  ] as const) {
    await openUnderlay(page, file);
    expect(readResolution[file] === null).toBe(file === "dpi-png-unit0.png");
    expect(Number(await page.getByTestId("underlay-resolution").getAttribute("data-pixels-per-millimetre"))).toBe(expected);
    const [minX, minY, maxX, maxY] = (await page.getByTestId("underlay-extent").getAttribute("data-reference-bounds"))!.split(",").map(Number);
    expect(Math.abs((minX + maxX) / 2 - centre[0])).toBeLessThan(1e-9);
    expect(Math.abs((minY + maxY) / 2 - centre[1])).toBeLessThan(1e-9);
  }
  await openUnderlay(page, "pages.pdf");
  expect(await page.getByTestId("underlay-resolution").getAttribute("data-pixels-per-millimetre")).toBe("null");
  await page.getByTestId("underlay-dim").fill("40");
  await page.getByTestId("underlay-grayscale").check();
  await expect(page.getByTestId("underlay-dim-value")).toHaveText("40%");
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  mkdirSync(screensDir, { recursive: true });
  await page.screenshot({ path: resolve(screensDir, `${browserName}-vertical-underlay.png`) });
  expect(problems).toEqual([]);
});

test("縦通しで画素の上限を超える PDF を開くと、上限の中に縮めたことを画素の数と一緒に出す", async ({ page }) => {
  const problems = collectPageProblems(page);
  await openVertical(page);
  await page.getByTestId("underlay-file").setInputFiles({ name: "a1-lines.pdf", mimeType: "application/pdf", buffer: largeLinePdf(100) });
  await expect(page.getByTestId("underlay-name")).toHaveText("a1-lines.pdf", { timeout: 60_000 });
  const status = (await page.getByTestId("underlay-status").textContent()) ?? "";
  const shrunk = status.match(/^画素が多すぎるので、(\d+)×(\d+) 画素に縮めて描きました$/);
  expect(shrunk, status).not.toBeNull();
  const [width, height] = [Number(shrunk![1]), Number(shrunk![2])];
  expect(width * height).toBeLessThanOrEqual(16 * 1024 * 1024);
  expect(Math.abs(width / height - A1_POINTS.width / A1_POINTS.height)).toBeLessThan(2 / width);
  expect(problems).toEqual([]);
});

test("縦通しで PDF・PNG・JPEG・TIFF でないファイルを下絵に選ぶと、開けない理由を出す", async ({ page }) => {
  const problems = collectPageProblems(page);
  await openVertical(page);
  await page.getByTestId("underlay-file").setInputFiles(map);
  await expect(page.getByTestId("underlay-status")).toHaveText("下絵を開けませんでした（PDF・PNG・JPEG・TIFF のどれでもありません）");
  expect(problems).toEqual([]);
});
