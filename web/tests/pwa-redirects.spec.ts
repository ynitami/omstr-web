import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { distDir, repositoryRoot, requiredEnv, updateBuildDirs } from "./support/environment.ts";
import { startSwitchableServer } from "./support/switchableServer.ts";

const syntheticMap = resolve(repositoryRoot, "fixtures/ocad/synthetic-with-text.ocd");

async function expectEntry(page: Page) {
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("omstr");
}

async function expectPrototype(page: Page) {
  await expect(page.getByRole("heading", { level: 1 })).toContainText("試作");
}

test.describe("配信先と同じ拡張子なしの URL への転送", () => {
  test("一度開いたあと、入口と試作のページを開き直しても、ネットワークを切っても開ける", async ({ page, context }) => {
    const server = await startSwitchableServer(distDir, { pagesRedirects: true });
    try {
      await page.goto(`${server.url}/`);
      await expectEntry(page);
      await page.waitForFunction(() => Boolean(navigator.serviceWorker?.controller));

      await page.getByTestId("vertical-link").click();
      await expectPrototype(page);

      await page.goto(`${server.url}/`);
      await expectEntry(page);
      await page.goto(`${server.url}/index.html`);
      await expectEntry(page);
      await page.goto(`${server.url}/vertical`);
      await expectPrototype(page);
      await page.goto(`${server.url}/vertical.html`);
      await expectPrototype(page);

      await context.setOffline(true);
      try {
        await page.goto(`${server.url}/`);
        await expectEntry(page);
        await page.getByTestId("vertical-link").click();
        await expectPrototype(page);
        await page.goto(`${server.url}/vertical`);
        await expectPrototype(page);
        await page.getByTestId("map-file").setInputFiles(syntheticMap);
        await expect(page.getByTestId("object-count")).toHaveText("12");
      } finally {
        await context.setOffline(false);
      }
    } finally {
      await server.close();
    }
  });

  test("新しいビルドを配ると、転送ありでも次に開いたときに新しい版へ切り替わる", async ({ page }) => {
    const markA = requiredEnv("OMSTR_UPDATE_MARK_A").slice(0, 7);
    const markB = requiredEnv("OMSTR_UPDATE_MARK_B").slice(0, 7);
    const server = await startSwitchableServer(updateBuildDirs.a, { pagesRedirects: true });
    try {
      await page.goto(`${server.url}/`);
      await expect(page.getByTestId("build-mark")).toHaveText(markA);
      await page.waitForFunction(() => Boolean(navigator.serviceWorker?.controller));

      server.serve(updateBuildDirs.b);

      const mark = page.getByTestId("build-mark");
      for (let reopen = 1; reopen <= 2; reopen++) {
        await page.goto(`${server.url}/`);
        const switched = await expect(mark)
          .toHaveText(markB, { timeout: 10_000 })
          .then(() => true)
          .catch(() => false);
        if (switched) break;
      }
      await expect(mark).toHaveText(markB);
      await page.getByTestId("vertical-link").click();
      await expectPrototype(page);
    } finally {
      await server.close();
    }
  });
});
