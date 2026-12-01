import { createHash } from "node:crypto";
import { readdirSync, readFileSync } from "node:fs";
import { join, relative, resolve, sep } from "node:path";
import { build, type Plugin, type ResolvedConfig } from "vite";
import type { PrecacheManifest } from "../src/sw/precache.ts";

export const SERVICE_WORKER_FILE = "sw.js";

export function isPrecacheTarget(relativePath: string): boolean {
  return relativePath !== SERVICE_WORKER_FILE && !relativePath.endsWith(".map");
}

function filesUnder(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true, recursive: true })
    .filter((entry) => entry.isFile())
    .map((entry) => relative(dir, join(entry.parentPath, entry.name)).split(sep).join("/"))
    .sort();
}

export function precacheManifestFor(outDir: string, buildMark: string): PrecacheManifest {
  const files = filesUnder(outDir).filter(isPrecacheTarget);
  const digest = createHash("sha256").update(buildMark);
  for (const file of files) {
    digest.update(file).update(createHash("sha256").update(readFileSync(join(outDir, file))).digest());
  }
  return { version: digest.digest("hex").slice(0, 16), urls: files.map((file) => `/${file}`) };
}

export function serviceWorker(entry: string, buildMark: string): Plugin {
  let config: ResolvedConfig;
  return {
    name: "omstr-service-worker",
    apply: "build",
    configResolved(resolved) {
      config = resolved;
    },
    async closeBundle(error) {
      if (error) return;
      const outDir = resolve(config.root, config.build.outDir);
      const manifest = precacheManifestFor(outDir, buildMark);
      await build({
        configFile: false,
        root: config.root,
        logLevel: "warn",
        publicDir: false,
        define: { __OMSTR_PRECACHE__: JSON.stringify(manifest) },
        build: {
          outDir,
          emptyOutDir: false,
          copyPublicDir: false,
          sourcemap: config.build.sourcemap,
          minify: config.build.minify,
          target: "es2022",
          lib: {
            entry,
            formats: ["iife"],
            name: "omstrServiceWorker",
            fileName: () => SERVICE_WORKER_FILE,
          },
        },
      });
    },
  };
}
