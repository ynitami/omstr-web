import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type BrowserType, type Page } from "@playwright/test";
import { repositoryRoot, testOutDir, urls } from "./support/environment.ts";
import { collectPageProblems } from "./support/pageProblems.ts";
import { COURSE_CONTROLS, drawn, importProject, mapState, openInEditor, syntheticEvent, TWO_COURSES } from "./support/mapPage.ts";
import { launchAt, type ProjectsWindow } from "./support/projects.ts";
import { freshProfileDir } from "./support/storageProbe.ts";

type FontResponse = { url: string; status: number; ok: boolean; byteLength: number; sha256: string };
type TextReport = {
  glyphs: number;
  missing: number;
  needsJapanese: boolean;
  japaneseFonts: { loaded: true; regular: FontResponse; bold: FontResponse } | { loaded: false; error: string } | null;
};
type UnderlayText = { glyphs: number; missing: number; needsJapanese: boolean; japaneseFonts: boolean };

const TEXT_MAP = resolve(repositoryRoot, "fixtures/text/text-points.ocd");
const LATIN_MAP = resolve(repositoryRoot, "fixtures/ocad/synthetic-without-text.ocd");
const FONT_FILES = { regular: "BIZUDGothic-Regular.ttf", bold: "BIZUDGothic-Bold.ttf" } as const;
const outDir = resolve(testOutDir, "fonts");
const DEV_SERVER_WORKER_REFUSAL = "console.error: The script has an unsupported MIME type ('text/html').";

test.describe.configure({ mode: "default" });

const LATIN_PLAN = syntheticEvent("Latin plan", COURSE_CONTROLS, TWO_COURSES, { competitors: [], teams: [], sheets: [], classes: [], specialSymbols: [], forks: [], custom: { colors: [], objects: [], symbols: [] }, assignments: { competitors: [], teamLegs: [] } });

async function editorAt(playwright: Record<"webkit" | "chromium" | "firefox", BrowserType>, browserName: string, base: string): Promise<ProjectsWindow> {
  const server = { url: base, serve: () => undefined, close: async () => undefined };
  return launchAt(playwright, browserName, freshProfileDir(`japanese-fonts-${browserName}`), server);
}

function withoutDevServerWorkerRefusal(problems: string[]): string[] {
  return problems.filter((problem) => problem !== DEV_SERVER_WORKER_REFUSAL);
}

function isFontFetch(url: string) {
  const parsed = new URL(url);
  return parsed.pathname.includes("BIZUDGothic") && !parsed.searchParams.has("import");
}

function sha256(name: string) {
  return createHash("sha256").update(readFileSync(resolve(repositoryRoot, "fonts", name))).digest("hex");
}

async function openOnEditor(page: Page, base: string, map: string, opened: () => void = () => undefined): Promise<TextReport> {
  const responses: Promise<FontResponse>[] = [];
  page.on("response", (response) => {
    if (!isFontFetch(response.url())) return;
    responses.push(
      response.body().then((body) => ({ url: response.url(), status: response.status(), ok: response.ok(), byteLength: body.length, sha256: createHash("sha256").update(body).digest("hex") })),
    );
  });
  await importProject(page, "japanese-fonts", LATIN_PLAN);
  await openInEditor(page, 0);
  await drawn(page);
  if (map === LATIN_MAP) {
    await Promise.all(responses.splice(0));
    opened();
  }
  const name = map.split("/").pop()!;
  await page.getByTestId("underlay-file").setInputFiles({ name, mimeType: "application/octet-stream", buffer: readFileSync(map) });
  await expect.poll(async () => (await mapState(page)).underlays[0]?.status.kind, { timeout: 30_000 }).toBe("loaded");
  const canvas = page.getByTestId("map-canvas");
  await drawn(page);
  await expect(canvas).toHaveAttribute("data-underlay-text", /"glyphs"/);
  const text = JSON.parse((await canvas.getAttribute("data-underlay-text"))!) as UnderlayText;
  const fetched = await Promise.all(responses);
  const face = (name: string) => fetched.find((response) => response.url.includes(name))!;
  const japaneseFonts =
    fetched.length === 0 ? null : text.japaneseFonts ? { loaded: true as const, regular: face("BIZUDGothic-Regular"), bold: face("BIZUDGothic-Bold") } : { loaded: false as const, error: JSON.stringify(fetched) };
  return { glyphs: text.glyphs, missing: text.missing, needsJapanese: text.needsJapanese, japaneseFonts };
}

for (const server of ["devWithoutMaps", "preview"] as const) {
  test(`${server === "preview" ? "配信のビルド" : "開発サーバー"}で日本語の文字のある地図を開くと、Worker が同梱の日本語の書体を取得して全部の字を描く`, async ({ playwright, browserName }) => {
    const window = await editorAt(playwright, browserName, urls[server]);
    const page = window.page;
    try {
    const problems = collectPageProblems(page);
    const fontRequests: string[] = [];
    page.on("request", (request) => {
      if (isFontFetch(request.url())) fontRequests.push(new URL(request.url()).pathname);
    });
    const report = await openOnEditor(page, urls[server], TEXT_MAP);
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
    await expect(page.getByTestId("map-canvas")).toHaveAttribute("data-underlay-text", /"missing":0/);
    expect(server === "preview" ? problems : withoutDevServerWorkerRefusal(problems)).toEqual([]);
    } finally {
      await window.close();
    }
  });
}

test("日本語の文字の無い地図を足しても日本語の書体を取得しない", async ({ playwright, browserName }) => {
  const window = await editorAt(playwright, browserName, urls.devWithoutMaps);
  const page = window.page;
  try {
  const problems = collectPageProblems(page);
  const fontRequests: string[] = [];
  page.on("request", (request) => {
    if (isFontFetch(request.url())) fontRequests.push(request.url());
  });
  const report = await openOnEditor(page, urls.devWithoutMaps, LATIN_MAP, () => fontRequests.splice(0));
  expect(report.needsJapanese).toBe(false);
  expect(report.japaneseFonts).toBeNull();
  expect(report.missing).toBe(0);
  expect(fontRequests).toEqual([]);
  expect(withoutDevServerWorkerRefusal(problems)).toEqual([]);
  } finally {
    await window.close();
  }
});

test("配信の告知の文書に同梱の書体の名前とライセンスの全文がある", async ({ request, browserName }) => {
  test.skip(browserName !== "chromium", "ブラウザを使わない検査なので一度だけ流す");
  const response = await request.get(`${urls.preview}/third-party-notices.txt`);
  expect(response.ok()).toBe(true);
  const notices = await response.text();
  for (const name of ["Arimo", "BIZ UDGothic", "SIL OPEN FONT LICENSE Version 1.1"]) expect(notices).toContain(name);
  expect(notices.match(/SIL OPEN FONT LICENSE Version 1\.1/g)?.length).toBeGreaterThanOrEqual(2);
});
