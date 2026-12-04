import boldUrl from "../../../fonts/BIZUDGothic-Bold.ttf?url";
import regularUrl from "../../../fonts/BIZUDGothic-Regular.ttf?url";

export const JAPANESE_FONT_URLS = { regular: regularUrl, bold: boldUrl } as const;

export type FontResponse = { url: string; status: number; ok: boolean; byteLength: number; sha256: string };
export type FetchedFont = { response: FontResponse; bytes: Uint8Array };
export type FetchedJapaneseFonts = { regular: FetchedFont; bold: FetchedFont; fetchMs: number };

function hex(digest: ArrayBuffer) {
  return [...new Uint8Array(digest)].map((byte) => byte.toString(16).padStart(2, "0")).join("");
}

async function fetchFont(url: string): Promise<FetchedFont> {
  const response = await fetch(url);
  const bytes = new Uint8Array(await response.arrayBuffer());
  const sha256 = hex(await crypto.subtle.digest("SHA-256", bytes));
  return {
    response: { url: new URL(response.url || url, location.href).pathname, status: response.status, ok: response.ok, byteLength: bytes.byteLength, sha256 },
    bytes,
  };
}

export async function fetchJapaneseFonts(): Promise<FetchedJapaneseFonts> {
  const started = performance.now();
  const [regular, bold] = await Promise.all([fetchFont(JAPANESE_FONT_URLS.regular), fetchFont(JAPANESE_FONT_URLS.bold)]);
  const fetchMs = performance.now() - started;
  for (const font of [regular, bold]) {
    if (!font.response.ok) throw new Error(`日本語の書体を取得できませんでした（${font.response.url}: ${font.response.status}）`);
  }
  return { regular, bold, fetchMs };
}
