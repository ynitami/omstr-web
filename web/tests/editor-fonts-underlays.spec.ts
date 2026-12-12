import { readFileSync } from "node:fs";
import { expect, test, type Page } from "@playwright/test";
import { launchProjects, listItems, samplePhoto, sampleProjectPath, syntheticMap, type ProjectsWindow } from "./support/projects.ts";
import { COURSE_CONTROLS, importProject, mapState, openInEditor, syntheticEvent, TWO_COURSES } from "./support/mapPage.ts";

const SAMPLE = JSON.parse(readFileSync(sampleProjectPath("format-v9"), "utf8")) as { event: { underlays: { id: string }[] } };

function isFontRequest(url: string): boolean {
  const parsed = new URL(url);
  return parsed.pathname.includes("BIZUDGothic") && !parsed.searchParams.has("import");
}

async function openNamed(projects: ProjectsWindow, name: string): Promise<void> {
  const names = await listItems(projects.page).evaluateAll((items) => items.map((item) => item.textContent ?? ""));
  await openInEditor(projects.page, names.findIndex((text) => text.includes(name)));
}

function requestsOf(page: Page): string[] {
  const urls: string[] = [];
  page.on("request", (request) => urls.push(request.url()));
  return urls;
}

const JAPANESE_COURSES = [{ ...TWO_COURSES[0], name: "日本語" }, TWO_COURSES[1]];

test.describe("日本語の書体と下絵", () => {
  test("JapaneseFontsLoadOnlyWhenNeededAndAFailureDrawsLatin", async ({ playwright, browserName }) => {
    const projects = await launchProjects(playwright, browserName, "map-fonts-fetch");
    try {
      await importProject(projects.page, "latin-plan", syntheticEvent("Latin", COURSE_CONTROLS, []));
      await importProject(projects.page, "japanese-plan", syntheticEvent("Japanese", COURSE_CONTROLS, JAPANESE_COURSES));
      const latin = requestsOf(projects.page);
      await openNamed(projects, "latin-plan");
      expect(latin.some((url) => url.endsWith(".wasm"))).toBe(true);
      expect(latin.filter(isFontRequest)).toEqual([]);
      await projects.page.getByTestId("back-to-list").click();
      await projects.page.waitForURL(/\/projects/);
      await expect(projects.page.locator("body")).toHaveAttribute("data-ready", "true");
      projects.page.removeAllListeners("request");
      const japanese = requestsOf(projects.page);
      await openNamed(projects, "japanese-plan");
      expect(japanese.some((url) => url.endsWith(".wasm"))).toBe(true);
      expect(japanese.filter(isFontRequest).length).toBeGreaterThan(0);
      await expect(projects.page.getByTestId("editor-status")).toBeHidden();
      await projects.page.getByTestId("back-to-list").click();
      await projects.page.waitForURL(/\/projects/);
      await expect(projects.page.locator("body")).toHaveAttribute("data-ready", "true");
      await projects.page.addInitScript(() => {
        const fetchOf = window.fetch.bind(window);
        window.fetch = (input, init) => ((input instanceof Request ? input.url : String(input)).includes("BIZUDGothic") ? Promise.reject(new TypeError("書体を止めた")) : fetchOf(input, init));
      });
      await openNamed(projects, "japanese-plan");
      await expect(projects.page.getByTestId("editor-status")).toBeVisible();
      await expect(projects.page.getByTestId("editor-status")).toContainText("描けない字が 3 字");
      expect((await mapState(projects.page)).courses).toHaveLength(2);
      const frames = await projects.page.evaluate(() => window.omstrEditorTesting!.frames());
      await projects.page.getByTestId("stage-row-2").click();
      await expect.poll(() => projects.page.evaluate(() => window.omstrEditorTesting!.frames())).toBeGreaterThan(frames);
    } finally {
      await projects.close();
    }
  });

  test("UnderlaysOnTheDeviceAreDrawnAndAMissingOneIsSkipped", async ({ playwright, browserName }) => {
    const projects = await launchProjects(playwright, browserName, "map-underlays");
    const event = syntheticEvent("Underlays", COURSE_CONTROLS, TWO_COURSES, { underlays: SAMPLE.event.underlays });
    try {
      await importProject(projects.page, "both-maps", event, { "underlay-map": readFileSync(syntheticMap), "underlay-photo": readFileSync(samplePhoto) });
      await importProject(projects.page, "photo-only", event, { "underlay-photo": readFileSync(samplePhoto) });
      await openNamed(projects, "both-maps");
      expect(await projects.page.evaluate(() => window.omstrEditorTesting!.loadedUnderlays())).toEqual(["underlay-map", "underlay-photo"]);
      await projects.page.getByTestId("back-to-list").click();
      await projects.page.waitForURL(/\/projects/);
      await expect(projects.page.locator("body")).toHaveAttribute("data-ready", "true");
      await openNamed(projects, "photo-only");
      expect(await projects.page.evaluate(() => window.omstrEditorTesting!.loadedUnderlays())).toEqual(["underlay-photo"]);
      expect((await mapState(projects.page)).courses).toHaveLength(2);
      await expect(projects.page.getByTestId("map-missing")).toBeHidden();
    } finally {
      await projects.close();
    }
  });
});
