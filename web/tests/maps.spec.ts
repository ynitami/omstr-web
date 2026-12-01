import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test } from "@playwright/test";
import { distDir, mapsFixtureDir, urls } from "./support/environment.ts";
import { filesUnder } from "./support/files.ts";

const dummyMaps = () => filesUnder(mapsFixtureDir).filter((name) => name.toLowerCase().endsWith(".ocd"));

test.describe("実地図はビルドに入らない", () => {
  test.skip(({ browserName }) => browserName !== "chromium", "ブラウザを使わない検査なので一度だけ流す");

  test("実地図の環境変数を渡してビルドしても、成果物に .ocd が一つも無い", () => {
    const maps = dummyMaps();
    expect(maps.length).toBeGreaterThan(0);
    const mapContents = maps.map((name) => readFileSync(resolve(mapsFixtureDir, name)));

    const shipped = filesUnder(distDir);

    expect(shipped).toContain("index.html");
    expect(shipped.filter((name) => name.toLowerCase().endsWith(".ocd"))).toEqual([]);
    const copies = shipped.filter((name) => {
      const bytes = readFileSync(resolve(distDir, name));
      return mapContents.some((map) => map.equals(bytes));
    });
    expect(copies).toEqual([]);
  });

  test("実地図は開発サーバーだけが /maps/ で配り、preview は中身を返さない", async ({ request }) => {
    const [name] = dummyMaps();
    const content = readFileSync(resolve(mapsFixtureDir, name)).toString("latin1");
    const path = `/maps/${encodeURIComponent(name)}`;

    const fromDev = await request.get(`${urls.devWithMaps}${path}`);
    expect(fromDev.status()).toBe(200);
    expect((await fromDev.body()).toString("latin1")).toBe(content);

    const fromPreview = await request.get(`${urls.preview}${path}`);
    expect((await fromPreview.body()).toString("latin1")).not.toContain(content);

    const fromDevWithoutMaps = await request.get(`${urls.devWithoutMaps}${path}`);
    expect((await fromDevWithoutMaps.body()).toString("latin1")).not.toContain(content);
  });
});
