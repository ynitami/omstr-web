import { resolve } from "node:path";
import { defineConfig, devices } from "@playwright/test";
import { mapsFixtureDir, ports, testOutDir, urls } from "./tests/support/environment.ts";

const workers = Number(process.env.OMSTR_WORKERS ?? 2);
const vite = "./node_modules/.bin/vite";
const timingTests = /editor-(bend|card|grip)-cost\.spec\.ts/;

export default defineConfig({
  testDir: "tests",
  outputDir: resolve(testOutDir, "playwright"),
  globalTeardown: "./tests/support/removeProfiles.ts",
  fullyParallel: true,
  forbidOnly: true,
  retries: 0,
  workers,
  reporter: [["list"]],
  timeout: 60_000,
  expect: { timeout: 15_000 },
  use: {
    viewport: { width: 1280, height: 800 },
    trace: "retain-on-failure",
  },
  projects: [
    {
      name: "webkit",
      testIgnore: timingTests,
      timeout: process.platform === "linux" ? 120_000 : 60_000,
      use: { ...devices["Desktop Safari"], viewport: { width: 1280, height: 800 } },
    },
    { name: "chromium", testIgnore: timingTests, use: { ...devices["Desktop Chrome"], viewport: { width: 1280, height: 800 } } },
    { name: "chromium-timing", testMatch: timingTests, retries: process.env.CI ? 1 : 0, use: { ...devices["Desktop Chrome"], viewport: { width: 1280, height: 800 } } },
  ],
  webServer: [
    {
      command: `${vite} --port ${ports.devWithoutMaps} --strictPort --bypass-lock`,
      url: `${urls.devWithoutMaps}/`,
      env: { OMSTR_MAPS_DIR: "" },
      reuseExistingServer: false,
      timeout: 60_000,
    },
    {
      command: `${vite} --port ${ports.devWithMaps} --strictPort --bypass-lock`,
      url: `${urls.devWithMaps}/`,
      env: { OMSTR_MAPS_DIR: mapsFixtureDir },
      reuseExistingServer: false,
      timeout: 60_000,
    },
    {
      command: `${vite} preview --port ${ports.preview} --strictPort --bypass-lock`,
      url: `${urls.preview}/`,
      reuseExistingServer: false,
      timeout: 60_000,
    },
  ],
});
