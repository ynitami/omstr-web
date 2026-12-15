import { readFileSync } from "node:fs";
import { expect, test, type Page } from "@playwright/test";
import { drawn, enterStage, importProject, mapState, openInEditor, waitSaved } from "./support/mapPage.ts";
import { exportDownload, launchProjects, openFirstProject, reopen, sampleProjectPath, skipWithoutOpfs, storedMeta, storedProjectJson, writeOpfsFiles, projectIds } from "./support/projects.ts";
import { zipEntries } from "./support/zipFiles.ts";

type Archive = { formatVersion: number; archiveVersion: number; event: { name: string; courses: { symbolSizePercent?: number }[] } };

async function exported(page: Page): Promise<Archive> {
  await openFirstProject(page);
  const entries = zipEntries((await exportDownload(page)).bytes);
  const manifest = JSON.parse(new TextDecoder().decode(entries.get("manifest.json"))) as { archiveVersion: number };
  const project = JSON.parse(new TextDecoder().decode(entries.get("project.json"))) as { formatVersion: number; event: Archive["event"] };
  return { formatVersion: project.formatVersion, archiveVersion: manifest.archiveVersion, event: project.event };
}

test.describe("保存形式の版 11", () => {
  test("AVersionTenProjectOpensAndSavesAsVersionEleven", async ({ playwright, browserName }) => {
    let window = await launchProjects(playwright, browserName, "format-eleven");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const versionTen = readFileSync(sampleProjectPath("format-v10"));
      const sample = JSON.parse(versionTen.toString("utf8")) as { formatVersion: number; event: Archive["event"] };
      expect(sample.formatVersion).toBe(10);
      await importProject(window.page, "format-eleven", sample);
      const [id] = await projectIds(window.page);
      const meta = await storedMeta(window.page, id);
      await writeOpfsFiles(window.page, { [`omstr/projects/${id}/${meta.projectFile}`]: new Uint8Array(versionTen) });
      window = await reopen(window, playwright, browserName);
      const before = await exported(window.page);
      expect(before.event.name).toBe(sample.event.name);

      const pane = await openInEditor(window.page, 0);
      await drawn(pane);
      expect((await mapState(pane)).courses.length).toBe(sample.event.courses.length);
      await enterStage(pane, 2);
      await pane.getByTestId("page-menu").selectOption("courseSettings");
      await drawn(pane);
      await expect(pane.getByTestId("course-symbol-size")).toHaveValue("100");
      await pane.getByTestId("course-symbol-size").fill("90");
      await pane.getByTestId("course-symbol-size").dispatchEvent("change");
      await drawn(pane);
      await waitSaved(pane);
      const stored = JSON.parse(new TextDecoder().decode(await storedProjectJson(pane, id))) as { formatVersion: number; event: Archive["event"] };
      expect(stored.formatVersion).toBe(11);
      expect(stored.event.courses.map((course) => course.symbolSizePercent)).toContain(90);

      await pane.getByTestId("back-to-list").click();
      await pane.waitForURL(/\/projects/);
      const after = await exported(pane);
      expect(after.formatVersion).toBe(11);
      expect(after.archiveVersion).toBe(before.archiveVersion);
      expect(after.event.courses.map((course) => course.symbolSizePercent)).toContain(90);
    } finally {
      await window.close();
    }
  });
});
