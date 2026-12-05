import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test } from "@playwright/test";
import { largeProjectJson } from "./support/largeProject.ts";
import { launchProjects, testing } from "./support/projects.ts";

const measuring = process.env.OMSTR_MEASURE_AUTOSAVE === "1";
const RUNS = 3;

test("大きな合成のプロジェクトで、自動保存の 1 回の書き出しの時間を測る（OMSTR_MEASURE_AUTOSAVE=1 のときだけ）", async ({ playwright, browserName }) => {
  test.skip(!measuring, "測るときだけ流す");
  const window = await launchProjects(playwright, browserName, "autosave-timing");
  try {
    const bytes = largeProjectJson(100, 1000);
    const warmup = await testing<number[]>(window.page, "timeProjectJson", bytes, 1);
    expect(warmup).toHaveLength(1);
    const times = await testing<number[]>(window.page, "timeProjectJson", bytes, RUNS);
    const sorted = [...times].sort((a, b) => a - b);
    const out = resolve(process.env.OMSTR_TEST_OUT ?? "test-results", "autosave-timing");
    mkdirSync(out, { recursive: true });
    writeFileSync(
      resolve(out, `${browserName}.json`),
      `${JSON.stringify({ browserName, bytes: bytes.length, courses: 100, controls: 1000, times, median: sorted[Math.floor(RUNS / 2)] }, null, 2)}\n`,
    );
  } finally {
    await window.close();
  }
});
