import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import type { Page } from "@playwright/test";
import { testOutDir } from "./environment.ts";

export type Costs = Record<string, number>;
export type Measured = { latencies: number[]; works: number[]; costs: Costs };
type LatencyLog = { inputs: number[]; frames: number[] };

declare global {
  interface Window {
    omstrLatencyLog?: LatencyLog;
  }
}

export function median(values: number[]): number {
  const sorted = [...values].sort((a, b) => a - b);
  const middle = Math.floor(sorted.length / 2);
  return sorted.length % 2 === 1 ? sorted[middle] : (sorted[middle - 1] + sorted[middle]) / 2;
}

export function percentile95(values: number[]): number {
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.ceil(sorted.length * 0.95) - 1)];
}

export function summary(measured: Measured) {
  return {
    workMedian: median(measured.works),
    workP95: percentile95(measured.works),
    latencyMedian: median(measured.latencies),
    latencyP95: percentile95(measured.latencies),
    ...measured,
  };
}

export async function installLatencyLog(page: Page): Promise<void> {
  await page.evaluate(() => {
    const log: LatencyLog = { inputs: [], frames: [] };
    window.omstrLatencyLog = log;
    for (const type of ["pointermove", "pointerdown", "wheel"]) window.addEventListener(type, (event) => log.inputs.push(event.timeStamp), { capture: true });
    new MutationObserver(() => log.frames.push(performance.now())).observe(document.body, { attributes: true, attributeFilter: ["data-frames"] });
  });
}

export async function startMeasuring(page: Page): Promise<void> {
  await page.evaluate(() => {
    window.omstrLatencyLog!.inputs.length = 0;
    window.omstrLatencyLog!.frames.length = 0;
    window.omstrEditorProbe!.resetFrameCosts();
  });
}

export async function finishMeasuring(page: Page, samples: number): Promise<Measured> {
  return page.evaluate((count) => {
    const { inputs, frames } = window.omstrLatencyLog!;
    const latencies = inputs.map((input) => {
      const frame = frames.find((at) => at >= input);
      if (frame === undefined) throw new Error("入力のあとに塗り終えたフレームが無い");
      return frame - input;
    });
    const taken = window.omstrEditorProbe!.frameCosts();
    const costs = Object.fromEntries(Object.entries(taken).map(([name, total]) => [name, total / count]));
    return { latencies, works: window.omstrEditorProbe!.frameWorks(), costs };
  }, samples);
}

export async function frameCount(page: Page): Promise<number> {
  return page.evaluate(() => Number(document.body.dataset.frames ?? "0"));
}

export async function untilPainted(page: Page, before: number): Promise<void> {
  await page.waitForFunction((count) => Number(document.body.dataset.frames ?? "0") > count, before, { polling: "raf" });
}

export async function eachPainted(page: Page, sends: (() => Promise<void>)[]): Promise<void> {
  for (const send of sends) {
    const before = await frameCount(page);
    await send();
    await untilPainted(page, before);
  }
}

export function recordCosts(folderName: string, name: string, browserName: string, result: unknown): void {
  const folder = resolve(testOutDir, folderName);
  mkdirSync(folder, { recursive: true });
  writeFileSync(resolve(folder, `${name}-${browserName}.json`), `${JSON.stringify(result, null, 2)}\n`);
}
