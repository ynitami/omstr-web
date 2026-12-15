import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { crc32 } from "node:zlib";
import { expect, test, type Page } from "@playwright/test";
import { coursePaint } from "./support/canvasScenes.ts";
import { screensDir, repositoryRoot } from "./support/environment.ts";
import { committedProject, drawn, importProject, launchWithProject, mapState, openInEditor, placeUnderlayFile, waitSaved } from "./support/mapPage.ts";
import { launchProjects, otherPhoto, syntheticMap } from "./support/projects.ts";
import { OCAD_UNDERLAY, ocadProject, type OcadEvent } from "./support/mapSymbolsPage.ts";

const SYNTHETIC_OCD = resolve(coursePaint, "white-corridor-100-ocad-insert", "synthetic.ocd");
const DISAGREEMENT = "基準の下絵は 1:10000 ですが、地図の縮尺は 1:15000 です。距離とコース記号の大きさが狂います";
const samplePdf = resolve(repositoryRoot, "fixtures/underlay/pages.pdf");

type StoredUnderlay = { id: string; pixelsPerMillimetre?: number; extent?: { minX: number; maxX: number } };
type StoredEvent = { mapScale: number; referenceUnderlayID?: string; underlays: StoredUnderlay[] };

function ocadAtScale(scale: number): Buffer {
  const bytes = Buffer.from(readFileSync(SYNTHETIC_OCD));
  const from = Buffer.from("\tm10000.000000");
  const at = bytes.indexOf(from);
  if (at < 0) throw new Error("合成の OCAD に縮尺の文字が無い");
  Buffer.from(`\tm${scale}.000000`).copy(bytes, at);
  return bytes;
}

function pngAtDpi(source: Buffer, dpi: number): { bytes: Buffer; width: number } {
  const chunks: Buffer[] = [source.subarray(0, 8)];
  let at = 8;
  const perMetre = Math.round(dpi / 0.0254);
  while (at < source.length) {
    const length = source.readUInt32BE(at);
    const type = source.subarray(at + 4, at + 8).toString("latin1");
    const whole = source.subarray(at, at + 12 + length);
    at += 12 + length;
    if (type === "pHYs" || type === "eXIf") continue;
    chunks.push(whole);
    if (type === "IHDR") {
      const data = Buffer.alloc(9);
      data.writeUInt32BE(perMetre, 0);
      data.writeUInt32BE(perMetre, 4);
      data.writeUInt8(1, 8);
      const head = Buffer.concat([Buffer.from("pHYs", "latin1"), data]);
      const chunk = Buffer.alloc(12 + 9);
      chunk.writeUInt32BE(9, 0);
      head.copy(chunk, 4);
      chunk.writeUInt32BE(crc32(head), 4 + head.length);
      chunks.push(chunk);
    }
  }
  return { bytes: Buffer.concat(chunks), width: source.readUInt32BE(16) };
}

function stored(projectJson: string): StoredEvent {
  return (JSON.parse(projectJson) as { event: StoredEvent }).event;
}

async function reopen(pane: Page, label: string): Promise<void> {
  await waitSaved(pane);
  await pane.getByTestId("back-to-list").click();
  await pane.waitForURL(/\/projects/);
  const names = await pane.getByTestId("project-list").locator("li").evaluateAll((items) => items.map((item) => item.textContent ?? ""));
  await openInEditor(pane, names.findIndex((name) => name.includes(label)));
  await expect.poll(async () => (await mapState(pane)).underlays.every((underlay: { status: { kind: string } }) => underlay.status.kind === "loaded")).toBe(true);
  await drawn(pane);
}

async function openUnderlaysPage(pane: Page): Promise<void> {
  await pane.getByTestId("page-menu").selectOption("underlays");
  await drawn(pane);
}

async function launchOcadProject(playwright: Parameters<typeof launchProjects>[0], browserName: string, label: string, edit: (event: OcadEvent) => void, maps: Record<string, Uint8Array>) {
  const window = await launchProjects(playwright, browserName, label);
  await importProject(window.page, label, ocadProject(edit), maps);
  const pane = await openInEditor(window.page, 0);
  await expect.poll(async () => (await mapState(pane)).underlays.every((underlay: { status: { kind: string } }) => underlay.status.kind !== "loading")).toBe(true);
  await drawn(pane);
  return { window, pane };
}

test.describe("地図の縮尺", () => {
  test("OpeningAProjectWhoseScaleDisagreesWithTheReferenceMapSaysSoAndCanAdoptTheMapsScale", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcadProject(playwright, browserName, "scale-disagrees", () => {}, { [OCAD_UNDERLAY]: readFileSync(SYNTHETIC_OCD) });
    try {
      await openUnderlaysPage(pane);
      await expect(pane.getByTestId("map-scale")).toHaveValue("10000");
      await expect(pane.getByTestId("map-scale-disagreement")).toHaveCount(0);
      await pane.getByTestId("map-scale").fill("15000");
      await pane.getByTestId("map-scale").dispatchEvent("change");
      await drawn(pane);
      expect(stored(await committedProject(pane)).mapScale).toBe(15000);
      expect((await mapState(pane)).undo.name).toBe("地図の縮尺を変える");

      await reopen(pane, "scale-disagrees");
      expect((await mapState(pane)).message).toEqual({ kind: "info", text: `${DISAGREEMENT}。下絵のページで合わせられます` });
      await openUnderlaysPage(pane);
      await expect(pane.getByTestId("map-scale")).toHaveValue("15000");
      await expect(pane.getByTestId("map-scale-disagreement")).toContainText(DISAGREEMENT);
      await expect(pane.getByTestId("map-scale-adopt")).toHaveText("1:10000 に合わせる");
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-map-scale-disagreement.png`) });
      const before = await committedProject(pane);

      await pane.getByTestId("map-scale-adopt").click();
      await drawn(pane);
      expect(stored(await committedProject(pane)).mapScale).toBe(10000);
      await expect(pane.getByTestId("map-scale-disagreement")).toHaveCount(0);
      await expect(pane.getByTestId("map-scale")).toHaveValue("10000");
      expect((await mapState(pane)).undo.name).toBe("地図の縮尺を変える");

      await pane.getByTestId("undo").click();
      await drawn(pane);
      expect(JSON.parse(await committedProject(pane)).event).toEqual(JSON.parse(before).event);
      await expect(pane.getByTestId("map-scale-disagreement")).toBeVisible();

      await pane.getByTestId("map-scale").fill("0");
      await pane.getByTestId("map-scale").dispatchEvent("change");
      await drawn(pane);
      expect((await mapState(pane)).message).toEqual({ kind: "failure", text: "地図の縮尺は 1 以上の整数で入れてください" });
      expect(JSON.parse(await committedProject(pane)).event).toEqual(JSON.parse(before).event);
      await expect(pane.getByTestId("map-scale")).toHaveValue("15000");
    } finally {
      await window.close();
    }
  });

  test("RemovingTheReferenceTakesTheScaleOfTheOCADMapThatBecomesTheReference", async ({ playwright, browserName }) => {
    const { window, pane } = await launchOcadProject(
      playwright,
      browserName,
      "scale-remove",
      (event) => {
        event.mapScale = 15000;
        const first = event.underlays[0];
        delete first.contentHash;
        event.underlays.push({ ...first, id: "second-ocad", relativePath: "second.ocd" });
      },
      { [OCAD_UNDERLAY]: ocadAtScale(15000), "second-ocad": readFileSync(SYNTHETIC_OCD) },
    );
    try {
      await openUnderlaysPage(pane);
      await expect(pane.getByTestId("map-scale-disagreement")).toHaveCount(0);
      const before = await committedProject(pane);
      await pane.getByTestId("underlay-menu").first().click();
      await pane.getByTestId("underlay-remove").first().click();
      await drawn(pane);
      const after = stored(await committedProject(pane));
      expect(after.referenceUnderlayID).toBe("second-ocad");
      expect(after.mapScale).toBe(10000);
      await expect(pane.getByTestId("map-scale-disagreement")).toHaveCount(0);
      expect((await mapState(pane)).undo.name).toBe("下絵を外す");

      const removed = JSON.parse(await committedProject(pane)).event;

      await pane.getByTestId("undo").click();
      await drawn(pane);
      expect(JSON.parse(await committedProject(pane)).event).toEqual(JSON.parse(before).event);
      await pane.getByTestId("redo").click();
      await drawn(pane);
      expect(JSON.parse(await committedProject(pane)).event).toEqual(removed);

      await reopen(pane, "scale-remove");
      expect(JSON.parse(await committedProject(pane)).event).toEqual(removed);
    } finally {
      await window.close();
    }
  });

  test("AnImageReferenceTakesTheChosenScaleAndResolution", async ({ playwright, browserName }) => {
    const { window, pane } = await launchWithProject(playwright, browserName, "scale-image");
    try {
      await openUnderlaysPage(pane);
      const startScale = stored(await committedProject(pane)).mapScale;
      expect(startScale).not.toBe(15000);
      const image = pngAtDpi(readFileSync(otherPhoto), 72);
      await pane.getByTestId("underlay-file").setInputFiles({ name: "map.png", mimeType: "image/png", buffer: image.bytes });
      await expect(pane.getByTestId("paper-map-dialog")).toBeVisible();
      await expect(pane.getByTestId("paper-map-title")).toHaveText("map.png の縮尺");
      await expect(pane.getByTestId("paper-map-explanation")).toHaveText(
        "画像には縮尺が入っていません。地図の縮尺と、画像を書き出したときの解像度を選んでください。距離とコース記号の大きさがこれで決まります",
      );
      await expect(pane.getByTestId("paper-map-scale")).toHaveValue(String(startScale));
      await expect(pane.getByTestId("paper-map-dpi")).toHaveValue("72");
      await pane.getByTestId("paper-map-scale").fill("15000");
      await pane.getByTestId("paper-map-dpi").fill("300");
      await pane.getByTestId("paper-map-place").click();
      await expect.poll(async () => (await mapState(pane)).underlays[0]?.status.kind).toBe("loaded");
      await drawn(pane);

      const event = stored(await committedProject(pane));
      expect(event.mapScale).toBe(15000);
      const underlay = event.underlays[0];
      expect(underlay.pixelsPerMillimetre).toBeCloseTo(300 / 25.4, 9);
      expect(underlay.extent!.maxX - underlay.extent!.minX).toBeCloseTo(image.width / (300 / 25.4), 6);
      await expect(pane.getByTestId("map-scale")).toHaveValue("15000");
    } finally {
      await window.close();
    }
  });

  test("ThePaperMapWindowAsksOnlyForTheFirstPdfOrImage", async ({ playwright, browserName }) => {
    const { window, pane } = await launchWithProject(playwright, browserName, "scale-window");
    try {
      await openUnderlaysPage(pane);
      await pane.getByTestId("underlay-file").setInputFiles({ name: "pages.pdf", mimeType: "application/pdf", buffer: readFileSync(samplePdf) });
      await expect(pane.getByTestId("paper-map-dialog")).toBeVisible();
      await expect(pane.getByTestId("paper-map-explanation")).toHaveText("PDF には縮尺が入っていません。PDF を 100 % で印刷したときの縮尺を選んでください。距離とコース記号の大きさがこれで決まります");
      await expect(pane.getByTestId("paper-map-dpi-row")).toBeHidden();
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-paper-map-window.png`) });
      await pane.getByTestId("paper-map-scale").fill("0");
      await pane.getByTestId("paper-map-place").click();
      await expect(pane.getByTestId("paper-map-dialog")).toBeVisible();
      await expect(pane.getByTestId("paper-map-explanation")).toHaveText("縮尺は 1 以上の整数で入れてください");
      await pane.getByTestId("paper-map-cancel").click();
      await expect(pane.getByTestId("paper-map-dialog")).toBeHidden();
      expect((await mapState(pane)).underlays).toEqual([]);

      await pane.getByTestId("underlay-file").setInputFiles({ name: "map.png", mimeType: "image/png", buffer: readFileSync(otherPhoto) });
      await pane.getByTestId("paper-map-dpi").fill("abc");
      await pane.getByTestId("paper-map-place").click();
      await expect(pane.getByTestId("paper-map-explanation")).toHaveText("縮尺は 1 以上の整数、解像度は 0 より大きい数で入れてください");
      await pane.getByTestId("paper-map-cancel").click();

      await placeUnderlayFile(pane, { name: "synthetic-without-text.ocd", mimeType: "application/octet-stream", buffer: readFileSync(syntheticMap) });
      await expect.poll(async () => (await mapState(pane)).underlays[0]?.status.kind).toBe("loaded");
      await expect(pane.getByTestId("paper-map-dialog")).toBeHidden();
      await pane.getByTestId("underlay-file").setInputFiles({ name: "map.png", mimeType: "image/png", buffer: readFileSync(otherPhoto) });
      await expect.poll(async () => (await mapState(pane)).underlays.length).toBe(2);
      await expect(pane.getByTestId("paper-map-dialog")).toBeHidden();
    } finally {
      await window.close();
    }
  });
});
