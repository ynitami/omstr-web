import { readFileSync } from "node:fs";
import { expect, test } from "@playwright/test";
import { layoutSampleFiles } from "./support/layoutSample.ts";
import {
  acceptDialogs,
  encodedLikeTheApp,
  expectImported,
  importArchive,
  importSwiftFolder,
  launchProjects,
  listItems,
  openFirstProject,
  opfsSnapshot,
  projectIds,
  projectsUrlOf,
  samplePhoto,
  sampleProjectPath,
  sha256Of,
  skipWithoutOpfs,
  storedMap,
  storeWhere,
  swiftFolder,
  syntheticMap,
  testing,
  waitReady,
  writeOpfsFiles,
} from "./support/projects.ts";
import { distDir, repositoryRoot } from "./support/environment.ts";
import { startSwitchableServer } from "./support/switchableServer.ts";
import { resolve } from "node:path";

const sampleId = () => Object.keys(layoutSampleFiles()).find((path) => path.endsWith("/meta.json"))!.split("/")[2];

test.describe("端末内の置き方の版", () => {
  test("この段のビルドが書いた置き方の版 1 の見本を入れて開くと、元の入力と同じ文書と地図が読める", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "layout-v1");
    try {
      await skipWithoutOpfs(window.page, browserName);
      await writeOpfsFiles(window.page, layoutSampleFiles());
      await window.page.reload();
      await waitReady(window.page);
      await expect(listItems(window.page)).toHaveCount(1);
      await expect(listItems(window.page).first().getByTestId("project-name")).toHaveText("sample");
      await openFirstProject(window.page);
      await expect(window.page.getByTestId("opened-event-name")).toHaveText("Sample event");
      const original = await encodedLikeTheApp(window.page, new Uint8Array(readFileSync(sampleProjectPath("format-v9"))));
      expect(await testing<string>(window.page, "openedProjectJson")).toBe(original);
      const id = sampleId();
      expect(sha256Of((await storedMap(window.page, id, "underlay-map"))!)).toBe(sha256Of(readFileSync(syntheticMap)));
      expect(sha256Of((await storedMap(window.page, id, "underlay-photo"))!)).toBe(sha256Of(readFileSync(samplePhoto)));
      await testing(window.page, "changeEventName", "版 1 の見本を開いて変えた");
      await expect(window.page.getByTestId("autosave-status")).toHaveAttribute("data-status", "saved");
    } finally {
      await window.close();
    }
  });

  test("project.json が古い Swift 版の版のまま端末内にあっても読める", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "layout-old-format");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const files = layoutSampleFiles();
      const projectPath = Object.keys(files).find((path) => path.endsWith("/project-1.json"))!;
      for (const folder of ["format-v8", "format-v1"]) {
        await writeOpfsFiles(window.page, { ...files, [projectPath]: new Uint8Array(readFileSync(sampleProjectPath(folder))) });
        await window.page.reload();
        await waitReady(window.page);
        await openFirstProject(window.page);
        const expected = await encodedLikeTheApp(window.page, new Uint8Array(readFileSync(sampleProjectPath(folder))));
        expect(await testing<string>(window.page, "openedProjectJson")).toBe(expected);
      }
    } finally {
      await window.close();
    }
  });

  test("読める版より新しい置き方のデータがあると、読まず、書かず、理由を出す", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "layout-newer");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const files = layoutSampleFiles();
      await writeOpfsFiles(window.page, { ...files, "omstr/layout.json": new TextEncoder().encode('{"layoutVersion": 2, "laterKey": true}\n') });
      const before = await opfsSnapshot(window.page);
      await window.page.reload();
      await waitReady(window.page);
      await expect(window.page.getByTestId("storage-status")).toHaveAttribute("data-state", "newerLayout");
      await expect(window.page.getByTestId("storage-status")).toContainText("新しい版のアプリが書いた");
      await expect(listItems(window.page)).toHaveCount(0);
      await expect(window.page.getByTestId("archive-file")).toBeDisabled();
      await expect(window.page.getByTestId("swift-folder")).toBeDisabled();
      await window.page.waitForTimeout(500);
      expect(await opfsSnapshot(window.page)).toEqual(before);
    } finally {
      await window.close();
    }
  });

  test("開いたあとにほかのタブが置き方の版を上げると、自動保存も名前を変える・消すも書かず、理由を出す", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "layout-raised");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const dialogs = await acceptDialogs(window.page);
      await importSwiftFolder(window.page, swiftFolder("layout-raised").selected);
      await expectImported(window.page);
      const ids = await projectIds(window.page);
      await writeOpfsFiles(window.page, { "omstr/layout.json": new TextEncoder().encode('{"layoutVersion": 2}\n') });
      const before = await opfsSnapshot(window.page);

      await testing(window.page, "changeEventName", "版が上がったあとの変更");
      await testing(window.page, "flushAutosave");
      await expect(window.page.getByTestId("autosave-status")).toHaveAttribute("data-status", "failed");
      await expect(window.page.getByTestId("autosave-status")).toContainText("新しい版のアプリが端末内のデータを移し替えました");

      dialogs.promptAnswers.push("版が上がったあとの名前");
      await listItems(window.page).first().getByTestId("rename-project").click();
      await expect(window.page.getByTestId("list-status")).toContainText("新しい版のアプリが端末内のデータを移し替えました");
      expect(await opfsSnapshot(window.page)).toEqual(before);

      await writeOpfsFiles(window.page, { "omstr/layout.json": new TextEncoder().encode('{"layoutVersion": 1}\n') });
      await window.page.reload();
      await waitReady(window.page);
      await expect(listItems(window.page)).toHaveCount(1);
      await writeOpfsFiles(window.page, { "omstr/layout.json": new TextEncoder().encode('{"layoutVersion": 2}\n') });
      const beforeRemoval = await opfsSnapshot(window.page);
      await listItems(window.page).first().getByTestId("remove-project").click();
      await expect(window.page.getByTestId("list-status")).toContainText("新しい版のアプリが端末内のデータを移し替えました");
      expect(await opfsSnapshot(window.page)).toEqual(beforeRemoval);
      expect(await projectIds(window.page)).toEqual(ids);
    } finally {
      await window.close();
    }
  });
});

test("端末内に保存できないブラウザでは、理由を出し、取り込んだプロジェクトをメモリの中だけで開いて書き出せる", async ({ browser, browserName }) => {
  const server = await startSwitchableServer(distDir, { pagesRedirects: true });
  const context = await browser.newContext({ acceptDownloads: true });
  try {
    const page = await context.newPage();
    if (browserName === "chromium") {
      await page.addInitScript(() => {
        Object.defineProperty(StorageManager.prototype, "getDirectory", { configurable: true, value: undefined });
      });
    }
    await page.goto(projectsUrlOf(server));
    await waitReady(page);
    await expect(page.getByTestId("storage-status")).toHaveAttribute("data-state", "memory");
    await expect(page.getByTestId("storage-status")).toContainText("端末内に保存できません");
    await importArchive(page, resolve(repositoryRoot, "fixtures/project-zip/ditto-keep-parent.zip"));
    await expectImported(page);
    await expect(page.getByTestId("opened-event-name")).toHaveText("Sample event");
    expect(await storeWhere(page)).toBe("memory");
    const downloadEvent = page.waitForEvent("download");
    await page.getByTestId("export-download").click();
    const download = await downloadEvent;
    expect(download.suggestedFilename()).toBe("ditto-keep-parent.omstrz");
  } finally {
    await context.close();
    await server.close();
  }
});
