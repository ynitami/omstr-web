import { expect, test, type Page } from "@playwright/test";
import {
  acceptDialogs,
  exportDownload,
  expectImported,
  importSwiftFolder,
  launchProjects,
  listItems,
  openFirstProject,
  projectIds,
  readOpfsFile,
  reopen,
  skipWithoutOpfs,
  storedMeta,
  swiftFolder,
  testing,
  writeOpfsFiles,
} from "./support/projects.ts";
import { zipEntries } from "./support/zipFiles.ts";

const TARGET = "save-target/大会.omz";

async function pickOpfsTarget(page: Page) {
  await page.evaluate((path) => {
    const parts = path.split("/");
    (window as unknown as { showSaveFilePicker: (options: unknown) => Promise<FileSystemFileHandle> }).showSaveFilePicker = async (options) => {
      document.body.dataset.savePickerOptions = JSON.stringify(options);
      const root = await navigator.storage.getDirectory();
      const folder = await root.getDirectoryHandle(parts[0], { create: true });
      return folder.getFileHandle(parts[1], { create: true });
    };
  }, TARGET);
}

async function pickerOptions(page: Page, picker: "save" | "open") {
  return JSON.parse((await page.locator("body").getAttribute(`data-${picker}-picker-options`))!);
}

async function refusePicker(page: Page) {
  await page.evaluate(() => {
    (window as unknown as { showSaveFilePicker: () => Promise<never> }).showSaveFilePicker = async () => {
      throw new Error("the remembered handle should be used");
    };
  });
}

async function permissionAnswers(page: Page, query: PermissionState, request: PermissionState) {
  await page.evaluate(
    ({ query, request }) => {
      const prototype = FileSystemHandle.prototype as unknown as Record<string, unknown>;
      prototype.queryPermission = async () => query;
      prototype.requestPermission = async () => {
        document.body.dataset.permissionRequested = "true";
        return request;
      };
    },
    { query, request },
  );
}

async function targetEventName(page: Page): Promise<string | null> {
  const bytes = await readOpfsFile(page, TARGET);
  if (!bytes || bytes.length === 0) return null;
  return JSON.parse(new TextDecoder().decode(zipEntries(bytes).get("project.json"))).event.name;
}

async function targetLastModified(page: Page): Promise<number> {
  return page.evaluate(async (path) => {
    const [folder, name] = path.split("/");
    const root = await navigator.storage.getDirectory();
    return (await (await (await root.getDirectoryHandle(folder)).getFileHandle(name)).getFile()).lastModified;
  }, TARGET);
}

async function importSample(page: Page, label: string) {
  await acceptDialogs(page);
  await importSwiftFolder(page, swiftFolder(label).selected);
  await expectImported(page);
  const [id] = await projectIds(page);
  return id;
}

test.describe("元のファイルへの上書き保存", () => {
  test("Chrome では選んだファイルに上書き保存し、開き直しても覚えた handle で同じファイルに書く。許しを聞き直し、断られたら書かない", async ({ playwright, browserName }) => {
    test.skip(browserName !== "chromium", "File System Access の showSaveFilePicker は Chromium だけにある");
    let window = await launchProjects(playwright, browserName, "save-in-place");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const id = await importSample(window.page, "save-in-place");
      await expect(window.page.getByTestId("save-in-place")).toBeVisible();
      await pickOpfsTarget(window.page);
      await window.page.getByTestId("save-in-place").click();
      await expect(window.page.getByTestId("opened-status")).toContainText("に保存しました");
      expect(await targetEventName(window.page)).toBe("Sample event");
      expect(await pickerOptions(window.page, "save")).toMatchObject({ suggestedName: "sample.omz", types: [{ accept: { "application/zip": [".omz"] } }] });
      const meta = await storedMeta(window.page, id);
      expect(meta.changedSinceExport).toBe(false);
      expect(meta.saveHandleKey).toEqual(expect.any(String));
      await expect(listItems(window.page).first().getByTestId("unexported")).toContainText("書き出した後の変更はありません");

      window = await reopen(window, playwright, browserName);
      await openFirstProject(window.page);
      await refusePicker(window.page);
      await permissionAnswers(window.page, "prompt", "granted");
      await testing(window.page, "changeEventName", "開き直して変えた大会");
      await expect(listItems(window.page).first().getByTestId("unexported")).toContainText("書き出していない変更があります");
      await window.page.getByTestId("save-in-place").click();
      await expect(window.page.getByTestId("opened-status")).toContainText("に保存しました");
      await expect(window.page.locator("body")).toHaveAttribute("data-permission-requested", "true");
      expect(await targetEventName(window.page)).toBe("開き直して変えた大会");

      await permissionAnswers(window.page, "prompt", "denied");
      await testing(window.page, "changeEventName", "断られた大会");
      await window.page.getByTestId("save-in-place").click();
      await expect(window.page.getByTestId("opened-status")).toContainText("書き込みが許されなかった");
      await expect(window.page.getByTestId("opened-status")).toContainText("書き出し（ダウンロード）");
      expect(await targetEventName(window.page)).toBe("開き直して変えた大会");
    } finally {
      await window.close();
    }
  });

  test("上書きできる形で開く窓は .omz と以前の .omstrz を選べる", async ({ playwright, browserName }) => {
    test.skip(browserName !== "chromium", "File System Access の showOpenFilePicker は Chromium だけにある");
    const window = await launchProjects(playwright, browserName, "open-types");
    try {
      await skipWithoutOpfs(window.page, browserName);
      await window.page.evaluate(() => {
        (window as unknown as { showOpenFilePicker: (options: unknown) => Promise<never> }).showOpenFilePicker = async (options) => {
          document.body.dataset.openPickerOptions = JSON.stringify(options);
          throw new DOMException("closed", "AbortError");
        };
      });
      await window.page.getByTestId("open-archive-with-handle").click();
      await expect(window.page.locator("body")).toHaveAttribute("data-open-picker-options", /omz/);
      expect(await pickerOptions(window.page, "open")).toMatchObject({ types: [{ accept: { "application/zip": [".omz", ".omstrz"] } }] });
    } finally {
      await window.close();
    }
  });

  test("上書きする先のファイルがほかで変えられていたら、書き潰さずに知らせる", async ({ playwright, browserName }) => {
    test.skip(browserName !== "chromium", "File System Access の showSaveFilePicker は Chromium だけにある");
    const window = await launchProjects(playwright, browserName, "save-clobber");
    try {
      await skipWithoutOpfs(window.page, browserName);
      await importSample(window.page, "save-clobber");
      await pickOpfsTarget(window.page);
      await window.page.getByTestId("save-in-place").click();
      await expect(window.page.getByTestId("opened-status")).toContainText("に保存しました");
      await window.page.waitForTimeout(50);
      const changedElsewhere = new TextEncoder().encode("changed by another app");
      await writeOpfsFiles(window.page, { [TARGET]: changedElsewhere });
      await testing(window.page, "changeEventName", "書き潰したくない大会");
      await window.page.getByTestId("save-in-place").click();
      await expect(window.page.getByTestId("opened-status")).toContainText("ほかで変えられています");
      expect(await readOpfsFile(window.page, TARGET)).toEqual(changedElsewhere);
    } finally {
      await window.close();
    }
  });

  test("上書きする先のファイルが同じ大きさのまま時刻だけ変わっていても、書き潰さずに知らせる", async ({ playwright, browserName }) => {
    test.skip(browserName !== "chromium", "File System Access の showSaveFilePicker は Chromium だけにある");
    const window = await launchProjects(playwright, browserName, "save-touched");
    try {
      await skipWithoutOpfs(window.page, browserName);
      await importSample(window.page, "save-touched");
      await pickOpfsTarget(window.page);
      await window.page.getByTestId("save-in-place").click();
      await expect(window.page.getByTestId("opened-status")).toContainText("に保存しました");
      const saved = (await readOpfsFile(window.page, TARGET))!;
      const savedAt = await targetLastModified(window.page);
      await expect.poll(async () => {
        await writeOpfsFiles(window.page, { [TARGET]: saved });
        return targetLastModified(window.page);
      }).toBeGreaterThan(savedAt);
      await testing(window.page, "changeEventName", "時刻だけ変わった先に書きたい大会");
      await window.page.getByTestId("save-in-place").click();
      await expect(window.page.getByTestId("opened-status")).toContainText("ほかで変えられています");
      expect(await targetEventName(window.page)).toBe("Sample event");
    } finally {
      await window.close();
    }
  });

  test("Safari（WebKit）では上書き保存の口を出さず、ダウンロードの書き出しが通る", async ({ playwright, browserName }) => {
    test.skip(browserName !== "webkit", "WebKit には File System Access の保存の窓が無いことを確かめる");
    const window = await launchProjects(playwright, browserName, "save-webkit");
    try {
      await skipWithoutOpfs(window.page, browserName);
      await importSample(window.page, "save-webkit");
      await expect(window.page.getByTestId("save-in-place")).toBeHidden();
      await expect(window.page.getByTestId("save-as")).toBeHidden();
      await expect(window.page.getByTestId("open-archive-with-handle")).toBeHidden();
      const exported = await exportDownload(window.page);
      expect(exported.name).toBe("sample.omz");
      expect(zipEntries(exported.bytes).has("project.json")).toBe(true);
    } finally {
      await window.close();
    }
  });
});

test("ダウンロードの書き出しは「始めた」として控え、保存できたと押すまで書き出していない変更の表示を消さない", async ({ playwright, browserName }) => {
  const window = await launchProjects(playwright, browserName, "download-record");
  try {
    await skipWithoutOpfs(window.page, browserName);
    const id = await importSample(window.page, "download-record");
    await expect(window.page.getByTestId("export-reminder")).toContainText("書き出していない変更があります");
    await exportDownload(window.page);
    await expect(window.page.getByTestId("export-reminder")).toContainText("書き出しを始めましたが、保存できたかは確かめていません");
    const started = await storedMeta(window.page, id);
    expect(started.exportStartedAt).toEqual(expect.any(String));
    expect(started.exportedAt).toBeNull();
    expect(started.changedSinceExport).toBe(true);
    await window.page.getByTestId("confirm-exported").click();
    await expect(window.page.getByTestId("export-reminder")).toContainText("書き出した後の変更はありません");
    const confirmed = await storedMeta(window.page, id);
    expect(confirmed.changedSinceExport).toBe(false);
    expect(confirmed.exportedAt).toEqual(expect.any(String));
    await testing(window.page, "changeEventName", "書き出した後の変更");
    await expect(listItems(window.page).first().getByTestId("unexported")).toContainText("書き出していない変更があります");
  } finally {
    await window.close();
  }
});

test("書き出しを始めたあとに変えてから「保存できた」と押しても、書き出していない変更の表示は消さない", async ({ playwright, browserName }) => {
  const window = await launchProjects(playwright, browserName, "download-then-change");
  try {
    await skipWithoutOpfs(window.page, browserName);
    const id = await importSample(window.page, "download-then-change");
    await exportDownload(window.page);
    await expect(window.page.getByTestId("confirm-exported")).toBeVisible();
    const started = (await storedMeta(window.page, id)).exportStartedAt;
    expect(started).toEqual(expect.any(String));
    await testing(window.page, "changeEventName", "書き出しのあとに変えた大会");
    await testing(window.page, "flushAutosave");
    await window.page.getByTestId("confirm-exported").click();
    await expect(window.page.getByTestId("opened-status")).toContainText("まだ書き出していない");
    await expect(window.page.getByTestId("export-reminder")).toContainText("書き出していない変更があります");
    await expect(listItems(window.page).first().getByTestId("unexported")).toContainText("書き出していない変更があります");
    const meta = await storedMeta(window.page, id);
    expect(meta.changedSinceExport).toBe(true);
    expect(meta.exportedAt).toBe(started);
  } finally {
    await window.close();
  }
});

test("端末の控えにプロジェクトに無い下絵の地図が残っていても、書き出しは通り、その地図を zip に入れない", async ({ playwright, browserName }) => {
  let window = await launchProjects(playwright, browserName, "export-leftover-map");
  try {
    await skipWithoutOpfs(window.page, browserName);
    const id = await importSample(window.page, "export-leftover-map");
    const meta = await storedMeta(window.page, id);
    const leftover = "6B28A753-0000-4000-8000-000000000000";
    const leftoverFile = `map-${leftover}`;
    await writeOpfsFiles(window.page, {
      [`omstr/projects/${id}/maps/${leftoverFile}`]: new Uint8Array([1, 2, 3]),
      [`omstr/projects/${id}/meta.json`]: new TextEncoder().encode(JSON.stringify({ ...meta, maps: { ...(meta.maps as Record<string, string>), [leftover]: leftoverFile } }, null, 2)),
    });
    window = await reopen(window, playwright, browserName);
    await openFirstProject(window.page);
    const exported = await exportDownload(window.page);
    await expect(window.page.getByTestId("opened-status")).toContainText("書き出しを始めました");
    const entries = zipEntries(exported.bytes);
    const manifest = JSON.parse(new TextDecoder().decode(entries.get("manifest.json"))) as { maps: Record<string, string> };
    expect(Object.keys(manifest.maps).sort()).toEqual(["underlay-map", "underlay-photo"]);
    expect([...entries.keys()].some((name) => name.includes(leftover))).toBe(false);
  } finally {
    await window.close();
  }
});
