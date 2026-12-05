import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { webRoot } from "./environment.ts";
import { filesUnder } from "./files.ts";

export const layoutSampleDir = resolve(webRoot, "tests/fixtures/device-layout-v1");

export function layoutSampleFiles(): Record<string, Uint8Array> {
  return Object.fromEntries(filesUnder(layoutSampleDir).filter((path) => path.startsWith("omstr/")).map((path) => [path, new Uint8Array(readFileSync(resolve(layoutSampleDir, path)))]));
}
