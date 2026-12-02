import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { distDir, repositoryRoot } from "./support/environment.ts";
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
    test.fail();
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
});
