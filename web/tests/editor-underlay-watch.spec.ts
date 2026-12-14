import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { repositoryRoot } from "./support/environment.ts";
import { committedProject, drawn, launchWithProject, mapState, openInEditor, waitSaved } from "./support/mapPage.ts";

const IMAGE_A = readFileSync(resolve(repositoryRoot, "fixtures/underlay/image-a.png"));
const IMAGE_A_EDITED = Buffer.concat([IMAGE_A, Buffer.from("edited after the end of the image")]);
const IMAGE_A_HALF_SIZE = readFileSync(resolve(repositoryRoot, "fixtures/underlay/dpi-png-phys-4000.png"));

const RELOADED = "下絵が更新されたので読み直しました";
const CHANGED_EXTENT = "下絵の範囲が変わりました。位置を合わせ直すか、このまま使うかを選んでください";

async function storedHash(pane: Page): Promise<string | null> {
  const event = (JSON.parse(await committedProject(pane)) as { event: { underlays: { contentHash?: string }[] } }).event;
  return event.underlays[0].contentHash ?? null;
}

async function underlayWork(pane: Page): Promise<{ loads: number; relinks: number }> {
  return pane.evaluate(() => window.omstrEditorTesting!.underlayWork());
}

async function relink(pane: Page, buffer: Buffer): Promise<void> {
  const before = await underlayWork(pane);
  await pane.getByTestId("underlay-relink-file").setInputFiles({ name: "image-a.png", mimeType: "image/png", buffer });
  await expect.poll(async () => (await underlayWork(pane)).relinks).toBe(before.relinks + 1);
  await drawn(pane);
}

async function message(pane: Page): Promise<string | null> {
  const shown = (await mapState(pane)).message;
  return shown ? shown.text : null;
}

const RACE_ROUNDS = 120;
const RACE_TIMEOUT_MS = 240_000;
const RACE_STEP_MS = 0.5;
const RACE_OFFSETS = 20;

async function relinkWhileSaving(pane: Page, buffer: Buffer, offsetMs: number): Promise<string | null> {
  return pane.evaluate(
    async ({ base64, offsetMs }) => {
      const testing = window.omstrEditorTesting!;
      const shown = () => document.querySelector('[data-testid="page-message"]')?.textContent ?? "";
      const nextTask = () =>
        new Promise((resolve) => {
          const channel = new MessageChannel();
          channel.port1.onmessage = resolve;
          channel.port2.postMessage(null);
        });
      const input = document.querySelector<HTMLInputElement>('[data-testid="underlay-relink-file"]')!;
      const transfer = new DataTransfer();
      transfer.items.add(new File([Uint8Array.from(atob(base64), (char) => char.charCodeAt(0))], "image-a.png", { type: "image/png" }));
      input.files = transfer.files;
      const relinksBefore = testing.underlayWork().relinks;
      const saving = testing.saveNow();
      const relinkAt = performance.now() + offsetMs;
      while (performance.now() < relinkAt) await nextTask();
      input.dispatchEvent(new Event("change", { bubbles: true }));
      await saving;
      while (testing.underlayWork().relinks === relinksBefore && !shown().includes("読めませんでした")) await nextTask();
      return shown().includes("読めませんでした") ? shown() : null;
    },
    { base64: buffer.toString("base64"), offsetMs },
  );
}

async function reopen(pane: Page, label: string): Promise<void> {
  await waitSaved(pane);
  await pane.getByTestId("back-to-list").click();
  await pane.waitForURL(/\/projects/);
  const names = await pane.getByTestId("project-list").locator("li").evaluateAll((items) => items.map((item) => item.textContent ?? ""));
  await openInEditor(pane, names.findIndex((name) => name.includes(label)));
}

test.describe("下絵のファイルの見張り", () => {
  test("AReplacedMapFileIsReloadedOrAsksAboutItsExtent", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "underlay-watch");
    try {
      await pane.getByTestId("page-menu").selectOption("underlays");
      await pane.getByTestId("underlay-file").setInputFiles({ name: "image-a.png", mimeType: "image/png", buffer: IMAGE_A });
      await expect.poll(async () => (await mapState(pane)).underlays[0]?.status.kind).toBe("loaded");
      await drawn(pane);
      const added = await storedHash(pane);
      expect(added).not.toBeNull();
      const loadsAfterAdding = (await underlayWork(pane)).loads;

      await relink(pane, IMAGE_A);
      expect((await underlayWork(pane)).loads).toBe(loadsAfterAdding);
      expect(await message(pane)).toBeNull();
      expect(await storedHash(pane)).toBe(added);

      await relink(pane, IMAGE_A_EDITED);
      expect((await underlayWork(pane)).loads).toBe(loadsAfterAdding + 1);
      expect(await message(pane)).toBe(RELOADED);
      await expect(pane.getByTestId("page-message")).toContainText(RELOADED);
      expect((await mapState(pane)).underlays[0].status.kind).toBe("loaded");
      const reloaded = await storedHash(pane);
      expect(reloaded).not.toBe(added);
      expect((await mapState(pane)).undo.count).toBe(1);
      await pane.getByTestId("message-close").click();

      await relink(pane, IMAGE_A_HALF_SIZE);
      expect(await message(pane)).toBe(CHANGED_EXTENT);
      expect((await mapState(pane)).underlays[0].status.kind).toBe("changedExtent");
      expect(await storedHash(pane)).toBe(reloaded);

      await reopen(pane, "underlay-watch");
      await drawn(pane);
      expect(await message(pane)).toBe(CHANGED_EXTENT);
      expect((await mapState(pane)).underlays[0].status.kind).toBe("changedExtent");
    } finally {
      await projects.close();
    }
  });

  test("RelinkingWhileTheAutosaveWritesKeepsTheProjectReadable", async ({ playwright, browserName }) => {
    test.setTimeout(RACE_TIMEOUT_MS);
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "underlay-race");
    try {
      await pane.getByTestId("page-menu").selectOption("underlays");
      await pane.getByTestId("underlay-file").setInputFiles({ name: "image-a.png", mimeType: "image/png", buffer: IMAGE_A });
      await expect.poll(async () => (await mapState(pane)).underlays[0]?.status.kind).toBe("loaded");
      const failures: string[] = [];
      for (let round = 0; round < RACE_ROUNDS; round += 1) {
        const failure = await relinkWhileSaving(pane, IMAGE_A, (round % RACE_OFFSETS) * RACE_STEP_MS);
        if (failure) failures.push(`${round}: ${failure}`);
      }
      expect(failures).toEqual([]);

      await reopen(pane, "underlay-race");
      await drawn(pane);
      expect((await mapState(pane)).underlays[0].status.kind).toBe("loaded");
    } finally {
      await projects.close();
    }
  });
});
