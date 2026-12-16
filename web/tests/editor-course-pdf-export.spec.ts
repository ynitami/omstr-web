import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type Download, type Page } from "@playwright/test";
import { halveTheWindowSizesDdcd252Saves } from "./support/canvasScenes.ts";
import { coursePdf, judgeAgainstSwift, openPdfCheck, pdfFails } from "./support/coursePdf.ts";
import { testOutDir } from "./support/environment.ts";
import { importProject, mapState, openInEditor } from "./support/mapPage.ts";
import { launchProjects } from "./support/projects.ts";
import { zipEntries } from "./support/zipFiles.ts";

const FORKED_SCENE = "unmasked-ocad-insert-overview-RA";
const OMITTING_SCENE = "omit-north-lines-ocad-insert";
const OMITTING_NOTICE_IN_SWIFT = "磁北線を描かないコース（A）を含めて書き出しました";
const UNSUPPORTED_PRINT_SCALE = 1234;
const NO_COURSE_IN_SWIFT = "コースを選んでから書き出してください";

type SceneEvent = { courses: { name: string; printScale?: number }[]; underlays: { id: string; relativePath: string }[] };

function sceneProject(scene: string, edit: (event: SceneEvent) => void = () => {}): { project: Record<string, unknown>; maps: Record<string, Uint8Array> } {
  const folder = resolve(coursePdf, scene);
  const project = JSON.parse(halveTheWindowSizesDdcd252Saves(readFileSync(resolve(folder, "project.json"))).toString("utf8")) as { event: SceneEvent };
  edit(project.event);
  const maps = Object.fromEntries(project.event.underlays.map((underlay) => [underlay.id, readFileSync(resolve(folder, underlay.relativePath))]));
  return { project, maps };
}

async function openScene(playwright: Parameters<typeof launchProjects>[0], browserName: string, label: string, scene: { project: Record<string, unknown>; maps: Record<string, Uint8Array> }) {
  const window = await launchProjects(playwright, browserName, label);
  await importProject(window.page, label, scene.project, scene.maps);
  const pane = await openInEditor(window.page, 0);
  await expect.poll(async () => (await mapState(pane)).underlays.every((underlay: { status: { kind: string } }) => underlay.status.kind === "loaded")).toBe(true);
  return { window, pane };
}

async function bytesOf(download: Download): Promise<Uint8Array> {
  return new Uint8Array(readFileSync(await download.path()));
}

async function exportWith(pane: Page, item: "export-course-pdf" | "export-every-course-pdf"): Promise<{ download: Download; workers: number }> {
  let workers = 0;
  const count = () => (workers += 1);
  pane.on("worker", count);
  await pane.getByTestId("export-menu-open").click();
  const [download] = await Promise.all([pane.waitForEvent("download"), pane.getByTestId(item).click()]);
  pane.off("worker", count);
  await expect.poll(() => pane.evaluate(() => window.omstrEditorTesting!.liveWorkers())).toBe(0);
  return { download, workers };
}

async function chooseCourse(pane: Page, name: string): Promise<void> {
  await pane.getByTestId("course-picker").selectOption({ label: name });
}

test.describe("コース地図の PDF の書き出し", () => {
  test.describe.configure({ timeout: 300_000 });

  test("ExportingOneCourseDownloadsAPdfLikeSwift", async ({ playwright, browserName, page }) => {
    const { window, pane } = await openScene(playwright, browserName, "pdf-one-course", sceneProject(FORKED_SCENE));
    try {
      await chooseCourse(pane, "RA");
      const { download, workers } = await exportWith(pane, "export-course-pdf");
      expect(download.suggestedFilename()).toBe("RA.pdf");
      expect(workers).toBeGreaterThanOrEqual(1);
      const bytes = await bytesOf(download);
      expect(Buffer.from(bytes.subarray(0, 5)).toString("latin1")).toBe("%PDF-");
      await openPdfCheck(page);
      const judged = await judgeAgainstSwift(page, FORKED_SCENE, bytes);
      for (const { judgement, page: number } of judged) expect(pdfFails(judgement), `${FORKED_SCENE} ${number} ${JSON.stringify(judgement)}`).toBe(false);
      expect((await mapState(pane)).message).toBeNull();
    } finally {
      await window.close();
    }
  });

  test("ExportingEveryCourseDownloadsAZipOfTheirPdfs", async ({ playwright, browserName }) => {
    const scene = sceneProject(FORKED_SCENE);
    const { window, pane } = await openScene(playwright, browserName, "pdf-every-course", scene);
    try {
      const { download } = await exportWith(pane, "export-every-course-pdf");
      expect(download.suggestedFilename()).toBe("pdf-every-course.zip");
      const entries = zipEntries(await bytesOf(download));
      const names = (scene.project.event as SceneEvent).courses.map((course) => `${course.name}.pdf`);
      expect([...entries.keys()]).toEqual(names);
      for (const name of names) {
        const written = readFileSync(resolve(testOutDir, "course-pdf/web-export", FORKED_SCENE, name));
        expect(Buffer.from(entries.get(name)!).equals(written), name).toBe(true);
      }
    } finally {
      await window.close();
    }
  });

  test("TheExportNoticeIsOnlyTheNorthLineOmission", async ({ playwright, browserName }) => {
    const { window, pane } = await openScene(playwright, browserName, "pdf-notice", sceneProject(OMITTING_SCENE));
    try {
      await chooseCourse(pane, "A");
      await exportWith(pane, "export-course-pdf");
      await expect.poll(async () => (await mapState(pane)).message).toEqual({ kind: "info", text: OMITTING_NOTICE_IN_SWIFT });
      await chooseCourse(pane, "RA");
      const before = (await mapState(pane)).message;
      await exportWith(pane, "export-course-pdf");
      expect((await mapState(pane)).message).toEqual(before);
      await exportWith(pane, "export-every-course-pdf");
      await expect.poll(async () => (await mapState(pane)).message).toEqual({ kind: "info", text: OMITTING_NOTICE_IN_SWIFT });
    } finally {
      await window.close();
    }
  });

  test("ExportFailuresAndAMissingCourseAreSaid", async ({ playwright, browserName }) => {
    const broken = sceneProject(FORKED_SCENE, (event) => {
      event.courses.find((course) => course.name === "RB")!.printScale = UNSUPPORTED_PRINT_SCALE;
    });
    const { window, pane } = await openScene(playwright, browserName, "pdf-failure", broken);
    try {
      await pane.getByTestId("course-picker").selectOption("");
      await pane.getByTestId("export-menu-open").click();
      await pane.getByTestId("export-course-pdf").click();
      await expect.poll(async () => (await mapState(pane)).message).toEqual({ kind: "failure", text: NO_COURSE_IN_SWIFT });
      await chooseCourse(pane, "RB");
      await pane.getByTestId("export-menu-open").click();
      await pane.getByTestId("export-course-pdf").click();
      await expect.poll(async () => (await mapState(pane)).message).toEqual({ kind: "failure", text: `PDF を書き出せませんでした: 印刷縮尺 1:${UNSUPPORTED_PRINT_SCALE} には記号の大きさがありません` });
    } finally {
      await window.close();
    }
  });
});
