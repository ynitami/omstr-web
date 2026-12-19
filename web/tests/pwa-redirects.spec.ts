import { expect, test, type Page } from "@playwright/test";
import { distDir, requiredEnv, updateBuildDirs } from "./support/environment.ts";
import { startSwitchableServer } from "./support/switchableServer.ts";

async function expectEntry(page: Page) {
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("O-mastery");
}

async function expectEditor(page: Page) {
  await expect(page.getByTestId("editor-missing")).toBeVisible();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("プロジェクトを開けません");
}

test.describe("配信先と同じ拡張子なしの URL への転送", () => {
  test("一度開いたあと、入口と編集のページを開き直しても、ネットワークを切っても開ける", async ({ page, context }) => {
    const server = await startSwitchableServer(distDir, { pagesRedirects: true });
    try {
      await page.goto(`${server.url}/`);
      await expectEntry(page);
      await page.waitForFunction(() => Boolean(navigator.serviceWorker?.controller));

      await page.goto(`${server.url}/editor.html`);
      await expectEditor(page);

      await page.goto(`${server.url}/`);
      await expectEntry(page);
      await page.goto(`${server.url}/index.html`);
      await expectEntry(page);
      await page.goto(`${server.url}/editor`);
      await expectEditor(page);
      await page.goto(`${server.url}/editor.html`);
      await expectEditor(page);

      await context.setOffline(true);
      try {
        await page.goto(`${server.url}/`);
        await expectEntry(page);
        await page.goto(`${server.url}/editor.html`);
        await expectEditor(page);
        await page.goto(`${server.url}/editor`);
        await expectEditor(page);
        await expect(page.getByTestId("editor-missing-back")).toHaveAttribute("href", /projects/);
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
      await page.goto(`${server.url}/editor`);
      await expectEditor(page);
    } finally {
      await server.close();
    }
  });
});
