import { core_version } from "../pkg/omstr_wasm.js";
import { liveWorkerCount, runInWorker } from "../heavy/runInWorker";

function field(testId: string): HTMLElement {
  const element = document.querySelector<HTMLElement>(`[data-testid="${testId}"]`);
  if (!element) throw new Error(`画面に ${testId} がありません`);
  return element;
}

const describe = (error: unknown) => (error instanceof Error ? error.message : String(error));

async function showWorkerResult(workerResult: HTMLElement, liveWorkers: HTMLElement): Promise<void> {
  try {
    workerResult.textContent = await runInWorker("coreVersion", null);
  } catch (error) {
    workerResult.textContent = `失敗しました（${describe(error)}）`;
  } finally {
    liveWorkers.textContent = String(liveWorkerCount());
  }
}

export async function showAboutThisBuild(): Promise<void> {
  field("build-mark").textContent = __OMSTR_BUILD_MARK__;
  field("core-version").textContent = core_version();
  await showWorkerResult(field("worker-result"), field("live-workers"));
}
