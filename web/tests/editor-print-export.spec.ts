import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { inflateSync } from "node:zlib";
import { expect, test, type Download, type Page } from "@playwright/test";
import { halveTheWindowSizesDdcd252Saves } from "./support/canvasScenes.ts";
import { drawingOf, openPdfCheck, pdfFails } from "./support/coursePdf.ts";
import { drawn, enterStage, importProject, mapState, openInEditor } from "./support/mapPage.ts";
import { testOutDir } from "./support/environment.ts";
import { launchProjects } from "./support/projects.ts";
import { openSheetOnPaper, openSheetsPage } from "./support/sheetPage.ts";
import { judgeSheetAgainstSwift, sheetPdf, sheetSceneRecord, textWithFontsOf, webSheetPdf } from "./support/sheetPdf.ts";
import { zipEntries } from "./support/zipFiles.ts";

test.use({ trace: "off" });

const DRESSED_SCENE = "sheet-dressed";
const DRESSED_SHEET = "練習";
const PDF_UNDERLAY_SCENE = "pdf-underlay-sheet";
const RELAY_SCENE = "assignment-relay";
const DESCRIPTIONS_SCENE = "descriptions";
const NO_SHEET_TO_EXPORT = "紙を開いてから書き出してください";
const OMITTING_NOTICE_IN_SWIFT = "磁北線を描かないコース（A）を含めて書き出しました";
const ONE_SHEET_WRITTEN_IN_SWIFT = "シートの PDF を 1 個書き出しました";
const EVERY_SHEET_ZIP_NAME = "sheet-pdf-every 紙.zip";
const RASTERIZED_NOTICE = "下絵の PDF をそのまま取り込めなかったので、12 px/mm の画像にして書き出しました（synthetic.pdf）";

function namesTheBrowserMaySaveAs(name: string, browserName: string): string[] {
  return browserName === "webkit" ? [name, name.replaceAll(" ", "_")] : [name];
}

type SceneEvent = { name: string; courses: { name: string; omitsNorthLines?: boolean }[]; sheets: { name: string }[]; underlays: { id: string; relativePath: string }[] };
type Scene = { project: Record<string, unknown> & { event: SceneEvent }; maps: Record<string, Uint8Array> };

function sceneProject(scene: string, replaceMap: (bytes: Uint8Array) => Uint8Array = (bytes) => bytes, edit: (event: SceneEvent) => void = () => {}): Scene {
  const folder = resolve(sheetPdf, scene);
  const project = JSON.parse(halveTheWindowSizesDdcd252Saves(readFileSync(resolve(folder, "project.json"))).toString("utf8")) as Scene["project"];
  edit(project.event);
  const maps = Object.fromEntries(project.event.underlays.map((underlay) => [underlay.id, replaceMap(new Uint8Array(readFileSync(resolve(folder, underlay.relativePath))))]));
  return { project, maps };
}

async function openScene(playwright: Parameters<typeof launchProjects>[0], browserName: string, label: string, scene: Scene) {
  const window = await launchProjects(playwright, browserName, label);
  await importProject(window.page, label, scene.project, scene.maps);
  const pane = await openInEditor(window.page, 0);
  await expect.poll(async () => (await mapState(pane)).underlays.every((underlay: { status: { kind: string } }) => underlay.status.kind === "loaded")).toBe(true);
  return { window, pane };
}

async function writtenInWorker(pane: Page, write: () => Promise<Download>): Promise<Download> {
  const before = await pane.evaluate(() => window.omstrEditorTesting!.startedWorkerTasks("writeCoursePdf"));
  const download = await write();
  expect(await pane.evaluate(() => window.omstrEditorTesting!.startedWorkerTasks("writeCoursePdf")), "書き出しは Worker で作る").toBe(before + 1);
  expect(await pane.evaluate(() => window.omstrEditorTesting!.mainThreadPdfWrites()), "主スレッドでは PDF を作らない").toBe(0);
  return download;
}

async function exportFromMenu(pane: Page, item: "export-sheet-pdf" | "export-every-sheet-pdf" | "export-descriptions-pdf"): Promise<Download> {
  return writtenInWorker(pane, async () => {
    await pane.getByTestId("export-menu-open").click();
    const [download] = await Promise.all([pane.waitForEvent("download"), pane.getByTestId(item).click()]);
    await expect.poll(() => pane.evaluate(() => window.omstrEditorTesting!.liveWorkers())).toBe(0);
    return download;
  });
}

const VOLATILE_PDF_ENTRIES = [/\/CreationDate\s*\([^)]*\)/g, /\/ModDate\s*\([^)]*\)/g, /\/ID\s*\[[^\]]*\]/g];

function withoutDatesAndId(bytes: Uint8Array): Buffer {
  const text = VOLATILE_PDF_ENTRIES.reduce((written, entry) => written.replace(entry, ""), Buffer.from(bytes).toString("latin1"));
  return Buffer.from(text, "latin1");
}

async function bytesOf(download: Download): Promise<Uint8Array> {
  return new Uint8Array(readFileSync(await download.path()));
}

async function textsOf(page: Page, pdf: Uint8Array): Promise<[number, string][]> {
  return (await textWithFontsOf(page, pdf)).map((item) => [item.page, item.text]);
}

function withHexContentStreams(pdf: Uint8Array): Uint8Array {
  const text = Buffer.from(pdf).toString("latin1");
  const contents = [...new Set([...text.matchAll(/\/Contents (\d+) 0 R/gu)].map((match) => Number(match[1])))];
  const trailer = /trailer\s*<<([\s\S]*?)>>\s*startxref\s*(\d+)/u.exec(text.slice(text.lastIndexOf("trailer")))!;
  const root = /\/Root (\d+ \d+ R)/u.exec(trailer[1])![1];
  const size = Number(/\/Size (\d+)/u.exec(trailer[1])![1]);
  const parts: Buffer[] = [Buffer.from(pdf), Buffer.from("\n")];
  let offset = pdf.length + 1;
  const offsets = new Map<number, number>();
  for (const number of contents) {
    const header = new RegExp(`(?:^|\\s)${number} 0 obj\\s*<<[^>]*/Length (\\d+)[^>]*>>\\s*stream\\r?\\n`, "u").exec(text)!;
    const start = header.index + header[0].length;
    const decoded = inflateSync(Buffer.from(pdf.subarray(start, start + Number(header[1]))));
    const hex = `${decoded.toString("hex")}>`;
    const object = Buffer.from(`${number} 0 obj\n<< /Length ${hex.length} /Filter /ASCIIHexDecode >>\nstream\n${hex}\nendstream\nendobj\n`, "latin1");
    offsets.set(number, offset);
    parts.push(object);
    offset += object.length;
  }
  const rows = [...offsets].map(([number, at]) => `${number} 1\n${String(at).padStart(10, "0")} 00000 n \n`).join("");
  parts.push(Buffer.from(`xref\n${rows}trailer\n<< /Size ${size} /Root ${root} /Prev ${trailer[2]} >>\nstartxref\n${offset}\n%%EOF\n`, "latin1"));
  return new Uint8Array(Buffer.concat(parts));
}

test.describe("紙・定義表・割り当ての PDF の書き出し", () => {
  test.describe.configure({ timeout: 300_000 });

  test("ExportingTheOpenSheetDownloadsItsPdfLikeSwift", async ({ playwright, browserName, page }) => {
    const { window, pane } = await openScene(playwright, browserName, "sheet-pdf-one", sceneProject(DRESSED_SCENE));
    try {
      await openSheetOnPaper(pane, DRESSED_SHEET);
      const download = await exportFromMenu(pane, "export-sheet-pdf");
      expect(download.suggestedFilename()).toBe(`${DRESSED_SHEET}.pdf`);
      const bytes = await bytesOf(download);
      await openPdfCheck(page);
      for (const result of await judgeSheetAgainstSwift(page, DRESSED_SCENE, bytes)) expect(pdfFails(result.judgement), `${result.page} ${JSON.stringify(result.judgement)}`).toBe(false);
      expect(await textsOf(page, bytes)).toEqual(await textsOf(page, webSheetPdf(DRESSED_SCENE)));
      expect((await mapState(pane)).message).toBeNull();
    } finally {
      await window.close();
    }
  });

  test("TheSheetExportNoticeIsOnlyTheNorthLineOmission", async ({ playwright, browserName }) => {
    const omitting = sceneProject(DRESSED_SCENE, undefined, (event) => {
      event.courses.find((course) => course.name === "A")!.omitsNorthLines = true;
    });
    const { window, pane } = await openScene(playwright, browserName, "sheet-pdf-omitting", omitting);
    try {
      await openSheetOnPaper(pane, DRESSED_SHEET);
      await exportFromMenu(pane, "export-sheet-pdf");
      await expect.poll(async () => (await mapState(pane)).message).toEqual({ kind: "info", text: OMITTING_NOTICE_IN_SWIFT });
      await exportFromMenu(pane, "export-every-sheet-pdf");
      await expect.poll(async () => (await mapState(pane)).message).toEqual({ kind: "info", text: `${ONE_SHEET_WRITTEN_IN_SWIFT}\n${OMITTING_NOTICE_IN_SWIFT}` });
    } finally {
      await window.close();
    }
  });

  test("ExportingEverySheetDownloadsAZipOfTheirPdfs", async ({ playwright, browserName, page }) => {
    const scene = sceneProject(DRESSED_SCENE);
    const { window, pane } = await openScene(playwright, browserName, "sheet-pdf-every", scene);
    try {
      await openSheetsPage(pane);
      await pane.getByTestId("export-menu-open").click();
      await pane.getByTestId("export-sheet-pdf").click();
      await expect.poll(async () => (await mapState(pane)).message).toEqual({ kind: "failure", text: NO_SHEET_TO_EXPORT });
      const download = await exportFromMenu(pane, "export-every-sheet-pdf");
      expect(namesTheBrowserMaySaveAs(EVERY_SHEET_ZIP_NAME, browserName)).toContain(download.suggestedFilename());
      await expect.poll(async () => (await mapState(pane)).message).toEqual({ kind: "info", text: ONE_SHEET_WRITTEN_IN_SWIFT });
      const entries = zipEntries(await bytesOf(download));
      expect([...entries.keys()]).toEqual(scene.project.event.sheets.map((sheet) => `${sheet.name}.pdf`));
      await openPdfCheck(page);
      expect(await textsOf(page, entries.get(`${DRESSED_SHEET}.pdf`)!)).toEqual(await textsOf(page, webSheetPdf(DRESSED_SCENE)));
    } finally {
      await window.close();
    }
  });

  test("EverySheetZipHoldsEachSheetPdfAsRustWritesIt", async ({ playwright, browserName }) => {
    const written = resolve(testOutDir, "sheets-zip");
    if (!existsSync(resolve(written, "project.json"))) throw new Error(`${written} がありません。先に OMSTR_TEST_OUT を同じにして cargo test -p omstr-pdf --test sheets_zip_entries を流してください`);
    const project = JSON.parse(readFileSync(resolve(written, "project.json"), "utf8")) as Scene["project"];
    const maps = Object.fromEntries(project.event.underlays.map((underlay) => [underlay.id, new Uint8Array(readFileSync(resolve(sheetPdf, DRESSED_SCENE, underlay.relativePath)))]));
    const { window, pane } = await openScene(playwright, browserName, "sheet-pdf-two-sheets", { project, maps });
    try {
      await openSheetsPage(pane);
      const download = await exportFromMenu(pane, "export-every-sheet-pdf");
      const entries = zipEntries(await bytesOf(download));
      const names = project.event.sheets.map((sheet) => `${sheet.name}.pdf`);
      expect(names.length).toBeGreaterThanOrEqual(2);
      expect([...entries.keys()]).toEqual(names);
      for (const name of names) {
        const rust = new Uint8Array(readFileSync(resolve(written, name)));
        expect(withoutDatesAndId(entries.get(name)!).equals(withoutDatesAndId(rust)), `${name} が Rust の書いた PDF と同じ`).toBe(true);
      }
    } finally {
      await window.close();
    }
  });

  test("ExportingTheDescriptionsDownloadsTheirPdf", async ({ playwright, browserName, page }) => {
    const { window, pane } = await openScene(playwright, browserName, "descriptions-pdf", sceneProject(DESCRIPTIONS_SCENE));
    try {
      const download = await exportFromMenu(pane, "export-descriptions-pdf");
      expect(download.suggestedFilename()).toBe("descriptions.pdf");
      await openPdfCheck(page);
      expect(await textsOf(page, await bytesOf(download))).toEqual(await textsOf(page, webSheetPdf(DESCRIPTIONS_SCENE)));
    } finally {
      await window.close();
    }
  });

  test("ExportingAClassMapDownloadsItsAssignmentPdf", async ({ playwright, browserName, page }) => {
    const { window, pane } = await openScene(playwright, browserName, "assignment-pdf", sceneProject(RELAY_SCENE));
    try {
      await enterStage(pane, 4);
      await pane.getByTestId("outline-page-classes").click();
      await drawn(pane);
      await pane.getByTestId("assignment-class").selectOption("relay");
      const download = await writtenInWorker(pane, async () => (await Promise.all([pane.waitForEvent("download"), pane.getByTestId("assignment-export-pdf").click()]))[0]);
      expect(download.suggestedFilename()).toBe("Relay.pdf");
      const record = sheetSceneRecord(RELAY_SCENE);
      await expect.poll(async () => (await mapState(pane)).message).toEqual({ kind: "info", text: [...(record.notices ?? []), `地図 PDF に ${record.pages.length} ページを書き出しました`].join("\n") });
      await openPdfCheck(page);
      expect(await textsOf(page, await bytesOf(download))).toEqual(await textsOf(page, webSheetPdf(RELAY_SCENE)));
    } finally {
      await window.close();
    }
  });

  test("APdfUnderlayIsKeptInVectorsAndOneItCannotReadBecomesAnImageWithANotice", async ({ playwright, browserName, page }) => {
    await openPdfCheck(page);
    const kept = await openScene(playwright, browserName, "pdf-underlay-kept", sceneProject(PDF_UNDERLAY_SCENE));
    try {
      await openSheetOnPaper(kept.pane, "練習");
      const drawing = await drawingOf(page, await bytesOf(await exportFromMenu(kept.pane, "export-sheet-pdf")));
      expect(drawing.map((drawn) => [drawn.forms, drawn.images])).toEqual([[2, 0]]);
      expect((await mapState(kept.pane)).message).toBeNull();
    } finally {
      await kept.window.close();
    }
    const rasterized = await openScene(playwright, browserName, "pdf-underlay-rasterized", sceneProject(PDF_UNDERLAY_SCENE, withHexContentStreams));
    try {
      await openSheetOnPaper(rasterized.pane, "練習");
      const drawing = await drawingOf(page, await bytesOf(await exportFromMenu(rasterized.pane, "export-sheet-pdf")));
      expect(drawing.map((drawn) => [drawn.forms, drawn.images])).toEqual([[0, 2]]);
      await expect.poll(async () => (await mapState(rasterized.pane)).message).toEqual({ kind: "info", text: RASTERIZED_NOTICE });
    } finally {
      await rasterized.window.close();
    }
  });
});
