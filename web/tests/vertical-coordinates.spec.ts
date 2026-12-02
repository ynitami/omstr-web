import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { repositoryRoot, urls } from "./support/environment.ts";
import { collectPageProblems } from "./support/pageProblems.ts";
import { probeOpfs } from "./support/storageProbe.ts";

const syntheticMap = resolve(repositoryRoot, "fixtures/ocad/synthetic-with-text.ocd");

const extentOfSyntheticObjects = { minX: 5, minY: 3, maxX: 98, maxY: 97 };
const fitMargin = 0.95;
const pointSymbolObjects = [
  { label: "回していない点記号", x: 52, y: 82 },
  { label: "45° 回した点記号", x: 20, y: 52 },
];
const toleranceMm = 0.5;

async function screenPointOf(page: Page, mapX: number, mapY: number) {
  const box = await page.getByTestId("course-canvas").boundingBox();
  if (!box) throw new Error("地図の canvas が画面に無い");
  const dpr = await page.evaluate(() => window.devicePixelRatio);
  const widthDevice = Math.round(box.width * dpr);
  const heightDevice = Math.round(box.height * dpr);
  const { minX, minY, maxX, maxY } = extentOfSyntheticObjects;
  const pxPerMm = Math.min(widthDevice / (maxX - minX), heightDevice / (maxY - minY)) * fitMargin;
  const centerX = (minX + maxX) / 2;
  const centerY = (minY + maxY) / 2;
  return {
    x: box.x + (widthDevice / 2 + (mapX - centerX) * pxPerMm) / dpr,
    y: box.y + (heightDevice / 2 - (mapY - centerY) * pxPerMm) / dpr,
  };
}

test("地図の既知の点をクリックすると、その OCAD の座標にコントロールが置かれる", async ({ page, browserName }) => {
  const problems = collectPageProblems(page);
  await page.goto(`${urls.preview}/vertical.html`);
  await page.getByTestId("map-file").setInputFiles(syntheticMap);
  await expect(page.getByTestId("object-count")).toHaveText("12");

  expect(await page.evaluate(() => window.devicePixelRatio)).toBe(browserName === "webkit" ? 2 : 1);
  const shownExtent = (await page.getByTestId("map-canvas").getAttribute("data-extent"))?.split(",").map(Number);
  const { minX, minY, maxX, maxY } = extentOfSyntheticObjects;
  expect(shownExtent).toHaveLength(4);
  shownExtent!.forEach((value, index) => expect(value).toBeCloseTo([minX, minY, maxX, maxY][index], 4));

  for (const [index, known] of pointSymbolObjects.entries()) {
    const target = await screenPointOf(page, known.x, known.y);
    await page.mouse.click(target.x, target.y);
    const placed = page.getByTestId("control-list").locator("li").nth(index);
    await expect(placed).toBeVisible();
    const x = Number(await placed.getAttribute("data-x"));
    const y = Number(await placed.getAttribute("data-y"));
    expect(Math.hypot(x - known.x, y - known.y), `${known.label}（${x}, ${y}）`).toBeLessThanOrEqual(toleranceMm);
  }
  await expect(page.getByTestId("leg-count")).toHaveText("1");
  expect(problems).toEqual([]);
});

test("OPFS が使えないコンテキストでは、保存の場所に使えない理由を出し、地図とコースはそのまま使える", async ({ page }) => {
  await page.goto(`${urls.preview}/vertical.html`);
  const opfs = await probeOpfs(page);
  const status = page.getByTestId("storage-status");

  if (opfs.getDirectory.ok) {
    await expect(status).not.toHaveAttribute("data-unavailable");
    await expect(status).not.toContainText("使えません");
  } else {
    await expect(status).toHaveAttribute("data-unavailable", "true");
    await expect(status).toContainText("使えません");
    await expect(status).toContainText(opfs.getDirectory.error!.split(":")[0]);
  }

  await page.getByTestId("map-file").setInputFiles(syntheticMap);
  await expect(page.getByTestId("object-count")).toHaveText("12");
  await expect(page.getByTestId("save-button")).toBeEnabled({ enabled: opfs.getDirectory.ok });
  await expect(page.getByTestId("export-button")).toBeEnabled();
});
