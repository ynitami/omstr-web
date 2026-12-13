import { createReadStream, statSync } from "node:fs";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { extname, resolve, sep } from "node:path";

const contentTypes: Record<string, string> = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".wasm": "application/wasm",
  ".webmanifest": "application/manifest+json",
  ".png": "image/png",
  ".txt": "text/plain; charset=utf-8",
  ".json": "application/json",
};

export type SwitchableServer = {
  url: string;
  serve(dir: string): void;
  close(): Promise<void>;
};

export type ServerOptions = {
  pagesRedirects?: boolean;
};

const isFileInside = (root: string, path: string) =>
  path.startsWith(root + sep) && Boolean(statSync(path, { throwIfNoEntry: false })?.isFile());

function prettyUrlFor(pathname: string): string | null {
  if (pathname.endsWith("/index.html")) return pathname.slice(0, -"index.html".length);
  if (pathname.endsWith(".html")) return pathname.slice(0, -".html".length);
  return null;
}

export async function startSwitchableServer(initialDir: string, options: ServerOptions = {}): Promise<SwitchableServer> {
  let root = resolve(initialDir);
  const server = createServer((req, res) => {
    const url = new URL(req.url ?? "/", "http://localhost");
    const pathname = decodeURIComponent(url.pathname);
    let path = resolve(root, `.${pathname.endsWith("/") ? `${pathname}index.html` : pathname}`);
    if (options.pagesRedirects) {
      const pretty = prettyUrlFor(pathname);
      if (pretty !== null && isFileInside(root, path)) {
        res.statusCode = 308;
        res.setHeader("Location", `${pretty}${url.search}`);
        res.end();
        return;
      }
      if (extname(pathname) === "" && !pathname.endsWith("/")) path = resolve(root, `.${pathname}.html`);
    }
    const isFile = isFileInside(root, path);
    if (!isFile) {
      res.statusCode = 404;
      res.end();
      return;
    }
    res.statusCode = 200;
    res.setHeader("Content-Type", contentTypes[extname(path)] ?? "application/octet-stream");
    res.setHeader("Cache-Control", "no-cache");
    createReadStream(path).pipe(res);
  });
  await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
  const { port } = server.address() as AddressInfo;
  return {
    url: `http://127.0.0.1:${port}`,
    serve(dir) {
      root = resolve(dir);
    },
    close: () =>
      new Promise<void>((done, fail) => {
        server.closeAllConnections();
        server.close((error) => (error ? fail(error) : done()));
      }),
  };
}
