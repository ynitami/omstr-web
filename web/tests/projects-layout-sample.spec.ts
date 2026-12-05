import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { expect, test } from "@playwright/test";
import { layoutSampleDir } from "./support/layoutSample.ts";
import {
  acceptDialogs,
  expectImported,
  importSwiftFolder,
  launchProjects,
  listItems,
  readOpfsFile,
  skipWithoutOpfs,
  swiftFolder,
} from "./support/projects.ts";

const writing = process.env.OMSTR_WRITE_LAYOUT_SAMPLE === "1";

test("置き方の版 1 の見本を書き出す（OMSTR_WRITE_LAYOUT_SAMPLE=1 のときだけ）", async ({ playwright, browserName }) => {
  test.skip(!writing || browserName !== "chromium", "見本を作り直すときだけ、Chromium で流す");
  const window = await launchProjects(playwright, browserName, "layout-sample");
  try {
    await skipWithoutOpfs(window.page, browserName);
    await acceptDialogs(window.page);
    await importSwiftFolder(window.page, swiftFolder("layout-sample").selected);
    await expectImported(window.page);
    await expect(listItems(window.page)).toHaveCount(1);
    const paths = await window.page.evaluate(async () => {
      const found: string[] = [];
      const walk = async (folder: FileSystemDirectoryHandle, prefix: string) => {
        for await (const [name, handle] of folder.entries()) {
          if (handle.kind === "directory") await walk(handle as FileSystemDirectoryHandle, `${prefix}${name}/`);
          else found.push(`${prefix}${name}`);
        }
      };
      await walk(await (await navigator.storage.getDirectory()).getDirectoryHandle("omstr"), "omstr/");
      return found.sort();
    });
    for (const path of paths) {
      const bytes = await readOpfsFile(window.page, path);
      const target = resolve(layoutSampleDir, path);
      mkdirSync(dirname(target), { recursive: true });
      writeFileSync(target, bytes!);
    }
  } finally {
    await window.close();
  }
});
