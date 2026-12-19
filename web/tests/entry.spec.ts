import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test } from "@playwright/test";
import { coreVersion, screensDir, urls } from "./support/environment.ts";
import { collectPageProblems } from "./support/pageProblems.ts";

const servers = [
  { label: "開発サーバー", key: "dev", url: urls.devWithoutMaps },
  { label: "preview", key: "preview", url: urls.preview },
] as const;

for (const server of servers) {
  test(`入口のページが中核の版とビルドの印を出す（${server.label}）`, async ({ page, browserName }) => {
    const problems = collectPageProblems(page);

    await page.goto(`${server.url}/`);

    await expect(page.getByRole("heading", { level: 1 })).toHaveText("O-mastery");
    await expect(page.getByTestId("core-version")).toHaveText(coreVersion());
    await expect(page.getByTestId("build-mark")).toHaveText(/^(?!―$)\S+$/);
    await expect(page.getByTestId("worker-result")).toHaveText(coreVersion());
    mkdirSync(screensDir, { recursive: true });
    await page.screenshot({ path: resolve(screensDir, `${browserName}-${server.key}.png`), fullPage: true });
    expect(problems).toEqual([]);
  });
}

test("入口のページから第三者のライセンスの告知を開ける（preview）", async ({ page }) => {
  await page.goto(`${urls.preview}/`);
  const link = page.getByTestId("third-party-notices");
  await expect(link).toHaveText("第三者のライセンス");

  const response = await page.request.get(new URL((await link.getAttribute("href")) ?? "", `${urls.preview}/`).href);

  expect(response.status()).toBe(200);
  const notices = await response.text();
  expect(notices).toContain("Ported from Purple Pen");
  expect(notices).toContain("Redistributions in binary form must reproduce the above copyright");
});
