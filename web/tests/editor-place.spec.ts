import { expect, test, type Page } from "@playwright/test";
import { launchProjects, listItems, readOpfsFile, storedMeta, type ProjectsWindow } from "./support/projects.ts";
import { chooseSlot, courseProject, drawn, enterStage, importProject, mapState, openInEditor, projectIdOf } from "./support/mapPage.ts";

async function openNamed(page: Page, name: string): Promise<void> {
  const names = await listItems(page).evaluateAll((items) => items.map((item) => item.textContent ?? ""));
  await openInEditor(page, names.findIndex((text) => text.includes(name)));
}

async function backToList(page: Page): Promise<void> {
  await page.getByTestId("back-to-list").click();
  await page.waitForURL(/\/projects/);
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true");
}

async function reopened(page: Page, name: string) {
  await backToList(page);
  await openNamed(page, name);
  const state = await mapState(page);
  return { stage: state.stage, course: state.course };
}

async function storedFiles(page: Page, id: string) {
  const meta = await storedMeta(page, id);
  return { meta: await readOpfsFile(page, `omstr/projects/${id}/meta.json`), project: await readOpfsFile(page, `omstr/projects/${id}/${meta.projectFile}`) };
}

async function twoProjects(playwright: Parameters<typeof launchProjects>[0], browserName: string, label: string): Promise<ProjectsWindow> {
  const projects = await launchProjects(playwright, browserName, label);
  await importProject(projects.page, "first-place", courseProject("一つ目"));
  await importProject(projects.page, "second-place", courseProject("二つ目"));
  return projects;
}

test.describe("段階とコースの記憶", () => {
  test("TheStageAndCourseComeBackForTheSameProject", async ({ playwright, browserName }) => {
    const projects = await twoProjects(playwright, browserName, "map-place");
    const page = projects.page;
    try {
      await openNamed(page, "first-place");
      const id = projectIdOf(page);
      await enterStage(page, 3);
      await page.getByTestId("course-picker").selectOption("course-b");
      await drawn(page);
      await backToList(page);
      const files = await storedFiles(page, id);
      await openNamed(page, "first-place");
      expect(await mapState(page).then((state) => ({ stage: state.stage, course: state.course }))).toEqual({ stage: 3, course: "course-b" });
      await backToList(page);
      expect(await storedFiles(page, id)).toEqual(files);

      await openNamed(page, "second-place");
      expect(await mapState(page).then((state) => ({ stage: state.stage, course: state.course }))).toEqual({ stage: 1, course: "course-a" });

      await backToList(page);
      await page.evaluate((key) => localStorage.setItem(key, JSON.stringify({ stage: 2, course: "course-gone" })), `omstr-editor-place:${id}`);
      await openNamed(page, "first-place");
      expect(await mapState(page).then((state) => ({ stage: state.stage, course: state.course }))).toEqual({ stage: 2, course: "course-a" });
    } finally {
      await projects.close();
    }
  });

  test("ThePlaceIsRememberedAfterKeysMenusAndAllControls", async ({ playwright, browserName }) => {
    const projects = await twoProjects(playwright, browserName, "map-place-ways");
    const page = projects.page;
    try {
      await openNamed(page, "first-place");
      await enterStage(page, 2);
      await page.getByTestId("map-canvas").focus();
      await page.keyboard.press("ControlOrMeta+ArrowDown");
      await drawn(page);
      expect((await mapState(page)).course).toBe("course-b");
      expect(await reopened(page, "first-place")).toEqual({ stage: 2, course: "course-b" });

      await page.getByTestId("map-canvas").focus();
      await page.keyboard.press("3");
      await drawn(page);
      await chooseSlot(page, "select");
      await page.getByTestId("map-canvas").focus();
      const special = (await mapState(page)).dock.find((slot) => slot.name === "special")!;
      await page.keyboard.press(special.key.toLowerCase());
      await drawn(page);
      expect((await mapState(page)).tool.slot).toBe("special");
      expect(await reopened(page, "first-place")).toEqual({ stage: 3, course: "course-b" });

      await page.getByTestId("course-picker").selectOption("");
      await drawn(page);
      expect(await reopened(page, "first-place")).toEqual({ stage: 3, course: null });
    } finally {
      await projects.close();
    }
  });
});
