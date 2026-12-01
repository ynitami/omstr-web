import { expect, test } from "@playwright/test";
import { coreVersion, urls } from "./support/environment.ts";

test("重い処理を Worker で行い、結果を受け取ったら Worker を捨てる", async ({ page }) => {
  const workerClosed = new Promise<string>((resolve) => {
    page.on("worker", (worker) => worker.on("close", () => resolve(worker.url())));
  });

  await page.goto(`${urls.devWithoutMaps}/`);

  await expect(page.getByTestId("worker-result")).toHaveText(coreVersion());
  await expect(page.getByTestId("live-workers")).toHaveText("0");
  expect(await workerClosed).toContain("heavyWorker");
  expect(page.workers()).toEqual([]);
});
