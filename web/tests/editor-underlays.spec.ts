import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { repositoryRoot, screensDir } from "./support/environment.ts";
import { samplePhoto, syntheticMap } from "./support/projects.ts";
import { committedProject, COURSE_CONTROLS, drawn, launchWithProject, mapState, openInEditor, photoUnderlay, syntheticEvent, TWO_COURSES, waitSaved } from "./support/mapPage.ts";

const samplePdf = resolve(repositoryRoot, "fixtures/underlay/pages.pdf");

type StoredUnderlay = { id: string; relativePath: string; extent?: { minX: number; minY: number; maxX: number; maxY: number }; toReference: { tx: number; ty: number }; display: { grayscale: boolean }; purpleBlend: string };

function underlaysIn(projectJson: string): { reference: string | null; underlays: StoredUnderlay[] } {
  const event = (JSON.parse(projectJson) as { event: { referenceUnderlayID?: string; underlays: StoredUnderlay[] } }).event;
  return { reference: event.referenceUnderlayID ?? null, underlays: event.underlays };
}

async function addFile(pane: Page, path: string, name = path.split("/").pop()!): Promise<void> {
  const before = (await mapState(pane)).underlays.length;
  await pane.getByTestId("underlay-file").setInputFiles({ name, mimeType: name.endsWith(".pdf") ? "application/pdf" : "application/octet-stream", buffer: readFileSync(path) });
  await expect.poll(async () => (await mapState(pane)).underlays.length).toBe(before + 1);
  await expect.poll(async () => (await mapState(pane)).underlays.at(-1)!.status.kind).not.toBe("loading");
  await drawn(pane);
}

async function reopen(pane: Page, label: string): Promise<void> {
  await waitSaved(pane);
  await pane.getByTestId("back-to-list").click();
  await pane.waitForURL(/\/projects/);
  const names = await pane.getByTestId("project-list").locator("li").evaluateAll((items) => items.map((item) => item.textContent ?? ""));
  await openInEditor(pane, names.findIndex((name) => name.includes(label)));
}

async function mapPixels(pane: Page): Promise<Buffer> {
  await drawn(pane);
  return pane.getByTestId("map-canvas").screenshot();
}

test.describe("地図の段階のページ", () => {
  test("AddsAnImageAndAPdfUnderlayAndKeepsThemAfterReopening", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "underlays-add");
    try {
      expect((await mapState(pane)).page.name).toBe("underlays");
      await addFile(pane, samplePhoto);
      await addFile(pane, samplePdf);
      const rows = (await mapState(pane)).underlays;
      expect(rows.map((row) => [row.name, row.kind, row.reference, row.status.kind])).toEqual([
        ["image-b.jpg", "image", true, "loaded"],
        ["pages.pdf", "pdf", false, "loaded"],
      ]);
      expect(await pane.evaluate(() => window.omstrEditorTesting!.loadedUnderlays())).toEqual(rows.map((row) => row.id).sort());
      await expect(pane.getByTestId("underlay-row")).toHaveCount(2);
      await expect(pane.getByTestId("underlay-row").first()).toContainText("基準");
      expect(await pane.evaluate(() => window.omstrEditorProbe!.refusedWhileSourced())).toEqual(["projectJson", "summary", "changeEventName", "relinkUnderlay"]);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-underlays-added.png`) });
      await reopen(pane, "underlays-add");
      const reopened = (await mapState(pane)).underlays;
      expect(reopened.map((row) => [row.id, row.name, row.reference, row.status.kind])).toEqual(rows.map((row) => [row.id, row.name, row.reference, "loaded"]));
      expect(await pane.evaluate(() => window.omstrEditorTesting!.loadedUnderlays())).toEqual(rows.map((row) => row.id).sort());
      const stored = underlaysIn(await committedProject(pane));
      expect(stored.reference).toBe(rows[0].id);
      expect(stored.underlays.map((underlay) => underlay.relativePath)).toEqual(["image-b.jpg", "pages.pdf"]);
    } finally {
      await projects.close();
    }
  });

  test("AddingASecondUnderlayPlacesItAtTheViewCentreAndStartsRegistration", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "underlays-centre");
    try {
      await addFile(pane, samplePhoto);
      const centre = { x: 37, y: -21 };
      await pane.evaluate((point) => window.omstrEditorTesting!.setViewport(point, 4), centre);
      await addFile(pane, samplePdf);
      const second = underlaysIn(await committedProject(pane)).underlays[1];
      const extent = second.extent!;
      expect(Math.abs((extent.minX + extent.maxX) / 2 + second.toReference.tx - centre.x)).toBeLessThan(1e-6);
      expect(Math.abs((extent.minY + extent.maxY) / 2 + second.toReference.ty - centre.y)).toBeLessThan(1e-6);
      const state = await mapState(pane);
      expect(state.underlays[1].registering).toBe(true);
      expect(state.underlays[0].registering).toBe(false);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-editor-underlays-registering.png`) });
    } finally {
      await projects.close();
    }
  });

  test("AdjustsTheDisplayUndoesItAndKeepsIt", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "underlays-display");
    try {
      await addFile(pane, samplePhoto);
      const plain = await mapPixels(pane);
      await pane.getByTestId("underlay-grayscale").check();
      await drawn(pane);
      expect((await mapState(pane)).underlays[0].grayscale).toBe(true);
      expect((await mapState(pane)).undo.name).toBeTruthy();
      expect((await mapPixels(pane)).equals(plain)).toBe(false);
      await pane.getByTestId("undo").click();
      await drawn(pane);
      expect((await mapState(pane)).underlays[0].grayscale).toBe(false);
      await pane.getByTestId("redo").click();
      await drawn(pane);
      await reopen(pane, "underlays-display");
      expect((await mapState(pane)).underlays[0].grayscale).toBe(true);
      await expect(pane.getByTestId("underlay-grayscale")).toBeChecked();
    } finally {
      await projects.close();
    }
  });

  test("PurpleBlendAndPositionRebuildTheDrawnUnderlay", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "underlays-purple");
    try {
      await addFile(pane, syntheticMap);
      await pane.getByTestId("course-picker").selectOption("course-a");
      await pane.evaluate(() => window.omstrEditorTesting!.fitRect());
      const row = (await mapState(pane)).underlays[0];
      expect(row.kind).toBe("ocad");
      const before = await mapPixels(pane);
      const blend = row.purpleBlend === "insert" ? "multiply" : "insert";
      await pane.getByTestId("underlay-purple-blend").selectOption(blend);
      await drawn(pane);
      expect((await mapState(pane)).underlays[0].purpleBlend).toBe(blend);
      const blended = await mapPixels(pane);
      expect(blended.equals(before)).toBe(false);
      if (blend === "multiply") await pane.getByTestId("underlay-purple-blend").selectOption("insert");
      await drawn(pane);
      const inserted = await mapPixels(pane);
      const position = pane.getByTestId("underlay-purple-position");
      const options = await position.locator("option").count();
      expect(options).toBeGreaterThan(1);
      await position.selectOption("0");
      await drawn(pane);
      expect((await mapState(pane)).underlays[0].lowerPurplePosition).toBe(0);
      expect((await mapPixels(pane)).equals(inserted)).toBe(false);
    } finally {
      await projects.close();
    }
  });

  test("RemovesAnUnderlayFromItsRowMenu", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "underlays-remove");
    try {
      await addFile(pane, samplePhoto);
      await pane.getByTestId("underlay-menu").click();
      await pane.getByTestId("underlay-remove").click();
      await drawn(pane);
      expect((await mapState(pane)).underlays).toEqual([]);
      expect(await pane.evaluate(() => window.omstrEditorTesting!.loadedUnderlays())).toEqual([]);
      expect((await mapState(pane)).undo.name).toBe("下絵を外す");
      expect(underlaysIn(await committedProject(pane)).reference).toBeNull();
    } finally {
      await projects.close();
    }
  });

  test("AMissingUnderlayShowsItsStateAndCanBeAddedAgain", async ({ playwright, browserName }) => {
    const project = syntheticEvent("地図の無い計画", COURSE_CONTROLS, TWO_COURSES, { underlays: [photoUnderlay("underlay-photo")] });
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "underlays-missing", project);
    try {
      await pane.getByTestId("page-menu").selectOption("underlays");
      await drawn(pane);
      const row = (await mapState(pane)).underlays[0];
      expect(row.status).toEqual({ kind: "missing", text: "見つかりません: underlay-photo.jpg" });
      await expect(pane.getByTestId("underlay-status")).toContainText("見つかりません: underlay-photo.jpg");
      await pane.getByTestId("underlay-relink-file").setInputFiles(samplePhoto);
      await expect.poll(async () => (await mapState(pane)).underlays[0].status.kind).toBe("loaded");
      expect(await pane.evaluate(() => window.omstrEditorTesting!.loadedUnderlays())).toEqual(["underlay-photo"]);
      expect(underlaysIn(await committedProject(pane)).underlays[0].relativePath).toBe("image-b.jpg");
      await reopen(pane, "underlays-missing");
      expect((await mapState(pane)).underlays[0].status.kind).toBe("loaded");
    } finally {
      await projects.close();
    }
  });

  test("AnUnreadableFileIsNotAdded", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "underlays-unreadable");
    try {
      for (const file of [{ name: "notes.txt", buffer: Buffer.from("text") }, { name: "broken.jpg", buffer: Buffer.from("not a jpeg") }]) {
        await pane.getByTestId("underlay-file").setInputFiles({ ...file, mimeType: "application/octet-stream" });
        await expect(pane.getByTestId("page-message")).toContainText("下絵を読めませんでした");
        expect((await mapState(pane)).underlays).toEqual([]);
        expect((await mapState(pane)).undo.count).toBe(0);
        await pane.getByTestId("message-close").click();
      }
    } finally {
      await projects.close();
    }
  });
});

