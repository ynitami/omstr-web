import { StorageProblem } from "./storageProblem";
import type { ProjectId } from "./projectStore";

const LAYOUT_LOCK = "omstr-layout";

export const projectLockName = (id: ProjectId) => `omstr-project:${id}`;

export const runsLockName = (id: ProjectId) => `omstr-runs:${id}`;

const projectFilesLockName = (id: ProjectId) => `omstr-project-files:${id}`;

export function withProjectFiles<T>(id: ProjectId, mode: LockMode, work: () => Promise<T>): Promise<T> {
  return navigator.locks.request(projectFilesLockName(id), { mode }, work);
}

export function withLayoutShared<T>(work: () => Promise<T>): Promise<T> {
  return navigator.locks.request(LAYOUT_LOCK, { mode: "shared" }, work);
}

export async function withLayoutExclusive<T>(work: () => Promise<T>, onWaiting: () => void): Promise<T> {
  const immediate = await navigator.locks.request(LAYOUT_LOCK, { mode: "exclusive", ifAvailable: true }, async (lock) =>
    lock ? { done: true as const, value: await work() } : { done: false as const },
  );
  if (immediate.done) return immediate.value;
  onWaiting();
  return navigator.locks.request(LAYOUT_LOCK, { mode: "exclusive" }, work);
}

export type HeldProjectLock = { release(): void };

export type ProjectLockClaim =
  | { held: true; lock: HeldProjectLock }
  | { held: false; waiting: Promise<HeldProjectLock>; cancel: () => void };

function holdUntilReleased(name: string, options: LockOptions): { acquired: Promise<HeldProjectLock | null>; cancel: () => void } {
  const aborter = new AbortController();
  let acquired!: (lock: HeldProjectLock | null) => void;
  const acquiredPromise = new Promise<HeldProjectLock | null>((resolve) => (acquired = resolve));
  navigator.locks
    .request(name, { ...options, signal: options.ifAvailable ? undefined : aborter.signal }, (lock) => {
      if (!lock) {
        acquired(null);
        return undefined;
      }
      return new Promise<void>((release) => acquired({ release: () => release() }));
    })
    .catch(() => acquired(null));
  return { acquired: acquiredPromise, cancel: () => aborter.abort() };
}

export async function claimProjectLock(id: ProjectId): Promise<ProjectLockClaim> {
  const now = await holdUntilReleased(projectLockName(id), { mode: "exclusive", ifAvailable: true }).acquired;
  if (now) return { held: true, lock: now };
  const later = holdUntilReleased(projectLockName(id), { mode: "exclusive" });
  const waiting = later.acquired.then((lock) => lock ?? Promise.reject(new StorageProblem("openInAnotherTab", "cancelled")));
  waiting.catch(() => undefined);
  return { held: false, waiting, cancel: later.cancel };
}

export async function withProjectLockIfFree<T>(id: ProjectId, work: () => Promise<T>): Promise<T> {
  const outcome = await navigator.locks.request(projectLockName(id), { mode: "exclusive", ifAvailable: true }, async (lock) =>
    lock ? { done: true as const, value: await work() } : { done: false as const },
  );
  if (!outcome.done) throw new StorageProblem("openInAnotherTab");
  return outcome.value;
}

export function withRunsLock<T>(id: ProjectId, work: () => Promise<T>): Promise<T> {
  return navigator.locks.request(runsLockName(id), { mode: "exclusive" }, work);
}
