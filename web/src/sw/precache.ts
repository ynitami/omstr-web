export type PrecacheManifest = {
  version: string;
  urls: string[];
};

const CACHE_PREFIX = "omstr-precache-";

export function cacheNameFor(manifest: PrecacheManifest): string {
  return `${CACHE_PREFIX}${manifest.version}`;
}

export function isOwnCache(name: string): boolean {
  return name.startsWith(CACHE_PREFIX);
}

export function precacheKeyFor(pathname: string, isPrecached: (key: string) => boolean): string | null {
  const candidates = pathname.endsWith("/") ? [`${pathname}index.html`] : [pathname, `${pathname}.html`];
  return candidates.find(isPrecached) ?? null;
}
