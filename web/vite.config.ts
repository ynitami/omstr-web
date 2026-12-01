import { appendFileSync, mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { defineConfig, type Plugin } from "vite";

const resultsDir = resolve(import.meta.dirname, "results");

function saveResults(): Plugin {
  return {
    name: "save-benchmark-results",
    configureServer(server) {
      server.middlewares.use("/api/results", (req, res) => {
        if (req.method !== "POST") {
          res.statusCode = 405;
          res.end();
          return;
        }
        let body = "";
        req.on("data", (chunk: Buffer) => (body += chunk));
        req.on("end", () => {
          mkdirSync(resultsDir, { recursive: true });
          appendFileSync(resolve(resultsDir, "results.jsonl"), JSON.stringify(JSON.parse(body)) + "\n");
          res.statusCode = 204;
          res.end();
        });
      });
      server.middlewares.use("/api/snapshot", (req, res) => {
        const name = new URL(req.url ?? "", "http://x").searchParams.get("name") ?? "snapshot";
        const chunks: Buffer[] = [];
        req.on("data", (chunk: Buffer) => chunks.push(chunk));
        req.on("end", () => {
          mkdirSync(resultsDir, { recursive: true });
          const dataUrl = Buffer.concat(chunks).toString();
          writeFileSync(resolve(resultsDir, `${name.replace(/[^\w.-]/g, "_")}.png`), Buffer.from(dataUrl.split(",")[1], "base64"));
          res.statusCode = 204;
          res.end();
        });
      });
    },
  };
}

export default defineConfig({
  plugins: [saveResults()],
  server: { port: 5173, strictPort: true },
});
