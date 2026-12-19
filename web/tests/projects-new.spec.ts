import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test } from "@playwright/test";
import { coursePaint } from "./support/canvasScenes.ts";
import { committedProject, drawn, mapState, placeUnderlayFile, waitEditorReady, waitSaved } from "./support/mapPage.ts";
import { launchProjects, listItems, projectIds, skipWithoutOpfs, storedMeta } from "./support/projects.ts";

const SYNTHETIC_OCD = resolve(coursePaint, "white-corridor-100-ocad-insert", "synthetic.ocd");

type NewEvent = {
  name: string;
  mapScale: number;
  referenceUnderlayID?: string;
  ruleSet: { id: string; version: number };
  underlays: { id: string }[];
  controls: unknown[];
  courses: unknown[];
};

function stored(projectJson: string): NewEvent {
  return (JSON.parse(projectJson) as { event: NewEvent }).event;
}

function ocadAtScale(scale: number): Buffer {
  const bytes = Buffer.from(readFileSync(SYNTHETIC_OCD));
  const from = Buffer.from("\tm10000.000000");
  const at = bytes.indexOf(from);
  if (at < 0) throw new Error("合成の OCAD に縮尺の文字が無い");
  Buffer.from(`\tm${scale}.000000`).copy(bytes, at);
  return bytes;
}

test.describe("新しいプロジェクト", () => {
  test("一覧で作ると空の大会が地図の段階で開き、最初に足した OCAD の地図が基準になって縮尺も合う", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "new-project");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const page = window.page;
      await expect(page.getByTestId("new-project")).toBeEnabled();
      await page.getByTestId("new-project").click();
      await page.waitForURL(/\/editor/);
      await waitEditorReady(page);

      const opened = stored(await committedProject(page));
      expect(opened.name).toBe("新しい大会");
      expect(opened.mapScale).toBe(10000);
      expect(opened.underlays).toEqual([]);
      expect(opened.controls).toEqual([]);
      expect(opened.courses).toEqual([]);
      expect(opened.referenceUnderlayID ?? null).toBeNull();
      const state = await mapState(page);
      expect(state.stage).toBe(1);
      expect(state.findings.ruleSetNotice).toBeNull();

      await placeUnderlayFile(page, { name: "map.ocd", mimeType: "application/octet-stream", buffer: ocadAtScale(15000) });
      await expect.poll(async () => (await mapState(page)).underlays.map((underlay: { status: { kind: string } }) => underlay.status.kind)).toEqual(["loaded"]);
      await drawn(page);
      const placed = stored(await committedProject(page));
      expect(placed.underlays).toHaveLength(1);
      expect(placed.referenceUnderlayID).toBe(placed.underlays[0].id);
      expect(placed.mapScale).toBe(15000);
      await waitSaved(page);

      await page.getByTestId("back-to-list").click();
      await page.waitForURL(/\/projects/);
      await expect(listItems(page)).toHaveCount(1);
      await expect(listItems(page).first()).toContainText("新しい大会");
      const [id] = await projectIds(page);
      const meta = await storedMeta(page, id);
      expect(meta.name).toBe("新しい大会");
      expect(meta.changedSinceExport).toBe(true);
    } finally {
      await window.close();
    }
  });
});
