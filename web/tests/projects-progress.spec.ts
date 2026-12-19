import { expect, test } from "@playwright/test";
import { urls } from "./support/environment.ts";
import { acceptDialogs, expectImported, importArchive, launchProjects, listItems, skipWithoutOpfs, swiftFolder, testing } from "./support/projects.ts";
import { storedZip } from "./support/zipFiles.ts";

test("入口のアドレスを開くと、プロジェクトの一覧に移る", async ({ page }) => {
  await page.goto(`${urls.preview}/`);

  await expect(page).toHaveURL(/\/projects(\.html)?$/);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("O-mastery");
  await expect(page.getByTestId("project-list")).toBeAttached();
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true");
});

test("取り込みの間は名前と段階と進み具合を一覧の上に出し、終わると消す", async ({ playwright, browserName }) => {
  const window = await launchProjects(playwright, browserName, "import-progress");
  try {
    await skipWithoutOpfs(window.page, browserName);
    const progress = window.page.getByTestId("import-progress");
    await expect(progress).toBeHidden();

    await acceptDialogs(window.page);
    await testing(window.page, "holdImportAfterFirstMap");
    void window.page.getByTestId("swift-folder").setInputFiles(swiftFolder("import-progress").selected).catch(() => undefined);
    await expect(window.page.locator("body")).toHaveAttribute("data-import-held", "true");

    await expect(progress).toBeVisible();
    await expect(progress).toHaveAttribute("data-step", "save");
    await expect(window.page.getByTestId("import-progress-name")).toContainText("sample.omstr");
    const steps = window.page.getByTestId("import-progress-steps").locator("li");
    await expect(steps).toHaveText(["ファイルを読む", "地図を確かめる", "端末に保存"]);
    expect(await steps.evaluateAll((items) => items.map((item) => (item as HTMLElement).dataset.state))).toEqual(["done", "done", "current"]);
    expect(await window.page.getByTestId("import-progress-bar").evaluate((bar) => (bar as HTMLProgressElement).value)).toBeCloseTo(2 / 3);
    await expect(window.page.locator("body")).toHaveAttribute("aria-busy", "true");

    await window.page.reload();
    await expect(window.page.locator("body")).toHaveAttribute("data-ready", "true");
    await importArchive(window.page, { name: "sample.omstrz", buffer: storedZip([["project.json", "{}"]]) });
    await expect(progress).toBeHidden();
    await expect(window.page.locator("body")).not.toHaveAttribute("aria-busy", "true");
  } finally {
    await window.close();
  }
});

test("編集のページは、開き終わるまで待ちの画面を出す", async ({ page }) => {
  await page.goto(`${urls.preview}/editor.html`);
  await expect(page.getByTestId("editor-missing")).toBeVisible();
  const opening = page.getByTestId("editor-opening");
  await expect(opening).toBeHidden();

  await page.evaluate(() => document.body.removeAttribute("data-ready"));
  await expect(opening).toBeVisible();
  await expect(opening).toContainText("プロジェクトを開いています");
});

test("取り込みが終わったプロジェクトは一覧に出て、進み具合の表示は残らない", async ({ playwright, browserName }) => {
  const window = await launchProjects(playwright, browserName, "import-progress-done");
  try {
    await skipWithoutOpfs(window.page, browserName);
    await acceptDialogs(window.page);
    await window.page.getByTestId("swift-folder").setInputFiles(swiftFolder("import-progress-done").selected);
    await expectImported(window.page);
    await expect(listItems(window.page)).toHaveCount(1);
    await expect(window.page.getByTestId("import-progress")).toBeHidden();
  } finally {
    await window.close();
  }
});
