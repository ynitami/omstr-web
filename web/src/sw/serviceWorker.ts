import { cacheNameFor, isOwnCache, precacheKeyFor, type PrecacheManifest } from "./precache";

declare const __OMSTR_PRECACHE__: PrecacheManifest;

const sw = self as unknown as ServiceWorkerGlobalScope;
const manifest = __OMSTR_PRECACHE__;
const cacheName = cacheNameFor(manifest);
const precached = new Set(manifest.urls);

async function withoutRedirectMark(response: Response): Promise<Response> {
  if (!response.redirected) return response;
  return new Response(await response.blob(), {
    status: response.status,
    statusText: response.statusText,
    headers: response.headers,
  });
}

async function precacheOne(cache: Cache, url: string) {
  const response = await fetch(new Request(url, { cache: "reload" }));
  if (!response.ok) throw new Error(`${url} を先に保存できない（${response.status}）`);
  await cache.put(url, await withoutRedirectMark(response));
}

sw.addEventListener("install", (event) => {
  event.waitUntil(
    caches
      .open(cacheName)
      .then((cache) => Promise.all(manifest.urls.map((url) => precacheOne(cache, url))))
      .then(() => sw.skipWaiting()),
  );
});

sw.addEventListener("activate", (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((names) => Promise.all(names.filter((name) => isOwnCache(name) && name !== cacheName).map((name) => caches.delete(name))))
      .then(() => sw.clients.claim()),
  );
});

sw.addEventListener("fetch", (event) => {
  const request = event.request;
  if (request.method !== "GET") return;
  const url = new URL(request.url);
  if (url.origin !== sw.location.origin) return;
  const key = precacheKeyFor(url.pathname, (candidate) => precached.has(candidate));
  if (key === null) return;
  event.respondWith(
    caches
      .open(cacheName)
      .then((cache) => cache.match(key))
      .then((cached) => cached ?? fetch(request)),
  );
});
