import { readFileSync } from "node:fs";
import { resolve } from "node:path";

export const webRoot = resolve(import.meta.dirname, "../..");
export const repositoryRoot = resolve(webRoot, "..");
export const distDir = resolve(webRoot, "dist");
export const testOutDir = resolve(process.env.OMSTR_TEST_OUT ?? resolve(repositoryRoot, "tmp/W0a"));
export const mapsFixtureDir = resolve(testOutDir, "maps-fixture");
export const screensDir = resolve(testOutDir, "screens");
export const updateBuildDirs = {
  a: resolve(testOutDir, "update-a"),
  b: resolve(testOutDir, "update-b"),
};

export const ports = {
  devWithoutMaps: 5273,
  devWithMaps: 5274,
  preview: 4273,
} as const;

export const urls = {
  devWithoutMaps: `http://localhost:${ports.devWithoutMaps}`,
  devWithMaps: `http://localhost:${ports.devWithMaps}`,
  preview: `http://localhost:${ports.preview}`,
} as const;

export function requiredEnv(name: string): string {
  const value = process.env[name];
  if (!value) throw new Error(`${name} が無い。scripts/test.sh から流す`);
  return value;
}

export function coreVersion(): string {
  const manifest = readFileSync(resolve(repositoryRoot, "core/Cargo.toml"), "utf8");
  const version = /\[workspace\.package\][^[]*?\nversion = "([^"]+)"/.exec(manifest)?.[1];
  if (!version) throw new Error("core/Cargo.toml の workspace.package に version が無い");
  return version;
}
