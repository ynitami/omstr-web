import { createHash } from "node:crypto";
import { mkdirSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { repositoryRoot, screensDir } from "./support/environment.ts";
import { collectPageProblems } from "./support/pageProblems.ts";
import { A1_POINTS, largeLinePdf } from "./support/largePdf.ts";
import { committedProject, drawn, launchWithProject, mapState, mapView } from "./support/mapPage.ts";

const folder = resolve(repositoryRoot, "fixtures/underlay");
const map = resolve(repositoryRoot, "fixtures/ocad/synthetic-without-text.ocd");
const readResolution: Record<string, number | null> = JSON.parse(readFileSync(resolve(folder, "dpi.json"), "utf8")).read_pixels_per_millimetre;

type Stored = { relativePath: string; contentHash?: string; pixelsPerMillimetre?: number; extent: { minX: number; minY: number; maxX: number; maxY: number }; toReference: { tx: number; ty: number }; display: { dimPercent: number; grayscale: boolean } };

async function stored(page: Page): Promise<Stored[]> {
  return (JSON.parse(await committedProject(page)) as { event: { underlays: Stored[] } }).event.underlays;
}

async function addReferenceMap(page: Page) {
  await openUnderlay(page, { name: "synthetic-without-text.ocd", buffer: readFileSync(map) });
  await expect(page.getByTestId("underlay-row").first()).toContainText("基準");
}

async function openUnderlay(page: Page, file: { name: string; buffer: Buffer }, timeout = 15_000) {
  const before = (await mapState(page)).underlays.length;
  await page.getByTestId("underlay-file").setInputFiles({ ...file, mimeType: "application/octet-stream" });
  await expect(page.getByTestId("underlay-row").nth(before)).toContainText(file.name, { timeout });
  await expect.poll(async () => (await mapState(page)).underlays[before]?.status.kind, { timeout }).toBe("loaded");
  await drawn(page);
}

const fixture = (file: string) => ({ name: file, buffer: readFileSync(resolve(folder, file)) });

test("下絵の内容の hash は sha256: と小文字の 16 進で、変換した計画と同じ形になる", async ({ playwright, browserName }) => {
  const { window: projects, pane } = await launchWithProject(playwright, browserName, "underlay-open-hash");
  try {
    const problems = collectPageProblems(pane);
    await openUnderlay(pane, fixture("image-b.jpg"));
    const expected = `sha256:${createHash("sha256").update(readFileSync(resolve(folder, "image-b.jpg"))).digest("hex")}`;
    expect((await stored(pane))[0].contentHash).toBe(expected);
    expect(problems).toEqual([]);
  } finally {
    await projects.close();
  }
});

test("基準のあとに足した下絵は、画面の中心に、読めた解像度か 300 dpi で置かれ、薄くと白黒を変えられる", async ({ playwright, browserName }) => {
  const { window: projects, pane } = await launchWithProject(playwright, browserName, "underlay-open-place");
  try {
    const problems = collectPageProblems(pane);
    await addReferenceMap(pane);
    const reference = (await stored(pane))[0].extent;
    const centre = { x: (reference.minX + reference.maxX) / 2 + 23, y: (reference.minY + reference.maxY) / 2 - 17 };
    await pane.evaluate((at) => window.omstrEditorTesting!.setViewport(at, 3), centre);
    await drawn(pane);
    expect((await mapView(pane)).centre).toEqual(centre);
    for (const [index, file, expected] of [
      [1, "image-a.png", readResolution["image-a.png"]],
      [2, "dpi-png-unit0.png", 300 / 25.4],
    ] as const) {
      await openUnderlay(pane, fixture(file));
      expect(readResolution[file] === null).toBe(file === "dpi-png-unit0.png");
      const placed = (await stored(pane))[index];
      expect(placed.pixelsPerMillimetre).toBe(expected);
      expect(Math.abs((placed.extent.minX + placed.extent.maxX) / 2 + placed.toReference.tx - centre.x)).toBeLessThan(1e-9);
      expect(Math.abs((placed.extent.minY + placed.extent.maxY) / 2 + placed.toReference.ty - centre.y)).toBeLessThan(1e-9);
    }
    await openUnderlay(pane, fixture("pages.pdf"));
    expect((await stored(pane))[3].pixelsPerMillimetre ?? null).toBeNull();
    const row = pane.getByTestId("underlay-row").nth(3);
    await row.getByTestId("underlay-dim").fill("40");
    await row.getByTestId("underlay-grayscale").check();
    await expect(pane.getByTestId("underlay-row").nth(3)).toContainText("40 %");
    await drawn(pane);
    mkdirSync(screensDir, { recursive: true });
    await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-underlay-open.png`) });
    expect(problems).toEqual([]);
  } finally {
    await projects.close();
  }
});

test("画素の上限を超える PDF を下絵に足すと、上限の中に縮めたことを画素の数と一緒に出す", async ({ playwright, browserName }) => {
  const { window: projects, pane } = await launchWithProject(playwright, browserName, "underlay-open-large");
  try {
    const problems = collectPageProblems(pane);
    await openUnderlay(pane, { name: "a1-lines.pdf", buffer: largeLinePdf(100) }, 60_000);
    const status = (await pane.getByTestId("underlay-reduced").textContent()) ?? "";
    const shrunk = status.match(/^画素が多すぎるので、(\d+)×(\d+) 画素に縮めて描きました$/);
    expect(shrunk, status).not.toBeNull();
    const [width, height] = [Number(shrunk![1]), Number(shrunk![2])];
    expect(width * height).toBeLessThanOrEqual(16 * 1024 * 1024);
    expect(Math.abs(width / height - A1_POINTS.width / A1_POINTS.height)).toBeLessThan(2 / width);
    expect(problems).toEqual([]);
  } finally {
    await projects.close();
  }
});

test("PDF・PNG・JPEG・TIFF・OCAD でないファイルを下絵に選ぶと、開けない理由を出す", async ({ playwright, browserName }) => {
  const { window: projects, pane } = await launchWithProject(playwright, browserName, "underlay-open-refused");
  try {
    const problems = collectPageProblems(pane);
    await addReferenceMap(pane);
    await pane.getByTestId("underlay-file").setInputFiles({ name: "course.json", mimeType: "application/json", buffer: Buffer.from("{}") });
    await expect(pane.getByTestId("page-message")).toContainText("下絵を読めませんでした: course.json");
    expect(problems).toEqual([]);
  } finally {
    await projects.close();
  }
});
