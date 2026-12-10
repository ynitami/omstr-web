import { expect, test } from "@playwright/test";
import { launchProjects } from "./support/projects.ts";
import { courseProject, importProject, mapState, openInEditor, projectIdOf, waitEditorReady } from "./support/mapPage.ts";
import { editorUrl, projectIdFromLocation } from "../src/routes.ts";

test.describe("転送とオフライン", () => {
  test("TheEditorOpensAfterTheRedirectAndOffline", async ({ playwright, browserName }) => {
    const projects = await launchProjects(playwright, browserName, "redirect-offline");
    try {
      await importProject(projects.page, "redirect-offline", courseProject());
      const redirects: { from: string; to: string }[] = [];
      projects.page.on("request", (request) => {
        const from = request.redirectedFrom();
        if (from && request.isNavigationRequest()) redirects.push({ from: from.url(), to: request.url() });
      });
      const unregistered = await projects.page.evaluate(async () => {
        const registrations = await navigator.serviceWorker.getRegistrations();
        return (await Promise.all(registrations.map((registration) => registration.unregister()))).length;
      });
      expect(unregistered).toBeGreaterThan(0);
      const pane = await openInEditor(projects.page, 0);
      const id = projectIdOf(pane);
      const asked = new URL(editorUrl(id), projects.server.url);
      const redirected = redirects.find((redirect) => redirect.from === asked.href);
      expect(redirected).toBeDefined();
      const landed = new URL(redirected!.to);
      expect(landed.pathname).toBe("/editor");
      expect(projectIdFromLocation(landed)).toBe(id);
      expect(pane.url()).toBe(landed.href);
      await expect(pane.getByTestId("project-name")).toHaveText("redirect-offline");
      const courses = (await mapState(pane)).courses.length;
      expect(courses).toBe(2);
      await pane.waitForFunction(() => Boolean(navigator.serviceWorker?.controller));
      await pane.getByTestId("back-to-list").click();
      await pane.waitForURL(/\/projects/);

      await projects.context.setOffline(true);
      try {
        for (const url of [landed.href, asked.href]) {
          await pane.goto(url);
          await waitEditorReady(pane);
          await expect(pane.getByTestId("project-name")).toHaveText("redirect-offline");
          expect((await mapState(pane)).courses.length).toBe(2);
          await pane.getByTestId("back-to-list").click();
          await pane.waitForURL(/\/projects/);
        }
      } finally {
        await projects.context.setOffline(false);
      }
    } finally {
      await projects.close();
    }
  });
});
