import init, { core_version } from "../pkg/omstr_wasm.js";
import { liveWorkerCount, runInWorker } from "../heavy/runInWorker";
import { registerServiceWorker } from "./serviceWorkerRegistration";

function field(testId: string): HTMLElement {
  const element = document.querySelector<HTMLElement>(`[data-testid="${testId}"]`);
  if (!element) throw new Error(`画面に ${testId} がありません`);
  return element;
}

const buildMark = field("build-mark");
const coreVersion = field("core-version");
const workerResult = field("worker-result");
const liveWorkers = field("live-workers");

const describe = (error: unknown) => (error instanceof Error ? error.message : String(error));

buildMark.textContent = __OMSTR_BUILD_MARK__;

async function showCoreVersion() {
  try {
    await init();
    coreVersion.textContent = core_version();
  } catch (error) {
    coreVersion.textContent = `読み込めませんでした（${describe(error)}）`;
  }
}

async function showWorkerResult() {
  try {
    workerResult.textContent = await runInWorker("coreVersion", null);
  } catch (error) {
    workerResult.textContent = `失敗しました（${describe(error)}）`;
  } finally {
    liveWorkers.textContent = String(liveWorkerCount());
  }
}

if (import.meta.env.PROD) {
  registerServiceWorker("/sw.js");
}

await Promise.all([showCoreVersion(), showWorkerResult()]);
