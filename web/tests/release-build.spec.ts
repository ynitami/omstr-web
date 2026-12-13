import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test } from "@playwright/test";
import { distDir, updateBuildDirs } from "./support/environment.ts";
import { filesUnder } from "./support/files.ts";

const TESTING_HOOK = "omstrEditorProbe";

function filesMentioning(dir: string, word: string): string[] {
  return filesUnder(dir).filter((name) => readFileSync(resolve(dir, name)).toString("latin1").includes(word));
}

test.describe("配信の版の中身", () => {
  test.skip(({ browserName }) => browserName !== "chromium", "ブラウザを使わない検査なので一度だけ流す");

  test("確かめ用の口は、テストのビルドにだけあり、配信の版に無い", () => {
    expect(filesMentioning(distDir, TESTING_HOOK)).not.toEqual([]);
    expect(filesMentioning(updateBuildDirs.a, TESTING_HOOK)).toEqual([]);
  });

  test("配信の版に試作のファイルが無い", () => {
    const shipped = filesUnder(updateBuildDirs.a);
    expect(shipped).toContain("editor.html");
    expect(shipped.filter((name) => name.toLowerCase().includes("vertical"))).toEqual([]);
  });
});
