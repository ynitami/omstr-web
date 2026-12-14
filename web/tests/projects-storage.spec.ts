import { readFileSync } from "node:fs";
import { expect, test, type Page } from "@playwright/test";
import { collectPageProblems } from "./support/pageProblems.ts";
import { openInEditor } from "./support/mapPage.ts";
import {
  acceptDialogs,
  type DialogAnswers,
  expectImported,
  importSwiftFolder,
  launchProjects,
  listItems,
  openedPage,
  openFirstProject,
  opfsSnapshot,
  projectIds,
  readOpfsFile,
  reopen,
  sha256Of,
  skipWithoutOpfs,
  storedMap,
  storedMeta,
  storedProjectJson,
  swiftFolder,
  syntheticMap,
  testing,
  waitReady,
  writeOpfsFiles,
} from "./support/projects.ts";

async function importSample(page: Page, label: string, dialogs?: DialogAnswers) {
  if (!dialogs) await acceptDialogs(page);
  await importSwiftFolder(page, swiftFolder(label).selected);
  await expectImported(page);
  await expect(page.getByTestId("opened-project")).toBeVisible();
  const [id] = await projectIds(page);
  return id;
}

async function eventNameIn(page: Page, id: string): Promise<string> {
  return JSON.parse(new TextDecoder().decode(await storedProjectJson(page, id))).event.name;
}

async function autosaved(page: Page) {
  await expect(page.getByTestId("autosave-status")).toHaveAttribute("data-status", "saved");
}

test.describe("端末内の保存", () => {
  test("取り込んだプロジェクトは、閉じて開き直しても一覧と中身が同じ", async ({ playwright, browserName }) => {
    let window = await launchProjects(playwright, browserName, "reopen-list");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const problems = collectPageProblems(window.page);
      const id = await importSample(window.page, "reopen-list");
      const listedBefore = await listItems(window.page).allTextContents();
      const eventName = await window.page.getByTestId("opened-event-name").textContent();
      const projectBefore = await storedProjectJson(window.page, id);
      expect(problems).toEqual([]);

      window = await reopen(window, playwright, browserName);
      await expect(listItems(window.page)).toHaveCount(1);
      expect(await listItems(window.page).allTextContents()).toEqual(listedBefore);
      await openFirstProject(window.page);
      await expect(window.page.getByTestId("opened-event-name")).toHaveText(eventName ?? "");
      await expect(window.page.getByTestId("opened-course-count")).toHaveText("4");
      expect(await storedProjectJson(window.page, id)).toEqual(projectBefore);
      expect(sha256Of((await storedMap(window.page, id, "underlay-map"))!)).toBe(sha256Of(readFileSync(syntheticMap)));
    } finally {
      await window.close();
    }
  });

  test("自動保存が二つのファイルの間で止まっても、開き直すと最後にきちんと書けた版を読む", async ({ playwright, browserName }) => {
    let window = await launchProjects(playwright, browserName, "torn-save");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const id = await importSample(window.page, "torn-save");
      await testing(window.page, "failNextSave", "InvalidStateError");
      await testing(window.page, "changeEventName", "書きかけの大会");
      await testing(window.page, "flushAutosave");
      await expect(window.page.getByTestId("autosave-status")).toHaveAttribute("data-status", "failed");
      expect(await eventNameIn(window.page, id)).toBe("Sample event");

      await testing(window.page, "holdNextSave");
      await testing(window.page, "changeEventName", "閉じる前の大会");
      void testing(window.page, "flushAutosave").catch(() => undefined);
      await expect(window.page.locator("body")).toHaveAttribute("data-save-held", "true");

      window = await reopen(window, playwright, browserName);
      await openFirstProject(window.page);
      await expect(window.page.getByTestId("opened-event-name")).toHaveText("Sample event");
      expect(await eventNameIn(window.page, id)).toBe("Sample event");
      expect((await storedMeta(window.page, id)).projectFile).toBe("project-1.json");
    } finally {
      await window.close();
    }
  });

  test("変えた直後にページが隠れると、待つ時間の前に書き切る", async ({ playwright, browserName }) => {
    let window = await launchProjects(playwright, browserName, "hidden-save");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const id = await importSample(window.page, "hidden-save");
      await testing(window.page, "changeEventName", "隠れる前の大会");
      await window.page.evaluate(() => {
        Object.defineProperty(document, "visibilityState", { configurable: true, get: () => "hidden" });
        document.dispatchEvent(new Event("visibilitychange"));
      });
      await expect(window.page.getByTestId("autosave-status")).toHaveAttribute("data-status", "saved", { timeout: 1000 });
      await testing(window.page, "changeEventName", "閉じる前の大会");
      await window.page.evaluate(() => globalThis.dispatchEvent(new PageTransitionEvent("pagehide", { persisted: false })));
      await expect(window.page.getByTestId("autosave-status")).toHaveAttribute("data-status", "saved", { timeout: 1000 });

      window = await reopen(window, playwright, browserName);
      expect(await eventNameIn(window.page, id)).toBe("閉じる前の大会");
      await openFirstProject(window.page);
      await expect(window.page.getByTestId("opened-event-name")).toHaveText("閉じる前の大会");
    } finally {
      await window.close();
    }
  });

  test("自動保存の失敗は日本語で出て、保存していない状態が残り、次の操作で書き直す", async ({ playwright, browserName }) => {
    let window = await launchProjects(playwright, browserName, "failed-save");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const id = await importSample(window.page, "failed-save");
      await testing(window.page, "failNextSave", "QuotaExceededError");
      await testing(window.page, "changeEventName", "容量の足りない大会");
      await testing(window.page, "flushAutosave");
      const status = window.page.getByTestId("autosave-status");
      await expect(status).toHaveAttribute("data-status", "failed");
      await expect(status).toContainText("空き容量が足りない");
      expect(await eventNameIn(window.page, id)).toBe("Sample event");

      await window.page.getByTestId("save-now").click();
      await autosaved(window.page);
      expect(await eventNameIn(window.page, id)).toBe("容量の足りない大会");

      await testing(window.page, "failNextSave", "InvalidStateError");
      await testing(window.page, "changeEventName", "次の変更で書く大会");
      await testing(window.page, "flushAutosave");
      await expect(status).toHaveAttribute("data-status", "failed");
      await testing(window.page, "changeEventName", "次の変更で書く大会");
      await autosaved(window.page);
      window = await reopen(window, playwright, browserName);
      expect(await eventNameIn(window.page, id)).toBe("次の変更で書く大会");
    } finally {
      await window.close();
    }
  });

  test("地図を書いている途中で取り込みが止まると、そのプロジェクトは一覧に出ず、端末にも残らない", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "torn-import");
    try {
      await skipWithoutOpfs(window.page, browserName);
      await acceptDialogs(window.page);
      await testing(window.page, "failImportAfterFirstMap", "QuotaExceededError");
      await importSwiftFolder(window.page, swiftFolder("torn-import").selected);
      await expect(window.page.getByTestId("import-status")).toHaveAttribute("data-kind", "quotaExceeded");
      await expect(window.page.getByTestId("import-status")).toContainText("空き容量が足りない");
      await expect(listItems(window.page)).toHaveCount(0);
      expect(await projectIds(window.page)).toEqual([]);
    } finally {
      await window.close();
    }
  });

  test("名前を変えても一覧の名前だけが変わり、project.json のバイト列と大会名は変わらない。知らない付帯のキーは残る", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "rename");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const dialogs = await acceptDialogs(window.page);
      const id = await importSample(window.page, "rename", dialogs);
      await expect(listItems(window.page).first().getByTestId("project-name")).toHaveText("sample");
      const meta = await storedMeta(window.page, id);
      await writeOpfsFiles(window.page, {
        [`omstr/projects/${id}/meta.json`]: new TextEncoder().encode(JSON.stringify({ ...meta, laterStageKey: { kept: true } })),
      });
      const projectBefore = await storedProjectJson(window.page, id);
      dialogs.promptAnswers.push("新しい名前");
      await listItems(window.page).first().getByTestId("rename-project").click();
      await expect(listItems(window.page).first().getByTestId("project-name")).toHaveText("新しい名前");
      await expect(window.page.getByTestId("opened-name")).toHaveText("新しい名前");
      await expect(window.page.getByTestId("opened-event-name")).toHaveText("Sample event");
      expect(await storedProjectJson(window.page, id)).toEqual(projectBefore);
      const after = await storedMeta(window.page, id);
      expect(after.name).toBe("新しい名前");
      expect(after.laterStageKey).toEqual({ kept: true });
    } finally {
      await window.close();
    }
  });
});

test.describe("二つのタブ", () => {
  test("同じプロジェクトを二つのページで開くと書けるのは一つだけで、二つ目が変えても端末に書かない", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "two-tabs");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const id = await importSample(window.page, "two-tabs");
      await expect(window.page.getByTestId("opened-project")).toHaveAttribute("data-mode", "writable");
      const second = await openedPage(window);
      await openFirstProject(second);
      await expect(second.getByTestId("opened-project")).toHaveAttribute("data-mode", "readOnly");
      await expect(second.getByTestId("opened-mode")).toContainText("別のタブで開いています");
      const before = await opfsSnapshot(second);
      await testing(second, "changeEventName", "二つ目のタブの大会");
      await testing(second, "flushAutosave");
      await second.waitForTimeout(2500);
      expect(await opfsSnapshot(second)).toEqual(before);
      expect(await eventNameIn(second, id)).toBe("Sample event");
    } finally {
      await window.close();
    }
  });

  test("書けるタブを閉じると、読むだけのタブが鍵を受け取り、端末から読み直してから書く", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "hand-over");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const id = await importSample(window.page, "hand-over");
      const second = await openedPage(window);
      await openFirstProject(second);
      await expect(second.getByTestId("opened-project")).toHaveAttribute("data-mode", "readOnly");
      await testing(second, "changeEventName", "読むだけのタブの古い変更");

      await testing(window.page, "changeEventName", "A で変えた大会");
      await testing(window.page, "flushAutosave");
      await window.page.close();

      await expect(second.getByTestId("opened-project")).toHaveAttribute("data-mode", "writable");
      await expect(second.getByTestId("opened-event-name")).toHaveText("A で変えた大会");
      expect(await testing<string>(second, "openedProjectJson")).toContain("A で変えた大会");
      await testing(second, "changeEventName", "B で続けた大会");
      await autosaved(second);
      expect(await eventNameIn(second, id)).toBe("B で続けた大会");
    } finally {
      await window.close();
    }
  });

  test("別のタブで開いているプロジェクトは一覧から消せず名前も変えられない。開いているタブが消すと戻らない", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "list-locks");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const id = await importSample(window.page, "list-locks");
      const second = await openedPage(window);
      second.on("dialog", (dialog) => void dialog.accept(dialog.type() === "prompt" ? "別の名前" : undefined));
      await listItems(second).first().getByTestId("remove-project").click();
      await expect(second.getByTestId("list-status")).toContainText("別のタブで開いています");
      await listItems(second).first().getByTestId("rename-project").click();
      await expect(second.getByTestId("list-status")).toContainText("別のタブで開いています");
      expect(await projectIds(second)).toEqual([id]);
      expect((await storedMeta(second, id)).name).toBe("sample");

      await testing(window.page, "changeEventName", "消す前の変更");
      await listItems(window.page).first().getByTestId("remove-project").click();
      await expect(listItems(window.page)).toHaveCount(0);
      await window.page.waitForTimeout(2500);
      expect(await projectIds(window.page)).toEqual([]);
      expect(await readOpfsFile(window.page, `omstr/projects/${id}/meta.json`)).toBeNull();
    } finally {
      await window.close();
    }
  });
});

for (const opened of ["projects", "editor"] as const) {
  test(`v-prototype の試作のデータは、${opened === "projects" ? "一覧" : "編集"}のページを開くと黙って消える`, async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, `prototype-forgotten-${opened}`);
    try {
      await skipWithoutOpfs(window.page, browserName);
      await importSample(window.page, `prototype-forgotten-${opened}`);
      await writeOpfsFiles(window.page, {
        "v-prototype/sample.ocd/map.ocd": new Uint8Array(readFileSync(syntheticMap)),
        "v-prototype/sample.ocd/course.json": new TextEncoder().encode('{"mapName":"sample.ocd"}'),
      });
      expect(Object.keys(await opfsSnapshot(window.page)).filter((path) => path.startsWith("v-prototype/"))).toContain("v-prototype/sample.ocd/map.ocd");
      const dialogs: string[] = [];
      window.page.on("dialog", (dialog) => {
        dialogs.push(dialog.message());
        void dialog.dismiss();
      });
      if (opened === "projects") {
        await window.page.reload();
        await waitReady(window.page);
      } else await openInEditor(window.page, 0);
      await expect.poll(async () => Object.keys(await opfsSnapshot(window.page)).filter((path) => path.startsWith("v-prototype/"))).toEqual([]);
      if (opened === "projects") await expect(listItems(window.page)).toHaveCount(1);
      expect(dialogs).toEqual([]);
    } finally {
      await window.close();
    }
  });
}
