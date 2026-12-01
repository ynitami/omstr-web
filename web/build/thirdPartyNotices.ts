import { readFileSync } from "node:fs";
import type { Plugin } from "vite";

export const NOTICES_URL_PATH = "/third-party-notices.txt";

export function thirdPartyNotices(sourcePath: string): Plugin {
  const read = () => readFileSync(sourcePath, "utf8");
  return {
    name: "omstr-third-party-notices",
    configureServer(server) {
      server.middlewares.use(NOTICES_URL_PATH, (_req, res) => {
        res.setHeader("Content-Type", "text/plain; charset=utf-8");
        res.end(read());
      });
    },
    generateBundle() {
      this.emitFile({ type: "asset", fileName: NOTICES_URL_PATH.slice(1), source: read() });
    },
  };
}
