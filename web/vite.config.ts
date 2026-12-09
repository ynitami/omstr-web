import { resolve } from "node:path";
import { defineConfig } from "vite";
import { benchResults } from "./build/benchResults.ts";
import { resolveBuildMark } from "./build/buildMark.ts";
import { devOnlyMaps, MAPS_DIR_VARIABLE } from "./build/devMaps.ts";
import { serviceWorker } from "./build/serviceWorker.ts";
import { thirdPartyNotices } from "./build/thirdPartyNotices.ts";

const webRoot = import.meta.dirname;
const repositoryRoot = resolve(webRoot, "..");
const buildMark = resolveBuildMark(process.env, webRoot);

export default defineConfig({
  define: {
    __OMSTR_BUILD_MARK__: JSON.stringify(buildMark),
  },
  plugins: [
    devOnlyMaps(process.env[MAPS_DIR_VARIABLE] || undefined),
    benchResults(resolve(webRoot, "results")),
    thirdPartyNotices(resolve(repositoryRoot, "THIRD_PARTY_NOTICES.md")),
    serviceWorker(resolve(webRoot, "src/sw/serviceWorker.ts"), buildMark),
  ],
  worker: {
    format: "es",
  },
  optimizeDeps: {
    include: ["pdfjs-dist", "utif2"],
  },
  build: {
    target: "es2022",
    assetsInlineLimit: 0,
    chunkSizeWarningLimit: 2048,
    rolldownOptions: {
      input: {
        index: resolve(webRoot, "index.html"),
        vertical: resolve(webRoot, "vertical.html"),
        projects: resolve(webRoot, "projects.html"),
        editor: resolve(webRoot, "editor.html"),
      },
    },
  },
  server: { port: 5173, strictPort: true, fs: { allow: [webRoot, resolve(repositoryRoot, "fonts")] } },
  preview: { port: 4173, strictPort: true },
});
