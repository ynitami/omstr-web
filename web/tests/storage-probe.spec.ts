import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { testOutDir, urls } from "./support/environment.ts";
import { freshProfileDir, launchDesktopPersistentContext, probeStorage, type StorageProbe } from "./support/storageProbe.ts";

type ContextKind = "default" | "persistent";

function record(browserName: string, version: string, context: ContextKind, items: StorageProbe) {
  mkdirSync(testOutDir, { recursive: true });
  const path = resolve(testOutDir, `storage-probe-${browserName}-${context}.json`);
  writeFileSync(path, `${JSON.stringify({ browser: browserName, version, context, items }, null, 2)}\n`);
  return path;
}

async function probeOnPreviewOrigin(page: Page) {
  await page.goto(`${urls.preview}/`);
  return probeStorage(page);
}

function expectOpfsInChromium(browserName: string, items: StorageProbe) {
  if (browserName !== "chromium") return;
  expect(items.getDirectory, JSON.stringify(items.getDirectory)).toMatchObject({ ok: true });
  expect(items.createWritable, JSON.stringify(items.createWritable)).toMatchObject({ ok: true });
}

test.describe("端末内の保存の下調べ", () => {
  test("既定のコンテキストで OPFS・IndexedDB・persist を調べて記録する", async ({ page, browser, browserName }) => {
    const items = await probeOnPreviewOrigin(page);
    const path = record(browserName, browser.version(), "default", items);
    test.info().annotations.push({ type: "記録", description: path });
    expectOpfsInChromium(browserName, items);
  });

  test("持続するコンテキストで OPFS・IndexedDB・persist を調べて記録する", async ({ playwright, browser, browserName }) => {
    const context = await launchDesktopPersistentContext(
      playwright[browserName],
      browserName,
      freshProfileDir(`storage-probe-${browserName}`),
    );
    try {
      const page = context.pages()[0] ?? (await context.newPage());
      const items = await probeOnPreviewOrigin(page);
      const path = record(browserName, browser.version(), "persistent", items);
      test.info().annotations.push({ type: "記録", description: path });
      expectOpfsInChromium(browserName, items);
    } finally {
      await context.close();
    }
  });
});
