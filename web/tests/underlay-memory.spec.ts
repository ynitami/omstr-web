import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type Browser, type Page } from "@playwright/test";
import { repositoryRoot, testOutDir, urls } from "./support/environment.ts";
import { collectPageProblems } from "./support/pageProblems.ts";
import { largeLinePdf } from "./support/largePdf.ts";
import { courseProject, importProject, mapState, openInEditor } from "./support/mapPage.ts";
import { waitReady } from "./support/projects.ts";

const LINES = 100_000;
const RUNS = 3;
const outDir = resolve(testOutDir, "underlay-memory");
const map = resolve(repositoryRoot, "fixtures/ocad/synthetic-without-text.ocd");

type Sample = { name: string; bytes: Buffer };
type ProcessInfo = { id: number; type: string };

async function processes(browser: Browser): Promise<ProcessInfo[]> {
  const session = await browser.newBrowserCDPSession();
  const { processInfo } = (await session.send("SystemInfo.getProcessInfo")) as { processInfo: ProcessInfo[] };
  await session.detach();
  return processInfo;
}

function residentMegabytes(pids: number[]): number {
  if (pids.length === 0) return 0;
  const output = execFileSync("ps", ["-o", "rss=", "-p", pids.join(",")], { encoding: "utf8" });
  return output.split("\n").filter(Boolean).reduce((sum, line) => sum + Number(line.trim()), 0) / 1024;
}

async function mainHeapMegabytes(page: Page) {
  const session = await page.context().newCDPSession(page);
  await session.send("Performance.enable");
  const { metrics } = (await session.send("Performance.getMetrics")) as { metrics: { name: string; value: number }[] };
  await session.detach();
  return (metrics.find((metric) => metric.name === "JSHeapUsedSize")?.value ?? 0) / 1024 / 1024;
}

async function measure(browser: Browser, page: Page, sample: Sample) {
  await page.goto(`${urls.preview}/projects.html`);
  await waitReady(page);
  await importProject(page, "underlay-memory", courseProject());
  await openInEditor(page, 0);
  await page.getByTestId("underlay-file").setInputFiles({ name: "synthetic-without-text.ocd", mimeType: "application/octet-stream", buffer: readFileSync(map) });
  await expect(page.getByTestId("underlay-row").first()).toContainText("synthetic-without-text.ocd");
  const pidsOf = async (type: string) => (await processes(browser)).filter((info) => info.type === type).map((info) => info.id);
  const renderers = await pidsOf("renderer");
  const gpu = await pidsOf("GPU");
  const before = { rendererMb: residentMegabytes(renderers), gpuMb: residentMegabytes(gpu), mainHeapMb: await mainHeapMegabytes(page) };
  let peakRendererMb = before.rendererMb;
  let peakGpuMb = before.gpuMb;
  let polling = true;
  const poller = (async () => {
    while (polling) {
      peakRendererMb = Math.max(peakRendererMb, residentMegabytes(renderers));
      peakGpuMb = Math.max(peakGpuMb, residentMegabytes(gpu));
      await new Promise((done) => setTimeout(done, 50));
    }
  })();
  const started = Date.now();
  await page.getByTestId("underlay-file").setInputFiles({ name: sample.name, mimeType: "application/pdf", buffer: sample.bytes });
  await expect.poll(async () => (await mapState(page)).underlays[1]?.status.kind, { timeout: 120_000 }).toBe("loaded");
  const openMs = Date.now() - started;
  polling = false;
  await poller;
  await page.evaluate(() => new Promise((done) => setTimeout(done, 1000)));
  const after = { rendererMb: residentMegabytes(renderers), gpuMb: residentMegabytes(gpu), mainHeapMb: await mainHeapMegabytes(page) };
  return { openMs, status: (await page.getByTestId("underlay-reduced").textContent().catch(() => null)) ?? "loaded", before, peakRendererMb, peakGpuMb, after };
}

const median = (values: number[]) => [...values].sort((a, b) => a - b)[Math.floor(values.length / 2)];

test("大きな PDF を編集のページで下絵に足したときのメモリと時間を測る（OMSTR_MEASURE_UNDERLAY=1 のときだけ）", async ({ browser, browserName }) => {
  test.skip(process.env.OMSTR_MEASURE_UNDERLAY !== "1", "計測は OMSTR_MEASURE_UNDERLAY=1 で一つずつ流す");
  test.skip(browserName !== "chromium", "CDP で測れるのは Chromium だけ");
  test.setTimeout(600_000);
  const samples: Sample[] = [
    { name: "pages.pdf", bytes: readFileSync(resolve(repositoryRoot, "fixtures/underlay/pages.pdf")) },
    { name: `a1-${LINES}-lines.pdf`, bytes: largeLinePdf(LINES) },
  ];
  const results: Record<string, unknown> = {};
  for (const sample of samples) {
    const runs = [];
    for (let run = 0; run < RUNS; run++) {
      const context = await browser.newContext();
      const page = await context.newPage();
      const problems = collectPageProblems(page);
      runs.push(await measure(browser, page, sample));
      expect(problems).toEqual([]);
      await context.close();
    }
    results[sample.name] = {
      bytes: sample.bytes.length,
      runs,
      median: {
        openMs: median(runs.map((r) => r.openMs)),
        peakRendererMb: median(runs.map((r) => r.peakRendererMb)),
        rendererGrowthAfterMb: median(runs.map((r) => r.after.rendererMb - r.before.rendererMb)),
        peakRendererGrowthMb: median(runs.map((r) => r.peakRendererMb - r.before.rendererMb)),
        peakGpuGrowthMb: median(runs.map((r) => r.peakGpuMb - r.before.gpuMb)),
        mainHeapGrowthMb: median(runs.map((r) => r.after.mainHeapMb - r.before.mainHeapMb)),
      },
    };
  }
  mkdirSync(outDir, { recursive: true });
  writeFileSync(resolve(outDir, `${browserName}.json`), JSON.stringify(results, null, 2));
});
