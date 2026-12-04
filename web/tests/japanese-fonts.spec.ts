import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { repositoryRoot, testOutDir, urls } from "./support/environment.ts";
import { collectPageProblems } from "./support/pageProblems.ts";

type FontResponse = { url: string; status: number; ok: boolean; byteLength: number; sha256: string };
type TextReport = {
  glyphs: number;
  missing: number;
  needsJapanese: boolean;
  japaneseFonts: { loaded: true; regular: FontResponse; bold: FontResponse; fetchMs: number; readMs: number } | { loaded: false; error: string } | null;
  openMs: number;
};

const TEXT_MAP = resolve(repositoryRoot, "fixtures/text/text-points.ocd");
const LATIN_MAP = resolve(repositoryRoot, "fixtures/ocad/synthetic-without-text.ocd");
const FONT_FILES = { regular: "BIZUDGothic-Regular.ttf", bold: "BIZUDGothic-Bold.ttf" } as const;
const outDir = resolve(testOutDir, "fonts");

function isFontFetch(url: string) {
  const parsed = new URL(url);
  return parsed.pathname.includes("BIZUDGothic") && !parsed.searchParams.has("import");
}

function sha256(name: string) {
  return createHash("sha256").update(readFileSync(resolve(repositoryRoot, "fonts", name))).digest("hex");
}

async function openOnVertical(page: Page, base: string, map: string): Promise<TextReport> {
  await page.goto(`${base}/vertical.html`);
  await page.getByTestId("map-file").setInputFiles(map);
  const status = page.getByTestId("text-status");
  await expect(status).toHaveAttribute("data-report", /.+/, { timeout: 30_000 });
  return JSON.parse((await status.getAttribute("data-report"))!);
}

for (const server of ["devWithoutMaps", "preview"] as const) {
  test(`${server === "preview" ? "配信のビルド" : "開発サーバー"}で日本語の文字のある地図を開くと、Worker が同梱の日本語の書体を取得して全部の字を描く`, async ({ page, browserName }) => {
    const problems = collectPageProblems(page);
    const fontRequests: string[] = [];
    page.on("request", (request) => {
      if (isFontFetch(request.url())) fontRequests.push(new URL(request.url()).pathname);
    });
    const report = await openOnVertical(page, urls[server], TEXT_MAP);
    mkdirSync(outDir, { recursive: true });
    writeFileSync(resolve(outDir, `${browserName}-${server}-text-points.json`), JSON.stringify(report, null, 2));

    expect(report.needsJapanese).toBe(true);
    expect(report.missing).toBe(0);
    expect(report.glyphs).toBeGreaterThan(400);
    const fonts = report.japaneseFonts;
    expect(fonts, JSON.stringify(fonts)).toMatchObject({ loaded: true });
    if (!fonts?.loaded) return;
    for (const face of ["regular", "bold"] as const) {
      const response = fonts[face];
      expect(response.ok, response.url).toBe(true);
      expect(response.status).toBe(200);
      expect(response.url).toMatch(new RegExp(`BIZUDGothic-${face === "regular" ? "Regular" : "Bold"}`));
      expect(response.sha256, `${face} のバイト列`).toBe(sha256(FONT_FILES[face]));
    }
    expect(fontRequests.length).toBeGreaterThanOrEqual(2);
    await expect(page.getByTestId("text-status")).toHaveAttribute("data-missing", "0");
    expect(problems).toEqual([]);
  });
}

test("日本語の文字の無い地図では日本語の書体を取得しない", async ({ page }) => {
  const problems = collectPageProblems(page);
  const fontRequests: string[] = [];
  page.on("request", (request) => {
    if (isFontFetch(request.url())) fontRequests.push(request.url());
  });
  const report = await openOnVertical(page, urls.devWithoutMaps, LATIN_MAP);
  expect(report.needsJapanese).toBe(false);
  expect(report.japaneseFonts).toBeNull();
  expect(report.missing).toBe(0);
  expect(fontRequests).toEqual([]);
  expect(problems).toEqual([]);
});

test("配信の告知の文書に同梱の書体の名前とライセンスの全文がある", async ({ request, browserName }) => {
  test.skip(browserName !== "chromium", "ブラウザを使わない検査なので一度だけ流す");
  const response = await request.get(`${urls.preview}/third-party-notices.txt`);
  expect(response.ok()).toBe(true);
  const notices = await response.text();
  for (const name of ["Arimo", "BIZ UDGothic", "SIL OPEN FONT LICENSE Version 1.1"]) expect(notices).toContain(name);
  expect(notices.match(/SIL OPEN FONT LICENSE Version 1\.1/g)?.length).toBeGreaterThanOrEqual(2);
});
