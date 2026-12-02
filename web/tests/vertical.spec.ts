import { mkdirSync, readFileSync, statSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type BrowserContext, type Page } from "@playwright/test";
import { repositoryRoot, screensDir, testOutDir, urls } from "./support/environment.ts";
import { collectPageProblems } from "./support/pageProblems.ts";
import { freshProfileDir, launchDesktopPersistentContext, probeOpfs } from "./support/storageProbe.ts";

const syntheticMap = resolve(repositoryRoot, "fixtures/ocad/synthetic-with-text.ocd");
const syntheticMapName = "synthetic-with-text.ocd";
const syntheticObjectCount = "12";
const placements = [
  { fx: 0.3, fy: 0.3 },
  { fx: 0.7, fy: 0.4 },
  { fx: 0.5, fy: 0.75 },
];

type ShownCourse = { mapName: string; objectCount: string; controls: { x: number; y: number }[] };

async function shownCourse(page: Page): Promise<ShownCourse> {
  const items = page.getByTestId("control-list").locator("li");
  const controls = [];
  for (const item of await items.all()) {
    controls.push({ x: Number(await item.getAttribute("data-x")), y: Number(await item.getAttribute("data-y")) });
  }
  return {
    mapName: (await page.getByTestId("map-name").textContent()) ?? "",
    objectCount: (await page.getByTestId("object-count").textContent()) ?? "",
    controls,
  };
}

async function screenshot(page: Page, browserName: string, step: string) {
  mkdirSync(screensDir, { recursive: true });
  await page.screenshot({ path: resolve(screensDir, `${browserName}-vertical-${step}.png`) });
}

async function reopenFromSavedList(page: Page) {
  const saved = page.getByTestId("saved-list").getByRole("button", { name: new RegExp(syntheticMapName) });
  await expect(saved).toHaveCount(1);
  await saved.click();
  await expect(page.getByTestId("object-count")).toHaveText(syntheticObjectCount);
  await expect(page.getByTestId("storage-status")).toContainText("端末から開きました");
}

async function savedPrototypeFiles(page: Page) {
  return page.evaluate(async () => {
    const root = await navigator.storage.getDirectory();
    const folder = await root.getDirectoryHandle("v-prototype");
    const found: { entry: string; file: string; size: number }[] = [];
    for await (const [entry, handle] of folder.entries()) {
      if (handle.kind !== "directory") continue;
      for await (const [file, child] of (handle as FileSystemDirectoryHandle).entries()) {
        if (child.kind === "file") found.push({ entry, file, size: (await (child as FileSystemFileHandle).getFile()).size });
      }
    }
    return found.sort((a, b) => a.file.localeCompare(b.file));
  });
}

test("縦通し: 入口から試作を開き、置いて保存し、開き直して書き出す", async ({ playwright, browserName }) => {
  const userDataDir = freshProfileDir(`vertical-${browserName}`);
  const browserType = playwright[browserName];
  let context: BrowserContext = await launchDesktopPersistentContext(browserType, browserName, userDataDir);
  try {
    let page = context.pages()[0] ?? (await context.newPage());
    await page.goto(`${urls.preview}/`);
    const opfs = await probeOpfs(page);
    test.skip(
      !(opfs.getDirectory.ok && opfs.createWritable.ok),
      `この持続するコンテキストで OPFS か createWritable が動かない（${JSON.stringify(opfs)}）。下調べの記録は ${resolve(testOutDir, `storage-probe-${browserName}-persistent.json`)}`,
    );

    const problems = collectPageProblems(page);
    await page.getByTestId("vertical-link").click();
    await expect(page).toHaveURL(/\/vertical(\.html)?$/);
    await expect(page.getByRole("heading", { level: 1 })).toContainText("試作");

    await page.getByTestId("map-file").setInputFiles(syntheticMap);
    await expect(page.getByTestId("object-count")).toHaveText(syntheticObjectCount);
    await expect(page.getByTestId("map-name")).toHaveText(syntheticMapName);
    expect(Number(await page.getByTestId("layer-count").textContent())).toBeGreaterThan(0);
    await screenshot(page, browserName, "opened");

    const box = await page.getByTestId("course-canvas").boundingBox();
    if (!box) throw new Error("地図の canvas が画面に無い");
    for (const { fx, fy } of placements) {
      await page.mouse.click(box.x + box.width * fx, box.y + box.height * fy);
    }
    await expect(page.getByTestId("control-count")).toHaveText(String(placements.length));
    await expect(page.getByTestId("leg-count")).toHaveText(String(placements.length - 1));
    const placed = await shownCourse(page);
    expect(placed.controls).toHaveLength(placements.length);
    expect(placed.controls[0].x).toBeLessThan(placed.controls[1].x);
    expect(placed.controls[2].y).toBeLessThan(placed.controls[0].y);
    await screenshot(page, browserName, "placed");

    await page.getByTestId("save-button").click();
    await expect(page.getByTestId("storage-status")).toContainText("端末に保存しました");
    await expect(page.getByTestId("persist-result")).toHaveText(/^(許可された（true）|許可されなかった（false）)$/);
    const files = await savedPrototypeFiles(page);
    expect(files.map(({ file }) => file)).toEqual(["course.json", "map.ocd"]);
    expect(files.find(({ file }) => file === "map.ocd")?.size).toBe(statSync(syntheticMap).size);

    const downloadEvent = page.waitForEvent("download");
    await page.getByTestId("export-button").click();
    const download = await downloadEvent;
    expect(download.suggestedFilename()).toMatch(/\.v-prototype\.json$/);
    const exported = JSON.parse(readFileSync(await download.path(), "utf8"));
    expect(exported).toEqual({
      format: "omstr-v-prototype",
      mapName: syntheticMapName,
      mapByteLength: statSync(syntheticMap).size,
      controls: placed.controls.map((control, index) => ({ order: index + 1, ...control })),
    });

    await page.reload();
    await reopenFromSavedList(page);
    expect(await shownCourse(page)).toEqual(placed);
    await expect(page.getByTestId("leg-count")).toHaveText(String(placements.length - 1));
    await screenshot(page, browserName, "reopened");
    expect(problems).toEqual([]);

    await context.close();
    context = await launchDesktopPersistentContext(browserType, browserName, userDataDir);
    page = context.pages()[0] ?? (await context.newPage());
    await page.goto(`${urls.preview}/vertical.html`);
    await reopenFromSavedList(page);
    expect(await shownCourse(page)).toEqual(placed);
  } finally {
    await context.close();
  }
});
