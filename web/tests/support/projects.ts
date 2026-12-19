import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { expect, test, type BrowserContext, type BrowserType, type Page } from "@playwright/test";
import { distDir, repositoryRoot, testOutDir } from "./environment.ts";
import { freshProfileDir, launchDesktopPersistentContext, probeOpfs, removeProfileDir } from "./storageProbe.ts";
import { startSwitchableServer, type SwitchableServer } from "./switchableServer.ts";
export const syntheticMap = resolve(repositoryRoot, "fixtures/ocad/synthetic-without-text.ocd");
export const samplePhoto = resolve(repositoryRoot, "fixtures/underlay/image-b.jpg");
export const otherPhoto = resolve(repositoryRoot, "fixtures/underlay/image-a.png");

export function sampleProjectPath(folder: string): string {
  return folder === "format-v0"
    ? resolve(repositoryRoot, "fixtures/project-format/input/format-v0/project.json")
    : resolve(repositoryRoot, `fixtures/project-format/input/${folder}/sample.omstr/project.json`);
}

export function sha256Of(bytes: Uint8Array): string {
  return `sha256:${createHash("sha256").update(bytes).digest("hex")}`;
}

export type ProjectsWindow = {
  context: BrowserContext;
  page: Page;
  userDataDir: string;
  server: SwitchableServer;
  projectsUrl: string;
  close(): Promise<void>;
};

type BrowserTypes = { webkit: BrowserType; chromium: BrowserType; firefox: BrowserType };

export async function launchAt(
  playwright: BrowserTypes,
  browserName: string,
  userDataDir: string,
  server: SwitchableServer,
  screen: { deviceScaleFactor?: number } = {},
): Promise<ProjectsWindow> {
  const browserType = playwright[browserName as keyof BrowserTypes];
  const context = await launchDesktopPersistentContext(browserType, browserName, userDataDir, screen);
  const page = context.pages()[0] ?? (await context.newPage());
  const projectsUrl = projectsUrlOf(server);
  await page.goto(projectsUrl);
  await waitReady(page);
  await reloadPastTransientOpfsFailure(page);
  return {
    context,
    page,
    userDataDir,
    server,
    projectsUrl,
    close: async () => {
      await leaveOpfsEmptyForTheNextServerOnThisPort(context, projectsUrl);
      await context.close();
      await server.close();
      removeProfileDir(userDataDir);
    },
  };
}

export const projectsUrlOf = (server: SwitchableServer) => `${server.url}/projects.html`;

export async function storeWhere(page: Page): Promise<string | null> {
  return page.evaluate(() => (window as unknown as { omstrProjectsTesting: { where: string | null } }).omstrProjectsTesting.where);
}

export async function launchProjects(playwright: BrowserTypes, browserName: string, label: string, screen: { deviceScaleFactor?: number } = {}): Promise<ProjectsWindow> {
  const server = await startSwitchableServer(distDir, { pagesRedirects: true });
  const window = await launchAt(playwright, browserName, freshProfileDir(`${label}-${browserName}`), server, screen);
  await emptyOpfsLeftFromEarlierRuns(window.page);
  return window;
}

const closedPageLockWaitMs = 10_000;
const removeTriesWhileAHandleCloses = 5;

async function emptyOpfsOfThisOrigin(page: Page, closedPages: "waitForTheirLocks" | "none"): Promise<boolean> {
  return page.evaluate(
    async ({ lockWaitMs, removeTries, waitsForLocks }) => {
      const root = await navigator.storage?.getDirectory?.().catch(() => null);
      if (!root) return false;
      const pause = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
      const locksOfClosedPages = async () => {
        const state = await navigator.locks.query();
        return [...(state.held ?? []), ...(state.pending ?? [])].map((lock) => lock.name ?? "");
      };
      const waitingSince = Date.now();
      while (waitsForLocks && (await locksOfClosedPages()).length > 0) {
        if (Date.now() - waitingSince > lockWaitMs) throw new Error(`closed pages still hold ${(await locksOfClosedPages()).join(", ")}`);
        await pause(20);
      }
      const namesIn = async () => {
        const names: string[] = [];
        for await (const name of (root as unknown as { keys(): AsyncIterable<string> }).keys()) names.push(name);
        return names;
      };
      const removeLettingGoHandlesClose = async (name: string) => {
        for (let tried = 1; ; tried++) {
          try {
            return await root.removeEntry(name, { recursive: true });
          } catch (error) {
            if ((error as Error).name !== "NoModificationAllowedError" || tried >= removeTries) throw error;
            await pause(100);
          }
        }
      };
      const names = await namesIn();
      for (const name of names) await removeLettingGoHandlesClose(name);
      const left = await namesIn();
      if (left.length > 0) throw new Error(`OPFS still holds ${left.join(", ")}`);
      return names.length > 0;
    },
    { lockWaitMs: closedPageLockWaitMs, removeTries: removeTriesWhileAHandleCloses, waitsForLocks: closedPages === "waitForTheirLocks" },
  );
}

async function leaveOpfsEmptyForTheNextServerOnThisPort(context: BrowserContext, projectsUrl: string): Promise<void> {
  const page = await context.newPage();
  for (const other of context.pages()) if (other !== page) await other.close();
  await page.goto(new URL("/favicon.png", projectsUrl).href);
  await emptyOpfsOfThisOrigin(page, "waitForTheirLocks");
}

async function emptyOpfsLeftFromEarlierRuns(page: Page): Promise<void> {
  if (!(await emptyOpfsOfThisOrigin(page, "none"))) return;
  await page.reload();
  await waitReady(page);
}

const transientOpfsFailure = "The operation failed for an unknown transient reason";
const reloadsPastTransientOpfsFailure = 3;

async function reloadPastTransientOpfsFailure(page: Page): Promise<void> {
  const storageStatus = page.getByTestId("storage-status");
  for (let reload = 0; reload < reloadsPastTransientOpfsFailure; reload++) {
    if (!(await storageStatus.textContent())?.includes(transientOpfsFailure)) return;
    await page.reload();
    await waitReady(page);
  }
  await expect(storageStatus, `${reloadsPastTransientOpfsFailure} 回読み直しても OPFS の一時的な失敗が続いた`).not.toContainText(transientOpfsFailure);
}

export async function waitReady(page: Page): Promise<void> {
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true");
}

export async function skipWithoutOpfs(page: Page, browserName: string): Promise<void> {
  const opfs = await probeOpfs(page);
  test.skip(!(opfs.getDirectory.ok && opfs.createWritable.ok), `${browserName} の持続するコンテキストで OPFS が動かない（${JSON.stringify(opfs)}）`);
}

export async function reopen(window: ProjectsWindow, playwright: BrowserTypes, browserName: string): Promise<ProjectsWindow> {
  await window.context.close();
  return launchAt(playwright, browserName, window.userDataDir, window.server);
}

export async function openedPage(window: ProjectsWindow): Promise<Page> {
  const page = await window.context.newPage();
  await page.goto(window.projectsUrl);
  await waitReady(page);
  return page;
}

export function workFolder(label: string): string {
  const parent = resolve(testOutDir, "work");
  mkdirSync(parent, { recursive: true });
  return mkdtempSync(resolve(parent, `${label}-`));
}

export function placeFile(root: string, path: string, source: string | Uint8Array): string {
  const target = resolve(root, path);
  mkdirSync(dirname(target), { recursive: true });
  if (typeof source === "string") copyFileSync(source, target);
  else writeFileSync(target, source);
  return target;
}

export function swiftFolder(label: string, sample = "format-v9", project?: Uint8Array): { root: string; selected: string } {
  const work = workFolder(label);
  const root = resolve(work, "root");
  placeFile(root, "proj/sample.omstr/project.json", project ?? readFileSync(sampleProjectPath(sample)));
  placeFile(root, "proj/photo.jpg", samplePhoto);
  placeFile(root, "maps/MAP.ocd", syntheticMap);
  return { root, selected: root };
}

export function projectWithHashes(sample: string, hashes: Record<string, string | null>): Uint8Array {
  const project = JSON.parse(readFileSync(sampleProjectPath(sample), "utf8"));
  for (const underlay of project.event.underlays) {
    if (!(underlay.id in hashes)) continue;
    const hash = hashes[underlay.id];
    if (hash === null) delete underlay.contentHash;
    else underlay.contentHash = hash;
  }
  return new TextEncoder().encode(JSON.stringify(project, null, 2));
}

async function importsDone(page: Page): Promise<number> {
  return Number((await page.getByTestId("import-status").getAttribute("data-done")) ?? "0");
}

async function waitForNextImport(page: Page, before: number): Promise<void> {
  await expect(page.getByTestId("import-status")).toHaveAttribute("data-done", String(before + 1));
}

async function pickAndWaitForImport(page: Page, pick: () => Promise<void>): Promise<void> {
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true");
  const before = await importsDone(page);
  const picking = pick().catch(() => undefined);
  await waitForNextImport(page, before);
  await Promise.race([picking, page.waitForTimeout(2000)]);
}

export async function pickFileThatMayAsk(page: Page, testId: string, file: string): Promise<void> {
  const picking = page.getByTestId(testId).setInputFiles(file).catch(() => undefined);
  await Promise.race([picking, page.waitForTimeout(2000)]);
}

export async function importSwiftFolder(page: Page, folder: string): Promise<void> {
  await pickAndWaitForImport(page, () => page.getByTestId("swift-folder").setInputFiles(folder));
}

export async function importArchive(page: Page, file: string | { name: string; buffer: Buffer }): Promise<void> {
  const input = page.getByTestId("archive-file");
  await pickAndWaitForImport(page, () =>
    typeof file === "string" ? input.setInputFiles(file) : input.setInputFiles({ name: file.name, mimeType: "application/zip", buffer: file.buffer }),
  );
}

export async function expectImported(page: Page): Promise<void> {
  await expect(page.getByTestId("import-status")).toHaveAttribute("data-kind", "imported");
}

export type DialogAnswers = { seen: string[]; promptAnswers: string[] };

export async function acceptDialogs(page: Page): Promise<DialogAnswers> {
  const answers: DialogAnswers = { seen: [], promptAnswers: [] };
  page.on("dialog", (dialog) => {
    answers.seen.push(dialog.message());
    void dialog.accept(dialog.type() === "prompt" ? (answers.promptAnswers.shift() ?? dialog.defaultValue()) : undefined);
  });
  return answers;
}

export function listItems(page: Page) {
  return page.getByTestId("project-list").locator("li");
}

export async function opfsSnapshot(page: Page): Promise<Record<string, string>> {
  return page.evaluate(async () => {
    const found: Record<string, string> = {};
    const walk = async (folder: FileSystemDirectoryHandle, prefix: string) => {
      for await (const [name, handle] of folder.entries()) {
        const path = `${prefix}${name}`;
        if (handle.kind === "directory") {
          found[`${path}/`] = "folder";
          await walk(handle, `${path}/`);
        } else {
          const bytes = new Uint8Array(await (await handle.getFile()).arrayBuffer());
          const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
          found[path] = Array.from(digest, (byte) => byte.toString(16).padStart(2, "0")).join("");
        }
      }
    };
    await walk(await navigator.storage.getDirectory(), "");
    return found;
  });
}

export async function readOpfsFile(page: Page, path: string): Promise<Uint8Array | null> {
  const bytes = await page.evaluate(async (path) => {
    const parts = path.split("/");
    let folder = await navigator.storage.getDirectory();
    try {
      for (const part of parts.slice(0, -1)) folder = await folder.getDirectoryHandle(part);
      const file = await (await folder.getFileHandle(parts[parts.length - 1])).getFile();
      return Array.from(new Uint8Array(await file.arrayBuffer()));
    } catch {
      return null;
    }
  }, path);
  return bytes ? new Uint8Array(bytes) : null;
}

export async function writeOpfsFiles(page: Page, files: Record<string, Uint8Array>): Promise<void> {
  const encoded = Object.fromEntries(Object.entries(files).map(([path, bytes]) => [path, Array.from(bytes)]));
  await page.evaluate(async (files) => {
    for (const [path, bytes] of Object.entries(files)) {
      const parts = path.split("/");
      let folder = await navigator.storage.getDirectory();
      for (const part of parts.slice(0, -1)) folder = await folder.getDirectoryHandle(part, { create: true });
      const writable = await (await folder.getFileHandle(parts[parts.length - 1], { create: true })).createWritable();
      await writable.write(new Uint8Array(bytes));
      await writable.close();
    }
  }, encoded);
}

export async function projectIds(page: Page): Promise<string[]> {
  return page.evaluate(async () => {
    const ids: string[] = [];
    try {
      const projects = await (await (await navigator.storage.getDirectory()).getDirectoryHandle("omstr")).getDirectoryHandle("projects");
      for await (const [name, handle] of projects.entries()) if (handle.kind === "directory") ids.push(name);
    } catch {
      return ids;
    }
    return ids.sort();
  });
}

export async function storedMeta(page: Page, id: string): Promise<Record<string, unknown>> {
  const bytes = await readOpfsFile(page, `omstr/projects/${id}/meta.json`);
  if (!bytes) throw new Error(`meta.json of ${id} is missing`);
  return JSON.parse(new TextDecoder().decode(bytes));
}

export async function storedProjectJson(page: Page, id: string): Promise<Uint8Array> {
  const meta = await storedMeta(page, id);
  const bytes = await readOpfsFile(page, `omstr/projects/${id}/${meta.projectFile}`);
  if (!bytes) throw new Error(`${meta.projectFile} of ${id} is missing`);
  return bytes;
}

export async function storedMap(page: Page, id: string, underlayId: string): Promise<Uint8Array | null> {
  const meta = await storedMeta(page, id);
  const name = (meta.maps as Record<string, string>)[underlayId];
  return name ? readOpfsFile(page, `omstr/projects/${id}/maps/${name}`) : null;
}

export async function encodedLikeTheApp(page: Page, projectJson: Uint8Array): Promise<string> {
  return page.evaluate((bytes) => {
    const testing = (window as unknown as { omstrProjectsTesting: { encoded(bytes: Uint8Array): string } }).omstrProjectsTesting;
    return testing.encoded(new Uint8Array(bytes));
  }, Array.from(projectJson));
}

export async function testing<T>(page: Page, action: string, ...args: unknown[]): Promise<T> {
  return page.evaluate(
    ({ action, args }) => {
      const hooks = (window as unknown as { omstrProjectsTesting: Record<string, (...values: unknown[]) => unknown> }).omstrProjectsTesting;
      const converted = args.map((value) => (Array.isArray(value) && value.every((item) => typeof item === "number") ? new Uint8Array(value) : value));
      return hooks[action](...converted) as T;
    },
    { action, args: args.map((value) => (value instanceof Uint8Array ? Array.from(value) : value)) },
  );
}

export async function openFirstProject(page: Page): Promise<void> {
  await listItems(page).first().getByTestId("open-project").click();
  await expect(page.getByTestId("opened-project")).toBeVisible();
}

export async function exportDownload(page: Page): Promise<{ path: string; name: string; bytes: Uint8Array }> {
  const downloadEvent = page.waitForEvent("download");
  await page.getByTestId("export-download").click();
  const download = await downloadEvent;
  const path = resolve(workFolder("download"), download.suggestedFilename());
  await download.saveAs(path);
  return { path, name: download.suggestedFilename(), bytes: new Uint8Array(readFileSync(path)) };
}

