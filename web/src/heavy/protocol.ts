export type HeavyTasks = {
  coreVersion: { input: null; output: string };
};

export type HeavyTaskName = keyof HeavyTasks;
export type HeavyTaskInput<T extends HeavyTaskName> = HeavyTasks[T]["input"];
export type HeavyTaskOutput<T extends HeavyTaskName> = HeavyTasks[T]["output"];

export type HeavyRequest<T extends HeavyTaskName = HeavyTaskName> = {
  task: T;
  input: HeavyTaskInput<T>;
};

export type HeavyResponse<T extends HeavyTaskName = HeavyTaskName> =
  | { ok: true; output: HeavyTaskOutput<T> }
  | { ok: false; error: string };
