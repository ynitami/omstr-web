import init, { core_version } from "../pkg/omstr_wasm.js";
import type { HeavyRequest, HeavyResponse, HeavyTaskName, HeavyTasks } from "../heavy/protocol";

type TaskTable = { [K in HeavyTaskName]: (input: HeavyTasks[K]["input"]) => HeavyTasks[K]["output"] };

const tasks: TaskTable = {
  coreVersion: () => core_version(),
};

function reply(response: HeavyResponse) {
  postMessage(response);
}

addEventListener(
  "message",
  async (event: MessageEvent<HeavyRequest>) => {
    try {
      await init();
      const run = tasks[event.data.task] as (input: unknown) => unknown;
      reply({ ok: true, output: run(event.data.input) } as HeavyResponse);
    } catch (error) {
      reply({ ok: false, error: error instanceof Error ? error.message : String(error) });
    }
  },
  { once: true },
);
