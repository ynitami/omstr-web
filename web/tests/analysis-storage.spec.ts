import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { repositoryRoot } from "./support/environment.ts";
import {
  acceptDialogs,
  exportDownload,
  expectImported,
  importArchive,
  launchProjects,
  listItems,
  opfsSnapshot,
  projectIds,
  readOpfsFile,
  skipWithoutOpfs,
  testing,
} from "./support/projects.ts";
import { manifestOf, storedZip, zipEntries } from "./support/zipFiles.ts";

const analysisFixtures = resolve(repositoryRoot, "fixtures/track/analysis");
const expected = JSON.parse(readFileSync(resolve(analysisFixtures, "expected.json"), "utf8")) as { courseId: string; runName: string };
const runGpx = new Uint8Array(readFileSync(resolve(analysisFixtures, "run.gpx")));

const planJson = `${JSON.stringify(
  {
    schema: "omstr-plan/1",
    legs: [{ from: "S2", to: "61", how: "chosen", candidate: "easiest", when: "after", trackHidden: true, points: [{ x: 0, y: 0 }, { x: 10, y: 5 }] }],
  },
  null,
  2,
)}\n`;

function analysisArchive(): Buffer {
  return storedZip([
    ["project.json", readFileSync(resolve(analysisFixtures, "project.json"))],
    ["manifest.json", manifestOf({ map: "maps/map.ocd" })],
    ["maps/map.ocd", readFileSync(resolve(repositoryRoot, "fixtures/track/mapped/synthetic.ocd"))],
  ]);
}

async function importAnalysisProject(page: Page): Promise<string> {
  await acceptDialogs(page);
  await importArchive(page, { name: "分析.omstrz", buffer: analysisArchive() });
  await expectImported(page);
  await expect(page.getByTestId("opened-project")).toBeVisible();
  const [id] = await projectIds(page);
  return id;
}

async function exportedNames(page: Page): Promise<string[]> {
  return [...zipEntries((await exportDownload(page)).bytes).keys()].sort();
}

async function addRunAndPlan(page: Page, id: string): Promise<string> {
  const runId = await testing<string>(page, "addRun", id, `${expected.runName}.gpx`, expected.courseId, runGpx);
  await testing(page, "writePlan", id, planJson);
  return runId;
}

test.describe("走りとプランのしまい場所", () => {
  test("走りとプランを足しても、書き出した zip の中身の名前は足す前と同じで、元の GPX はバイトで同じに端末に入る", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "analysis-export");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const id = await importAnalysisProject(window.page);
      const before = await exportedNames(window.page);
      expect(before).toEqual(["manifest.json", "maps/map.ocd", "project.json"]);

      const runId = await addRunAndPlan(window.page, id);
      const storedTrack = await readOpfsFile(window.page, `omstr/projects/${id}/runs/${runId}/track.gpx`);
      expect(storedTrack && Buffer.from(storedTrack).equals(Buffer.from(runGpx))).toBe(true);
      const runJson = JSON.parse(new TextDecoder().decode((await readOpfsFile(window.page, `omstr/projects/${id}/runs/${runId}/run.json`))!));
      expect(runJson).toMatchObject({ runVersion: 1, name: expected.runName, courseId: expected.courseId, sequence: null });
      expect(new TextDecoder().decode((await readOpfsFile(window.page, `omstr/projects/${id}/plan.json`))!)).toBe(planJson);

      const after = await exportedNames(window.page);
      expect(after).toEqual(before);
      expect(after.filter((name) => name.startsWith("runs/") || name.endsWith("plan.json") || name.endsWith(".gpx"))).toEqual([]);
    } finally {
      await window.close();
    }
  });

  test("プロジェクトを消すと走りとプランも消え、消えたプロジェクトには走りを足せない", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "analysis-remove");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const id = await importAnalysisProject(window.page);
      const runId = await addRunAndPlan(window.page, id);
      const folder = `omstr/projects/${id}/`;
      const held = Object.keys(await opfsSnapshot(window.page)).filter((path) => path.startsWith(folder));
      expect(held).toEqual(expect.arrayContaining([`${folder}runs/${runId}/track.gpx`, `${folder}runs/${runId}/run.json`, `${folder}plan.json`]));

      await listItems(window.page).first().getByTestId("remove-project").click();
      await expect(listItems(window.page)).toHaveCount(0);
      await expect.poll(async () => Object.keys(await opfsSnapshot(window.page)).filter((path) => path.startsWith(folder))).toEqual([]);

      await expect(testing(window.page, "addRun", id, "後から.gpx", expected.courseId, runGpx)).rejects.toThrow(/projectMissing/);
      await expect(testing(window.page, "writePlan", id, planJson)).rejects.toThrow(/projectMissing/);
      expect(Object.keys(await opfsSnapshot(window.page)).filter((path) => path.startsWith(folder))).toEqual([]);
    } finally {
      await window.close();
    }
  });
});
