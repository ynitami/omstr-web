import { createReadStream, statSync } from "node:fs";
import { basename, resolve } from "node:path";
import type { Plugin } from "vite";

export const MAPS_DIR_VARIABLE = "OMSTR_MAPS_DIR";

function fileIn(dir: string, requestUrl: string): string | null {
  let name: string;
  try {
    name = decodeURIComponent(new URL(requestUrl, "http://maps.invalid").pathname.slice(1));
  } catch {
    return null;
  }
  if (!name || name !== basename(name) || name.startsWith(".")) return null;
  const path = resolve(dir, name);
  try {
    return statSync(path).isFile() ? path : null;
  } catch {
    return null;
  }
}

export function devOnlyMaps(dir: string | undefined): Plugin {
  return {
    name: "omstr-dev-only-maps",
    apply: "serve",
    configureServer(server) {
      if (!dir) return;
      const mapsDir = resolve(dir);
      server.config.logger.info(`実地図: ${mapsDir} を /maps/ で配ります（開発サーバーだけ）`);
      server.middlewares.use("/maps", (req, res, next) => {
        const path = req.method === "GET" || req.method === "HEAD" ? fileIn(mapsDir, req.url ?? "/") : null;
        if (!path) {
          next();
          return;
        }
        res.statusCode = 200;
        res.setHeader("Content-Type", "application/octet-stream");
        res.setHeader("Cache-Control", "no-store");
        if (req.method === "HEAD") {
          res.end();
          return;
        }
        createReadStream(path).pipe(res);
      });
    },
  };
}
