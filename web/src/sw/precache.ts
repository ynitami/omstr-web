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

export function precacheKeyFor(pathname: string): string {
  return pathname === "/" ? "/index.html" : pathname;
}
