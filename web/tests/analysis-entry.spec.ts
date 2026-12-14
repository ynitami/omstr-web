import { expect, test, type Page } from "@playwright/test";
import { analysisUrl, editorUrl, projectsUrl } from "../src/routes.ts";
import {
  addGpx,
  analysisRoot,
  confirmSequenceWithout,
  expected,
  fixtureProject,
  importAnalysisProject,
  legRows,
  openAnalysis,
  pendingLegs,
  plannedLegs,
  runGpx,
  waitAnalysisReady,
} from "./support/analysisPage.ts";
import { openInEditor, waitEditorReady } from "./support/mapPage.ts";
import { launchProjects, skipWithoutOpfs, storedProjectJson } from "./support/projects.ts";

const GEOREFERENCE_MISSING = "この企画には地図の緯度経度が無いので、GPX を地図に重ねられません。";
const NO_OCAD = "候補のルートは下絵の OCAD の地図（.ocd）から作ります。この企画の下絵には .ocd が無いので、並びの確認と区間のタイム、プラン待ちの並びだけを出します。";
const MAP_FILE_MISSING = "下絵の地図ファイル（map.ocd）がこの端末に無いので、候補のルートを出せません。編集のページで地図のファイルを付け直すと出せます。";

async function notices(page: Page): Promise<string[]> {
  return page.getByTestId("analysis-notice").allTextContents();
}

function courseCount(projectJson: Uint8Array): number {
  return (JSON.parse(new TextDecoder().decode(projectJson)) as { event: { courses: unknown[] } }).event.courses.length;
}

test.describe("分析のページの入口", () => {
  test("目次の行と上の帯のページのメニューから、編集を保存して閉じてから分析のページへ移り、編集へも一覧へも戻れる", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "analysis-entry");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const id = await importAnalysisProject(window.page);
      const page = await openInEditor(window.page, 0);
      await expect(page.locator("body")).toHaveAttribute("data-mode", "writable");
      const coursesBefore = courseCount(await storedProjectJson(page, id));
      await page.getByTestId("add-course").click();
      await page.getByTestId("outline-analysis").click();
      await page.waitForURL(/\/analysis/);
      await waitAnalysisReady(page);
      expect(new URL(page.url()).search).toBe(new URL(analysisUrl(id), window.server.url).search);
      expect(courseCount(await storedProjectJson(page, id))).toBe(coursesBefore + 1);
      await expect(page.getByTestId("run-course").locator("option")).toHaveCount(coursesBefore + 1);

      await page.getByTestId("back-to-editor").click();
      await page.waitForURL(/\/editor/);
      await waitEditorReady(page);
      await expect(page.locator("body")).toHaveAttribute("data-mode", "writable");
      await page.getByTestId("page-menu").selectOption({ label: "走りを振り返る" });
      await page.waitForURL(/\/analysis/);
      await waitAnalysisReady(page);

      await page.getByTestId("back-to-list").click();
      await page.waitForURL(/\/projects/);
      await expect(page.locator("body")).toHaveAttribute("data-ready", "true");
      expect(new URL(page.url()).pathname.replace(/\.html$/, "")).toBe(projectsUrl().replace(/\.html$/, ""));
    } finally {
      await window.close();
    }
  });
});

test.describe("下絵と緯度経度で出す扱い", () => {
  test("緯度経度の無い企画では、重ねられないわけを出し、GPX を足させない", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "analysis-no-georeference");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const project = fixtureProject();
      delete project.event.underlays[0].gridReference;
      const id = await importAnalysisProject(window.page, project);
      const page = await openAnalysis(window, id);
      const shown = await notices(page);
      expect(shown.some((text) => text.startsWith(GEOREFERENCE_MISSING) && text.length > GEOREFERENCE_MISSING.length)).toBe(true);
      await expect(page.getByTestId("add-run")).toBeHidden();
      await expect(page.getByTestId("run-gpx")).toBeHidden();
      await expect(page.getByTestId("back-to-editor")).toHaveAttribute("href", editorUrl(id));
    } finally {
      await window.close();
    }
  });

  test("OCAD の下絵の無い企画では、候補を出さず、並びと区間のタイムを出し、候補 0 本の区間でも自分で描ける", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "analysis-no-ocad");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const project = fixtureProject();
      Object.assign(project.event.underlays[0], { kind: "image", relativePath: "map.png", pixelsPerMillimetre: 11.811023622047244 });
      const id = await importAnalysisProject(window.page, project, false);
      const page = await openAnalysis(window, id);
      expect(await notices(page)).toContain(NO_OCAD);
      await expect(page.getByTestId("add-run")).toBeVisible();
      await addGpx(page, expected.courseId, `${expected.runName}.gpx`, runGpx);
      await expect(analysisRoot(page)).toHaveAttribute("data-phase", "sequence");
      await confirmSequenceWithout(page, expected.removed);
      const rows = await legRows(page);
      const legKeys = rows.map((row) => row.legKey);
      expect(legKeys).toEqual(expected.sequence.slice(1).map((to, index) => `${expected.sequence[index]}-${to}`));
      expect(rows.every((row) => row.timeS !== null && row.timeS > 0)).toBe(true);
      await page.getByTestId("leg-row").first().click();
      await expect(page.getByTestId("leg-detail")).toContainText("この区間には候補のルートを出せません。");
      await expect(page.getByTestId("candidate")).toHaveCount(0);
      await expect(page.getByTestId("draw-line")).toBeEnabled();
      expect(await plannedLegs(page)).toEqual([]);
      const pending = await pendingLegs(page);
      expect(pending.map((row) => row.legKey).sort()).toEqual([...legKeys].sort());
      expect(pending.every((row) => row.timeS > 0)).toBe(true);
    } finally {
      await window.close();
    }
  });

  test("下絵の .ocd が端末に無い企画では、ファイルが無いことと付け直す場所を出す", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "analysis-map-missing");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const id = await importAnalysisProject(window.page, fixtureProject(), false);
      const page = await openAnalysis(window, id);
      expect(await notices(page)).toContain(MAP_FILE_MISSING);
      await expect(page.getByTestId("add-run")).toBeVisible();
    } finally {
      await window.close();
    }
  });
});
