import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { coreVersion, distDir, requiredEnv, updateBuildDirs, urls } from "./support/environment.ts";
import { filesUnder } from "./support/files.ts";
import { collectPageProblems } from "./support/pageProblems.ts";
import { startSwitchableServer } from "./support/switchableServer.ts";

const SERVICE_WORKER = "sw.js";

function pngSize(path: string): { width: number; height: number } {
  const bytes = readFileSync(path);
  return { width: bytes.readUInt32BE(16), height: bytes.readUInt32BE(20) };
}

async function waitForServiceWorkerControl(page: Page) {
  await page.waitForFunction(() => Boolean(navigator.serviceWorker?.controller));
}

test.describe("インストールとオフライン", () => {
  test("成果物に manifest と Service Worker があり、manifest にインストールに要る項目がある", ({ browserName }) => {
    test.skip(browserName !== "chromium", "ブラウザを使わない検査なので一度だけ流す");
    const shipped = filesUnder(distDir);
    expect(shipped).toContain(SERVICE_WORKER);
    expect(shipped).toContain("manifest.webmanifest");

    const manifest = JSON.parse(readFileSync(resolve(distDir, "manifest.webmanifest"), "utf8"));
    expect(manifest.name).toBeTruthy();
    expect(manifest.start_url).toBe("/");
    expect(manifest.display).toBe("standalone");
    const icons = manifest.icons as { src: string; sizes: string; type: string }[];
    for (const size of [192, 512]) {
      const icon = icons.find((candidate) => candidate.sizes === `${size}x${size}`);
      expect(icon, `${size}px のアイコン`).toBeDefined();
      expect(pngSize(resolve(distDir, `.${icon!.src}`))).toEqual({ width: size, height: size });
    }
  });

  test("Service Worker が成果物の全部のファイルを先に保存する", async ({ page }) => {
    await page.goto(`${urls.preview}/`);
    await waitForServiceWorkerControl(page);

    const cached = await page.evaluate(async () => {
      const paths: string[] = [];
      for (const name of await caches.keys()) {
        const cache = await caches.open(name);
        for (const request of await cache.keys()) paths.push(new URL(request.url).pathname.slice(1));
      }
      return paths.sort();
    });

    const expected = filesUnder(distDir).filter((name) => name !== SERVICE_WORKER && !name.endsWith(".map"));
    expect(expected).toEqual(expect.arrayContaining(["index.html", "favicon.png", "manifest.webmanifest"]));
    expect(expected.some((name) => name.endsWith(".wasm"))).toBe(true);
    expect(expected.some((name) => /heavyWorker.*\.js$/.test(name))).toBe(true);
    expect(cached).toEqual(expected);
  });

  test("一度開いたあとは、ネットワークを切っても入口のページと Worker の処理が動く", async ({ page, context }) => {
    const problems = collectPageProblems(page);
    await page.goto(`${urls.preview}/`);
    await expect(page.getByTestId("worker-result")).toHaveText(coreVersion());
    await waitForServiceWorkerControl(page);

    await context.setOffline(true);
    try {
      const uncachedRequest = await page.evaluate(() =>
        fetch(`/not-precached-${Date.now()}`).then(
          () => "届いた",
          () => "届かない",
        ),
      );
      expect(uncachedRequest).toBe("届かない");

      await page.reload();

      await expect(page.getByTestId("core-version")).toHaveText(coreVersion());
      await expect(page.getByTestId("build-mark")).toHaveText(/^(?!―$)\S+$/);
      await expect(page.getByTestId("worker-result")).toHaveText(coreVersion());
      await expect(page.getByTestId("live-workers")).toHaveText("0");
    } finally {
      await context.setOffline(false);
    }
    expect(problems).toEqual([]);
  });

  test("新しいビルドを配ると、次に開いたときに新しい版へ切り替わる", async ({ page }) => {
    const markA = requiredEnv("OMSTR_UPDATE_MARK_A").slice(0, 7);
    const markB = requiredEnv("OMSTR_UPDATE_MARK_B").slice(0, 7);
    const server = await startSwitchableServer(updateBuildDirs.a);
    try {
      await page.goto(`${server.url}/`);
      await expect(page.getByTestId("build-mark")).toHaveText(markA);
      await waitForServiceWorkerControl(page);

      server.serve(updateBuildDirs.b);

      const mark = page.getByTestId("build-mark");
      for (let reopen = 1; reopen <= 2; reopen++) {
        await page.reload();
        const switched = await expect(mark)
          .toHaveText(markB, { timeout: 10_000 })
          .then(() => true)
          .catch(() => false);
        if (switched) break;
      }
      await expect(mark).toHaveText(markB);
    } finally {
      await server.close();
    }
  });
});
