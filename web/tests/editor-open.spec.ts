import { expect, test, type Page, type Request } from "@playwright/test";
import { editorUrl, projectIdFromLocation, projectsUrl, readProjectId } from "../src/routes.ts";
import { collectPageProblems } from "./support/pageProblems.ts";
import { courseProject, mapState, importProject, openInEditor, waitEditorReady } from "./support/mapPage.ts";
import { launchProjects, listItems, projectIds, waitReady } from "./support/projects.ts";

const PROJECT_ID = "0b8f2d4e-6a1c-4f3e-9d2b-7c5a1e0f9b3d";

function requestsOf(page: Page): Request[] {
  const requests: Request[] = [];
  page.on("request", (request) => requests.push(request));
  return requests;
}

async function expectNothingOpened(page: Page, names: string[]) {
  await expect(page.getByTestId("editor-missing")).toBeVisible();
  await expect(page.getByTestId("editor-missing-back")).toHaveAttribute("href", projectsUrl());
  await expect(page.getByTestId("editor")).toBeHidden();
  await expect(page.getByTestId("map-canvas")).toBeHidden();
  await expect(page.getByTestId("dock")).toBeHidden();
  for (const name of names) await expect(page.getByText(name)).toHaveCount(0);
  expect(await page.evaluate(() => localStorage.length)).toBe(0);
  expect(await page.evaluate(() => window.omstrEditorTesting)).toBeUndefined();
}

test.describe("編集で開く", () => {
  test("OpensAProjectFromTheListAndComesBackToTheList", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "map-open");
    try {
      const problems = collectPageProblems(window.page);
      await importProject(window.page, "一覧から開く計画", courseProject());
      await expect(listItems(window.page)).toHaveCount(1);
      const [id] = await projectIds(window.page);
      await openInEditor(window.page, 0);
      expect(projectIdFromLocation(new URL(window.page.url()))).toBe(id);
      await expect(window.page.getByTestId("project-name")).toHaveText("一覧から開く計画");
      await expect(window.page.locator("body")).toHaveAttribute("data-mode", "writable");
      await expect(window.page.getByTestId("read-only")).toBeHidden();
      expect((await mapState(window.page)).courses.map((course) => course.name)).toEqual(["A", "B"]);
      await window.page.getByTestId("back-to-list").click();
      await window.page.waitForURL(/\/projects/);
      await waitReady(window.page);
      await expect(listItems(window.page)).toHaveCount(1);
      await expect(listItems(window.page).first()).toContainText("一覧から開く計画");
      expect(problems).toEqual([]);
    } finally {
      await window.close();
    }
  });

  test("AMissingOrForeignIdOpensNothingAndOffersTheWayBack", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "map-missing");
    const other = await launchProjects(playwright, browserName, "map-missing-other");
    try {
      await importProject(window.page, "first", courseProject("最初の計画"));
      await importProject(window.page, "second", courseProject("二つ目の計画"));
      await expect(listItems(window.page)).toHaveCount(2);
      await importProject(other.page, "foreign", courseProject("別のオリジンの計画"));
      const [foreignId] = await projectIds(other.page);
      const ids = await projectIds(window.page);
      expect(ids).not.toContain(foreignId);
      await window.page.evaluate(() => localStorage.clear());
      const base = new URL(window.projectsUrl).origin;
      const urls = [
        `${base}/editor.html`,
        `${base}/editor.html?project=not-an-id`,
        `${base}${editorUrl(PROJECT_ID)}`,
        `${base}${editorUrl(foreignId)}`,
      ];
      const names = ["最初の計画", "二つ目の計画", "別のオリジンの計画"];
      for (const url of urls) {
        const page = await window.context.newPage();
        await page.goto(url);
        await expect(page.locator("body")).toHaveAttribute("data-ready", "missing");
        await expectNothingOpened(page, names);
        await page.close();
      }
      const listPage = window.page;
      for (const index of [0, 1]) {
        await openInEditor(listPage, index);
        await expect(listPage.locator("body")).toHaveAttribute("data-mode", "writable");
        await listPage.getByTestId("back-to-list").click();
        await listPage.waitForURL(/\/projects/);
        await waitReady(listPage);
      }
    } finally {
      await other.close();
      await window.close();
    }
  });

  test("TheRoutesRoundTripTheProjectId", async () => {
    const base = "https://omstr.example/";
    expect(projectIdFromLocation(new URL(editorUrl(PROJECT_ID), base))).toBe(PROJECT_ID);
    const redirected = new URL(editorUrl(PROJECT_ID), base);
    redirected.pathname = redirected.pathname.replace(/\.html$/, "");
    expect(projectIdFromLocation(redirected)).toBe(PROJECT_ID);
    expect(readProjectId(new URL(projectsUrl(), base))).toEqual({ kind: "missing" });
    expect(readProjectId({ search: "?project=../x" })).toEqual({ kind: "malformed" });
  });

  test("TheEditorAsksForNothingOutsideTheDeviceByTheId", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "map-requests");
    try {
      await importProject(window.page, "requests", courseProject("要求を数える計画"));
      const [id] = await projectIds(window.page);
      const page = await window.context.newPage();
      const requests = requestsOf(page);
      await page.goto(`${new URL(window.projectsUrl).origin}${editorUrl(id)}`);
      await waitEditorReady(page);
      expect(requests.some((request) => request.url().endsWith(".wasm"))).toBe(true);
      const carrying = requests
        .filter((request) => request.url().includes(id))
        .filter((request) => !(request.isNavigationRequest() && /\/editor(\.html)?\?project=/.test(new URL(request.url()).pathname + new URL(request.url()).search)));
      expect(carrying.map((request) => request.url())).toEqual([]);
      await page.close();
    } finally {
      await window.close();
    }
  });
});
