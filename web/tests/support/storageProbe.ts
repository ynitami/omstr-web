import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { resolve } from "node:path";
import { devices, type BrowserContext, type BrowserType, type Page } from "@playwright/test";
import { testOutDir } from "./environment.ts";

export type ProbeItem = { ok: boolean; value: unknown; error: string | null };

export type StorageProbe = {
  getDirectory: ProbeItem;
  createWritable: ProbeItem;
  createSyncAccessHandle: ProbeItem;
  indexedDB: ProbeItem;
  persist: ProbeItem;
  persisted: ProbeItem;
  estimate: ProbeItem;
};

export type OpfsProbe = Pick<StorageProbe, "getDirectory" | "createWritable">;

export const desktopViewport = { width: 1280, height: 800 };

export function desktopDeviceFor(browserName: string) {
  const device = browserName === "webkit" ? devices["Desktop Safari"] : devices["Desktop Chrome"];
  return { ...device, viewport: desktopViewport };
}

export const profilesDir = resolve(testOutDir, "profiles");

export function removeProfileDir(dir: string): void {
  rmSync(dir, { recursive: true, force: true, maxRetries: 3 });
}

export function freshProfileDir(label: string): string {
  const parent = profilesDir;
  mkdirSync(parent, { recursive: true });
  return mkdtempSync(resolve(parent, `${label}-`));
}

export async function launchDesktopPersistentContext(
  browserType: BrowserType,
  browserName: string,
  userDataDir: string,
  screen: { deviceScaleFactor?: number } = {},
): Promise<BrowserContext> {
  const { defaultBrowserType: _ignored, ...options } = desktopDeviceFor(browserName);
  return browserType.launchPersistentContext(userDataDir, { ...options, ...screen, acceptDownloads: true });
}

export async function probeOpfs(page: Page): Promise<OpfsProbe> {
  const { getDirectory, createWritable } = await runProbe(page, false);
  return { getDirectory, createWritable };
}

export function probeStorage(page: Page): Promise<StorageProbe> {
  return runProbe(page, true);
}

const syncAccessWorkerSource = `
self.onmessage = async (event) => {
  const expected = new Uint8Array(event.data.bytes);
  const name = event.data.name;
  let root = null;
  try {
    root = await navigator.storage.getDirectory();
    const handle = await root.getFileHandle(name, { create: true });
    const access = await handle.createSyncAccessHandle();
    try {
      access.truncate(0);
      access.write(expected, { at: 0 });
      access.flush();
      const actual = new Uint8Array(access.getSize());
      access.read(actual, { at: 0 });
      self.postMessage({ wrote: true, bytes: Array.from(actual) });
    } finally {
      access.close();
    }
  } catch (error) {
    self.postMessage({ wrote: false, error: error && error.name ? error.name + ": " + error.message : String(error) });
  } finally {
    if (root) await root.removeEntry(name).catch(() => undefined);
  }
};
`;

function runProbe(page: Page, everything: boolean): Promise<StorageProbe> {
  return page.evaluate(async ({ workerSource, everything }) => {
    const describe = (error: unknown) => (error instanceof Error ? `${error.name}: ${error.message}` : String(error));
    const expected = Uint8Array.from({ length: 64 }, (_, i) => (i * 37 + 11) % 256);
    const same = (actual: ArrayLike<number>) =>
      actual.length === expected.length && Array.from(actual).every((byte, i) => byte === expected[i]);
    const blank = () => ({ ok: false, value: null as unknown, error: null as string | null });
    const result = {
      getDirectory: blank(),
      createWritable: blank(),
      createSyncAccessHandle: blank(),
      indexedDB: blank(),
      persist: blank(),
      persisted: blank(),
      estimate: blank(),
    };

    let root: FileSystemDirectoryHandle | null = null;
    try {
      root = await navigator.storage.getDirectory();
      result.getDirectory = { ok: true, value: root.kind, error: null };
    } catch (error) {
      result.getDirectory.error = describe(error);
    }

    if (root) {
      const name = `probe-writable-${crypto.randomUUID()}.bin`;
      try {
        const handle = await root.getFileHandle(name, { create: true });
        const writable = await handle.createWritable();
        await writable.write(expected);
        await writable.close();
        const actual = new Uint8Array(await (await handle.getFile()).arrayBuffer());
        result.createWritable = same(actual)
          ? { ok: true, value: actual.length, error: null }
          : { ok: false, value: actual.length, error: "読み戻したバイトが書いたものと違う" };
      } catch (error) {
        result.createWritable.error = describe(error);
      } finally {
        await root.removeEntry(name).catch(() => undefined);
      }
    } else {
      result.createWritable.error = "getDirectory が失敗したので調べていない";
    }
    if (!everything) return result;

    const workerUrl = URL.createObjectURL(new Blob([workerSource], { type: "text/javascript" }));
    try {
      const worker = new Worker(workerUrl);
      const reply = await new Promise<{ wrote: boolean; bytes?: number[]; error?: string }>((resolve) => {
        const timer = setTimeout(() => resolve({ wrote: false, error: "Worker から 10 秒返事が無い" }), 10_000);
        worker.onmessage = (event) => {
          clearTimeout(timer);
          resolve(event.data);
        };
        worker.onerror = (event) => {
          clearTimeout(timer);
          event.preventDefault();
          resolve({ wrote: false, error: `Worker の例外: ${event.message}` });
        };
        worker.postMessage({ name: `probe-sync-${crypto.randomUUID()}.bin`, bytes: Array.from(expected) });
      });
      worker.terminate();
      if (reply.wrote && reply.bytes && same(reply.bytes)) {
        result.createSyncAccessHandle = { ok: true, value: reply.bytes.length, error: null };
      } else if (reply.wrote) {
        result.createSyncAccessHandle = { ok: false, value: reply.bytes?.length ?? null, error: "読み戻したバイトが書いたものと違う" };
      } else {
        result.createSyncAccessHandle.error = reply.error ?? "理由の無い失敗";
      }
    } catch (error) {
      result.createSyncAccessHandle.error = describe(error);
    } finally {
      URL.revokeObjectURL(workerUrl);
    }

    try {
      const dbName = `probe-${crypto.randomUUID()}`;
      const db = await new Promise<IDBDatabase>((resolve, reject) => {
        const request = indexedDB.open(dbName, 1);
        request.onupgradeneeded = () => request.result.createObjectStore("bytes");
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
      });
      try {
        await new Promise<void>((resolve, reject) => {
          const transaction = db.transaction("bytes", "readwrite");
          transaction.objectStore("bytes").put(expected.slice().buffer, "probe");
          transaction.oncomplete = () => resolve();
          transaction.onerror = () => reject(transaction.error);
        });
        const stored = await new Promise<unknown>((resolve, reject) => {
          const request = db.transaction("bytes").objectStore("bytes").get("probe");
          request.onsuccess = () => resolve(request.result);
          request.onerror = () => reject(request.error);
        });
        const actual = stored instanceof ArrayBuffer ? new Uint8Array(stored) : new Uint8Array(0);
        result.indexedDB = same(actual)
          ? { ok: true, value: actual.length, error: null }
          : { ok: false, value: actual.length, error: "読み戻したバイトが書いたものと違う" };
      } finally {
        db.close();
        indexedDB.deleteDatabase(dbName);
      }
    } catch (error) {
      result.indexedDB.error = describe(error);
    }

    try {
      const granted = await navigator.storage.persist();
      result.persist = { ok: true, value: granted, error: null };
    } catch (error) {
      result.persist.error = describe(error);
    }
    try {
      const persisted = await navigator.storage.persisted();
      result.persisted = { ok: true, value: persisted, error: null };
    } catch (error) {
      result.persisted.error = describe(error);
    }
    try {
      const { quota, usage } = await navigator.storage.estimate();
      result.estimate = { ok: true, value: { quota: quota ?? null, usage: usage ?? null }, error: null };
    } catch (error) {
      result.estimate.error = describe(error);
    }
    return result;
  }, { workerSource: syncAccessWorkerSource, everything });
}
