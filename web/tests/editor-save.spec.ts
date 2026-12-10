import { expect, test } from "@playwright/test";
import { readFileSync } from "node:fs";
import { acceptDialogs, exportDownload, importArchive, launchProjects, listItems, openFirstProject, projectsUrlOf, samplePhoto, storedMeta, storedProjectJson, waitReady } from "./support/projects.ts";
import { distDir } from "./support/environment.ts";
import { startSwitchableServer } from "./support/switchableServer.ts";
import { chooseSlot, clickMap, committedProject, COURSE_CONTROLS, archiveOf, courseProject, drawn, enterStage, importProject, launchWithProject, mapState, openInEditor, pageOf, photoUnderlay, projectIdOf, storedEvent, syntheticEvent, TWO_COURSES, waitSaved, waitEditorReady } from "./support/mapPage.ts";
import { zipEntries } from "./support/zipFiles.ts";

const CONTROL_31 = { x: 40, y: -10 };

test.describe("保存", () => {
  test("ADragInProgressIsNeverSaved", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-save-drag");
    try {
      const id = projectIdOf(pane);
      await enterStage(pane, 2);
      const from = await pageOf(pane, CONTROL_31);
      const to = await pageOf(pane, { x: 60, y: -30 });
      await pane.mouse.move(from.x, from.y);
      await pane.mouse.down();
      for (let step = 1; step <= 8; step++) await pane.mouse.move(from.x + ((to.x - from.x) * step) / 8, from.y + ((to.y - from.y) * step) / 8);
      await drawn(pane);
      expect((await mapState(pane)).previewing).toBe(true);
      await pane.evaluate(() => window.omstrEditorTesting!.saveNow());
      const during = (await storedEvent(pane, id)).controls.find((control) => control.code === "31")!.position;
      expect(during).toEqual(CONTROL_31);
      await pane.mouse.up();
      await drawn(pane);
      await waitSaved(pane);
      const after = (await storedEvent(pane, id)).controls.find((control) => control.code === "31")!.position;
      expect(after.x).toBeCloseTo(60, 0);
      expect(after.y).toBeCloseTo(-30, 0);
    } finally {
      await projects.close();
    }
  });

  test("UndoAndRedoAreSavedToo", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-save-undo");
    try {
      const id = projectIdOf(pane);
      await enterStage(pane, 2);
      await chooseSlot(pane, "control");
      await clickMap(pane, { x: 60, y: -35 });
      await waitSaved(pane);
      expect((await storedEvent(pane, id)).controls).toHaveLength(5);
      await pane.getByTestId("undo").click();
      await drawn(pane);
      await waitSaved(pane);
      expect((await storedEvent(pane, id)).controls).toHaveLength(4);
      await pane.getByTestId("redo").click();
      await drawn(pane);
      await waitSaved(pane);
      expect((await storedEvent(pane, id)).controls).toHaveLength(5);
    } finally {
      await projects.close();
    }
  });

  test("TheListShowsTheCourseAddedInTheEditor", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-save-owner");
    try {
      await pane.getByTestId("add-course").click();
      await drawn(pane);
      await waitSaved(pane);
      await pane.getByTestId("back-to-list").click();
      await pane.waitForURL(/\/projects/);
      await expect(pane.locator("body")).toHaveAttribute("data-ready", "true");
      await expect(listItems(pane).first()).toContainText("コース 3");
      await openFirstProject(pane);
      const archive = await exportDownload(pane);
      const project = JSON.parse(new TextDecoder().decode(zipEntries(archive.bytes).get("project.json")!)) as { event: { courses: unknown[] } };
      expect(project.event.courses).toHaveLength(3);
    } finally {
      await projects.close();
    }
  });

  test("LeavingThePageWritesTheChange", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-save-pagehide");
    try {
      const id = projectIdOf(pane);
      await pane.getByTestId("add-course").click();
      await drawn(pane);
      await expect(pane.getByTestId("save-state")).toHaveText("保存待ち");
      await pane.evaluate(() => globalThis.dispatchEvent(new PageTransitionEvent("pagehide", { persisted: false })));
      await expect.poll(async () => (await storedEvent(pane, id).catch(() => null))?.courses.length).toBe(3);
      await pane.reload();
      await waitEditorReady(pane);
      expect((await mapState(pane)).courses).toHaveLength(3);
    } finally {
      await projects.close();
    }
  });

  test("SavesAutosavesAndReopensTheSameEvent", async ({ playwright, browserName }) => {
    const project = syntheticEvent("保存の計画", COURSE_CONTROLS, TWO_COURSES, { underlays: [photoUnderlay("underlay-photo")], referenceUnderlayID: "underlay-photo" });
    const projects = await launchProjects(playwright, browserName, "map-save-reopen");
    try {
      await importProject(projects.page, "map-save-reopen", project, { "underlay-photo": readFileSync(samplePhoto) });
      const pane = await openInEditor(projects.page, 0);
      const id = projectIdOf(pane);
      await enterStage(pane, 2);
      await chooseSlot(pane, "control");
      await clickMap(pane, { x: 60, y: -35 });
      await drawn(pane);
      await waitSaved(pane);
      const committed = JSON.parse(await committedProject(pane)) as { event: unknown };
      const stored = JSON.parse(new TextDecoder().decode(await storedProjectJson(pane, id))) as { event: { courses: { id: string; elements: unknown[] }[]; underlays: { relativePath: string }[] } };
      expect(stored.event).toEqual(committed.event);
      expect(stored.event.courses.find((course) => course.id === "course-a")!.elements).toHaveLength(5);
      expect(stored.event.underlays[0].relativePath).toBe("underlay-photo.jpg");
      await pane.reload();
      await waitEditorReady(pane);
      expect(JSON.parse(await committedProject(pane)).event).toEqual(committed.event);
    } finally {
      await projects.close();
    }
  });
  test("RenamedInTheListThenOpenedInTheEditor", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-entry-rename");
    try {
      const id = projectIdOf(pane);
      await pane.getByTestId("back-to-list").click();
      await pane.waitForURL(/\/projects/);
      await waitReady(pane);
      await openFirstProject(pane);
      const answers = await acceptDialogs(pane);
      answers.promptAnswers.push("名前を替えた計画");
      await listItems(pane).first().getByTestId("rename-project").click();
      await expect(listItems(pane).first()).toContainText("名前を替えた計画");
      await openInEditor(pane, 0);
      await expect(pane.getByTestId("read-only")).toBeHidden();
      await expect(pane.getByTestId("project-name")).toHaveText("名前を替えた計画");
      expect((await storedMeta(pane, id)).name).toBe("名前を替えた計画");
    } finally {
      await projects.close();
    }
  });

  test("WithoutDeviceStorageTheListOffersNoEditorAndSaysWhy", async ({ browser }) => {
    const server = await startSwitchableServer(distDir, { pagesRedirects: true });
    const context = await browser.newContext();
    try {
      const page = await context.newPage();
      await page.addInitScript(() => {
        Object.defineProperty(StorageManager.prototype, "getDirectory", { configurable: true, value: undefined });
      });
      await page.goto(projectsUrlOf(server));
      await waitReady(page);
      await expect(page.getByTestId("storage-status")).toHaveAttribute("data-state", "memory");
      await importArchive(page, { name: "memory.zip", buffer: archiveOf(courseProject()) });
      await expect(listItems(page)).toHaveCount(1);
      await expect(listItems(page).first().getByTestId("edit-project")).toHaveCount(0);
      await expect(listItems(page).first().getByTestId("edit-unavailable")).toHaveText("端末内に保存できないので、編集のページでは開けません。");
    } finally {
      await context.close();
      await server.close();
    }
  });

  test("ComingBackFromTheBackForwardCacheReloads", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "map-entry-cache");
    try {
      await pane.evaluate(() => {
        (window as unknown as { beforeReload: boolean }).beforeReload = true;
      });
      const reloaded = pane.waitForEvent("load");
      await pane.evaluate(() => globalThis.dispatchEvent(new PageTransitionEvent("pageshow", { persisted: true })));
      await reloaded;
      await waitEditorReady(pane);
      expect(await pane.evaluate(() => (window as unknown as { beforeReload?: boolean }).beforeReload)).toBeUndefined();
      await expect(pane.getByTestId("read-only")).toBeHidden();
    } finally {
      await projects.close();
    }
  });
});
