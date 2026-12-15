import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { repositoryRoot } from "./support/environment.ts";
import {
  acceptDialogs,
  encodedLikeTheApp,
  exportDownload,
  expectImported,
  importArchive,
  importSwiftFolder,
  launchProjects,
  listItems,
  pickFileThatMayAsk,
  otherPhoto,
  placeFile,
  projectIds,
  projectWithHashes,
  samplePhoto,
  sampleProjectPath,
  sha256Of,
  skipWithoutOpfs,
  storedMap,
  storedMeta,
  syntheticMap,
  testing,
  workFolder,
} from "./support/projects.ts";
import { manifestOf, storedZip, zipEntries } from "./support/zipFiles.ts";

const SWIFT_SAMPLES = ["format-v1", "format-v2", "format-v3", "format-v4", "format-v4-m4a", "format-v5", "format-v6", "format-v7", "format-v8", "format-v9", "format-v10", "format-v11"];

function underlayItem(page: Page, id: string) {
  return page.getByTestId("opened-underlays").locator(`li[data-underlay-id="${id}"]`);
}

async function openedJson(page: Page): Promise<string> {
  return (await testing<string | null>(page, "openedProjectJson")) ?? "";
}

function deepRoot(label: string, project: Uint8Array = new Uint8Array(readFileSync(sampleProjectPath("format-v9")))): string {
  const root = resolve(workFolder(label), "root");
  placeFile(root, "proj/sample.omstr/project.json", project);
  placeFile(root, "proj/photo.jpg", samplePhoto);
  placeFile(root, "maps/MAP.ocd", syntheticMap);
  return root;
}

test.describe("Swift 版のフォルダの取り込み", () => {
  test("下絵の相対パスはパッケージの親から解き、地図はバイトで等しく、下絵の欄を書き換えない", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "swift-deep");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const dialogs = await acceptDialogs(window.page);
      await importSwiftFolder(window.page, deepRoot("swift-deep"));
      await expectImported(window.page);
      await expect(underlayItem(window.page, "underlay-map")).toHaveAttribute("data-present", "true");
      await expect(underlayItem(window.page, "underlay-photo")).toHaveAttribute("data-present", "true");
      expect(dialogs.seen).toHaveLength(1);
      const [id] = await projectIds(window.page);
      expect(sha256Of((await storedMap(window.page, id, "underlay-map"))!)).toBe(sha256Of(readFileSync(syntheticMap)));
      expect(sha256Of((await storedMap(window.page, id, "underlay-photo"))!)).toBe(sha256Of(readFileSync(samplePhoto)));
      const original = await encodedLikeTheApp(window.page, new Uint8Array(readFileSync(sampleProjectPath("format-v9"))));
      expect(await openedJson(window.page)).toBe(original);
      const underlays = JSON.parse(await openedJson(window.page)).event.underlays;
      expect(underlays.map((underlay: Record<string, unknown>) => [underlay.relativePath, underlay.bookmark ?? null, underlay.contentHash ?? null])).toEqual([
        ["../maps/MAP.ocd", null, "sha256:0000"],
        ["photo.jpg", null, null],
      ]);
    } finally {
      await window.close();
    }
  });

  test("パッケージの親を選ぶと、それより上を指す ../maps/MAP.ocd は、中の紛らわしい同じ名前のファイルを使わず「無い」になる", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "swift-outside");
    try {
      await skipWithoutOpfs(window.page, browserName);
      await acceptDialogs(window.page);
      const root = deepRoot("swift-outside");
      placeFile(root, "proj/maps/MAP.ocd", otherPhoto);
      await importSwiftFolder(window.page, resolve(root, "proj"));
      await expectImported(window.page);
      await expect(underlayItem(window.page, "underlay-map")).toHaveAttribute("data-present", "false");
      await expect(underlayItem(window.page, "underlay-photo")).toHaveAttribute("data-present", "true");
      await expect(window.page.getByTestId("import-status")).toContainText("選んだフォルダの外を指しています");
    } finally {
      await window.close();
    }
  });

  test(".omstr のフォルダそのものを選ぶと、地図を「無い」として取り込み、親のフォルダを選ぶよう知らせる。あとで地図を足せる", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "swift-package-only");
    try {
      await skipWithoutOpfs(window.page, browserName);
      await acceptDialogs(window.page);
      const root = deepRoot("swift-package-only");
      await importSwiftFolder(window.page, resolve(root, "proj/sample.omstr"));
      await expectImported(window.page);
      await expect(window.page.getByTestId("import-status")).toContainText("親のフォルダを選ぶ");
      await expect(underlayItem(window.page, "underlay-map")).toHaveAttribute("data-present", "false");
      await expect(underlayItem(window.page, "underlay-photo")).toHaveAttribute("data-present", "false");
      await pickFileThatMayAsk(window.page, "add-map-underlay-map", resolve(root, "maps/MAP.ocd"));
      await expect(underlayItem(window.page, "underlay-map")).toHaveAttribute("data-present", "true");
      const [id] = await projectIds(window.page);
      expect(sha256Of((await storedMap(window.page, id, "underlay-map"))!)).toBe(sha256Of(readFileSync(syntheticMap)));
    } finally {
      await window.close();
    }
  });

  test("ファイル名は NFC にそろえて比べ、大文字小文字だけが違う名前は一つに決まるときに使う", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "swift-names");
    try {
      await skipWithoutOpfs(window.page, browserName);
      await acceptDialogs(window.page);
      const project = JSON.parse(readFileSync(sampleProjectPath("format-v9"), "utf8"));
      project.event.underlays[0].relativePath = "../地図/ガイド.ocd".normalize("NFC");
      project.event.underlays[1].relativePath = "Photo.JPG";
      const root = resolve(workFolder("swift-names"), "root");
      placeFile(root, "proj/sample.omstr/project.json", new TextEncoder().encode(JSON.stringify(project)));
      placeFile(root, "地図/ガイド.ocd".normalize("NFD"), syntheticMap);
      placeFile(root, "proj/photo.jpg", samplePhoto);
      await importSwiftFolder(window.page, root);
      await expectImported(window.page);
      await expect(underlayItem(window.page, "underlay-map")).toHaveAttribute("data-present", "true");
      await expect(underlayItem(window.page, "underlay-photo")).toHaveAttribute("data-present", "true");
    } finally {
      await window.close();
    }
  });

  test(".omstr が二つあれば、黙って一つを選ばず、両方を別々のプロジェクトとして取り込む", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "swift-two");
    try {
      await skipWithoutOpfs(window.page, browserName);
      await acceptDialogs(window.page);
      const root = deepRoot("swift-two");
      placeFile(root, "other/second.omstr/project.json", sampleProjectPath("format-v8"));
      await importSwiftFolder(window.page, root);
      await expectImported(window.page);
      await expect(window.page.getByTestId("import-status")).toContainText("2 件の .omstr を、それぞれ別のプロジェクトとして取り込みました");
      await expect(listItems(window.page)).toHaveCount(2);
      expect((await listItems(window.page).getByTestId("project-name").allTextContents()).sort()).toEqual(["sample", "second"]);
    } finally {
      await window.close();
    }
  });

  test("下絵の hash が合えば黙って使い、違えば使うかを聞く。足すときも同じ比べをかけ、種類の違うファイルは断る", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "swift-hash");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const dialogs = await acceptDialogs(window.page);
      const matching = projectWithHashes("format-v9", {
        "underlay-map": sha256Of(readFileSync(syntheticMap)),
        "underlay-photo": sha256Of(readFileSync(otherPhoto)),
      });
      await importSwiftFolder(window.page, deepRoot("swift-hash", matching));
      await expectImported(window.page);
      expect(dialogs.seen).toHaveLength(1);
      expect(dialogs.seen[0]).toContain("underlay-photo");
      await expect(underlayItem(window.page, "underlay-map")).toHaveAttribute("data-present", "true");

      const declined = await launchProjects(playwright, browserName, "swift-hash-declined");
      try {
        declined.page.on("dialog", (dialog) => void dialog.dismiss());
        await importSwiftFolder(declined.page, deepRoot("swift-hash-declined", matching));
        await expectImported(declined.page);
        await expect(underlayItem(declined.page, "underlay-photo")).toHaveAttribute("data-present", "false");
        await expect(declined.page.getByTestId("import-status")).toContainText("中身が違うので使いませんでした");
        await declined.page.getByTestId("add-map-underlay-photo").setInputFiles(syntheticMap);
        await expect(declined.page.getByTestId("opened-status")).toContainText("種類（image）のファイルではない");
        await expect(underlayItem(declined.page, "underlay-photo")).toHaveAttribute("data-present", "false");
        await pickFileThatMayAsk(declined.page, "add-map-underlay-photo", samplePhoto);
        await expect(declined.page.getByTestId("opened-status")).toContainText("足しませんでした");
        await pickFileThatMayAsk(declined.page, "add-map-underlay-photo", otherPhoto);
        await expect(underlayItem(declined.page, "underlay-photo")).toHaveAttribute("data-present", "true");
      } finally {
        await declined.close();
      }
    } finally {
      await window.close();
    }
  });

  test("拡張子の違う地図を足すと relativePath のファイル名を足したファイルに替え、書き出した zip の名前と中身が食い違わない", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "swift-relink");
    try {
      await skipWithoutOpfs(window.page, browserName);
      await acceptDialogs(window.page);
      const root = deepRoot("swift-relink");
      await importSwiftFolder(window.page, resolve(root, "proj/sample.omstr"));
      await expectImported(window.page);
      await pickFileThatMayAsk(window.page, "add-map-underlay-photo", otherPhoto);
      await expect(underlayItem(window.page, "underlay-photo")).toHaveAttribute("data-present", "true");
      await expect(underlayItem(window.page, "underlay-photo")).toContainText("image-a.png");
      const exported = await exportDownload(window.page);
      const entries = zipEntries(exported.bytes);
      expect([...entries.keys()].sort()).toEqual(["manifest.json", "maps/underlay-photo.png", "project.json"]);
      expect(sha256Of(entries.get("maps/underlay-photo.png")!)).toBe(sha256Of(readFileSync(otherPhoto)));
      const project = JSON.parse(new TextDecoder().decode(entries.get("project.json")));
      expect(project.event.underlays[1].relativePath).toBe("image-a.png");
    } finally {
      await window.close();
    }
  });
});

test.describe("書き出しと取り込みの往復", () => {
  test("Swift 版の版 1〜11 の見本を取り込み、書き出し、取り込み直しても文書が等しい（一つは地図ごと）", async ({ playwright, browserName }) => {
    expect(SWIFT_SAMPLES).toHaveLength(12);
    const window = await launchProjects(playwright, browserName, "round-trip");
    try {
      await skipWithoutOpfs(window.page, browserName);
      await acceptDialogs(window.page);
      for (const sample of SWIFT_SAMPLES) {
        const root = sample === "format-v9" ? deepRoot(`round-${sample}`) : resolve(workFolder(`round-${sample}`), "root");
        if (sample !== "format-v9") placeFile(root, "proj/sample.omstr/project.json", sampleProjectPath(sample));
        await importSwiftFolder(window.page, root);
        await expectImported(window.page);
        const original = await encodedLikeTheApp(window.page, new Uint8Array(readFileSync(sampleProjectPath(sample))));
        const first = await openedJson(window.page);
        expect(first, sample).toBe(original);
        const exported = await exportDownload(window.page);
        expect(exported.name, sample).toBe("sample.omstrz");
        await importArchive(window.page, exported.path);
        await expectImported(window.page);
        expect(await openedJson(window.page), sample).toBe(first);
        if (sample === "format-v9") {
          const ids = await projectIds(window.page);
          for (const id of ids) {
            const meta = await storedMeta(window.page, id);
            if (Object.keys(meta.maps as object).length === 0) continue;
            expect(sha256Of((await storedMap(window.page, id, "underlay-map"))!)).toBe(sha256Of(readFileSync(syntheticMap)));
            expect(sha256Of((await storedMap(window.page, id, "underlay-photo"))!)).toBe(sha256Of(readFileSync(samplePhoto)));
          }
        }
      }
      await expect(listItems(window.page)).toHaveCount(24);
    } finally {
      await window.close();
    }
  });

  test("取り込んだ .omstrz を書き出して取り込み直すと、文書は元のファイルを読んだ物と等しく、地図はバイトで等しい。地図の無い下絵も書き出し直せる", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "archive-round");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const project = readFileSync(sampleProjectPath("format-v9"));
      const original = storedZip([
        ["project.json", project],
        ["manifest.json", manifestOf({ "underlay-map": "maps/underlay-map.ocd" })],
        ["maps/underlay-map.ocd", readFileSync(syntheticMap)],
      ]);
      await importArchive(window.page, { name: "大会.omstrz", buffer: original });
      await expectImported(window.page);
      await expect(listItems(window.page).first().getByTestId("project-name")).toHaveText("大会");
      await expect(underlayItem(window.page, "underlay-photo")).toHaveAttribute("data-present", "false");
      const first = await openedJson(window.page);
      expect(first).toBe(await encodedLikeTheApp(window.page, new Uint8Array(project)));
      const exported = await exportDownload(window.page);
      expect(exported.name).toBe("大会.omstrz");
      const entries = zipEntries(exported.bytes);
      expect([...entries.keys()].sort()).toEqual(["manifest.json", "maps/underlay-map.ocd", "project.json"]);
      expect(sha256Of(entries.get("maps/underlay-map.ocd")!)).toBe(sha256Of(readFileSync(syntheticMap)));
      await importArchive(window.page, exported.path);
      await expectImported(window.page);
      expect(await openedJson(window.page)).toBe(first);
      const second = await exportDownload(window.page);
      expect(Buffer.from(second.bytes).equals(Buffer.from(exported.bytes))).toBe(true);
    } finally {
      await window.close();
    }
  });

  test("Finder の形で固め直した .zip を、拡張子でなく中身で見分けて取り込む", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "finder-zip");
    try {
      await skipWithoutOpfs(window.page, browserName);
      await importArchive(window.page, resolve(repositoryRoot, "fixtures/project-zip/ditto-keep-parent.zip"));
      await expectImported(window.page);
      expect(await openedJson(window.page)).toBe(await encodedLikeTheApp(window.page, new Uint8Array(readFileSync(sampleProjectPath("format-v8")))));
      const [id] = await projectIds(window.page);
      expect(sha256Of((await storedMap(window.page, id, "underlay-map"))!)).toBe(sha256Of(readFileSync(syntheticMap)));
    } finally {
      await window.close();
    }
  });

  test("ページに落とした .omstrz を取り込む", async ({ playwright, browserName }) => {
    const window = await launchProjects(playwright, browserName, "drop");
    try {
      await skipWithoutOpfs(window.page, browserName);
      const archive = storedZip([
        ["project.json", readFileSync(sampleProjectPath("format-v9"))],
        ["manifest.json", manifestOf({})],
      ]);
      const transfer = await window.page.evaluateHandle((bytes) => {
        const data = new DataTransfer();
        data.items.add(new File([new Uint8Array(bytes)], "落とした.omstrz", { type: "application/zip" }));
        return data;
      }, Array.from(archive));
      await window.page.dispatchEvent("[data-testid=drop-zone]", "drop", { dataTransfer: transfer });
      await expectImported(window.page);
      await expect(listItems(window.page).first().getByTestId("project-name")).toHaveText("落とした");
    } finally {
      await window.close();
    }
  });
});

const ERROR_CASES: { name: string; kind: string; text: string; bytes: () => Buffer }[] = [
  { name: "broken.omstrz", kind: "archive.notAZip", text: "zip のファイルではありません", bytes: () => Buffer.from("this is not a zip file, only text that is long enough") },
  {
    name: "newer.omstrz",
    kind: "archive.newerArchiveVersion",
    text: "zip の版 2",
    bytes: () => storedZip([["project.json", readFileSync(sampleProjectPath("format-v9"))], ["manifest.json", manifestOf({}, 2)]]),
  },
  {
    name: "version-zero.omstrz",
    kind: "project.missingMigration",
    text: "版 0 の古いプロジェクトは読めません",
    bytes: () => storedZip([["project.json", readFileSync(sampleProjectPath("format-v0"))], ["manifest.json", manifestOf({})]]),
  },
  {
    name: "version-twelve.omstrz",
    kind: "project.newerVersion",
    text: "版 12",
    bytes: () => {
      const project = JSON.parse(readFileSync(sampleProjectPath("format-v11"), "utf8"));
      project.formatVersion = 12;
      return storedZip([["project.json", JSON.stringify(project)], ["manifest.json", manifestOf({})]]);
    },
  },
  {
    name: "not-json.omstrz",
    kind: "project.unreadableJson",
    text: "JSON として読めません",
    bytes: () => storedZip([["project.json", "{ this is not json"], ["manifest.json", manifestOf({})]]),
  },
  {
    name: "missing-entry.omstrz",
    kind: "archive.missingEntry",
    text: "maps/underlay-map.ocd",
    bytes: () => storedZip([["project.json", readFileSync(sampleProjectPath("format-v9"))], ["manifest.json", manifestOf({ "underlay-map": "maps/underlay-map.ocd" })]]),
  },
];

test("壊れたファイルや読めない版を取り込むと、端末に何も足さず、種類ごとに決めた日本語の文を出す", async ({ playwright, browserName }) => {
  const window = await launchProjects(playwright, browserName, "import-errors");
  try {
    await skipWithoutOpfs(window.page, browserName);
    for (const errorCase of ERROR_CASES) {
      await importArchive(window.page, { name: errorCase.name, buffer: errorCase.bytes() });
      await expect(window.page.getByTestId("import-status"), errorCase.name).toHaveAttribute("data-kind", errorCase.kind);
      await expect(window.page.getByTestId("import-status"), errorCase.name).toContainText(errorCase.text);
      expect(await projectIds(window.page), errorCase.name).toEqual([]);
      await expect(listItems(window.page)).toHaveCount(0);
    }
  } finally {
    await window.close();
  }
});

test("分岐の鎖がとても長いファイルは、ブラウザの WebAssembly の既定のスタックでも落ちずに決めた誤りで断る", async ({ playwright, browserName }) => {
  const window = await launchProjects(playwright, browserName, "deep-forks");
  try {
    const chain = (length: number) =>
      Array.from({ length }, (_, index) => ({
        id: index === 0 ? "fork-x" : `fork-chain-${index}`,
        branches: [{ id: `branch-chain-${index}`, elements: index + 1 < length ? [{ fork: `fork-chain-${index + 1}` }] : [] }],
      }));
    for (const sample of ["format-v9", "format-v8"]) {
      const project = JSON.parse(readFileSync(sampleProjectPath(sample), "utf8"));
      project.event.forks = chain(6000);
      expect(await testing<string>(window.page, "readProjectJson", new TextEncoder().encode(JSON.stringify(project))), sample).toBe("project.forksNestedTooDeeply");
      project.event.forks = chain(100);
      expect(await testing<string>(window.page, "readProjectJson", new TextEncoder().encode(JSON.stringify(project))), sample).toBe("ok");
    }
  } finally {
    await window.close();
  }
});

