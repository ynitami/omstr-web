import type { HeavyRequest, HeavyResponse, HeavyTaskInput, HeavyTaskName, HeavyTaskOutput } from "./protocol";

let liveWorkers = 0;
const started = new Map<HeavyTaskName, number>();

export function liveWorkerCount(): number {
  return liveWorkers;
}

export function startedWorkerTasks(task: HeavyTaskName): number {
  return started.get(task) ?? 0;
}

export class HeavyTaskError extends Error {
  readonly task: HeavyTaskName;

  constructor(task: HeavyTaskName, message: string) {
    super(message);
    this.name = "HeavyTaskError";
    this.task = task;
  }
}

export function runInWorker<T extends HeavyTaskName>(
  task: T,
  input: HeavyTaskInput<T>,
  transfer: Transferable[] = [],
  signal?: AbortSignal,
): Promise<HeavyTaskOutput<T>> {
  const worker = new Worker(new URL("../workers/heavyWorker.ts", import.meta.url), {
    type: "module",
    name: `omstr-heavy-${task}`,
  });
  liveWorkers += 1;
  started.set(task, startedWorkerTasks(task) + 1);

  return new Promise<HeavyTaskOutput<T>>((resolve, reject) => {
    let settled = false;
    const discardWorker = () => {
      if (settled) return false;
      settled = true;
      worker.terminate();
      liveWorkers -= 1;
      return true;
    };

    worker.addEventListener("message", (event: MessageEvent<HeavyResponse<T>>) => {
      if (!discardWorker()) return;
      const response = event.data;
      if (response.ok) {
        resolve(response.output);
      } else {
        reject(new HeavyTaskError(task, response.error));
      }
    });
    worker.addEventListener("messageerror", () => {
      if (discardWorker()) reject(new HeavyTaskError(task, "Worker の結果を受け取れませんでした"));
    });
    worker.addEventListener("error", (event) => {
      event.preventDefault();
      if (discardWorker()) reject(new HeavyTaskError(task, event.message || "Worker が起動できませんでした"));
    });

    signal?.addEventListener("abort", () => {
      if (discardWorker()) reject(new HeavyTaskError(task, "止めました"));
    });

    const request: HeavyRequest<T> = { task, input };
    worker.postMessage(request, transfer);
  });
}
