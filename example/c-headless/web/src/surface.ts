import type { Collections } from "./surface.d";

export const API = import.meta.env.SURFACE_API_URL ?? "http://localhost:8000";

/** The preview token that the admin put in the frame's URL. The API decides if it's valid. */
export const previewToken = (url: URL) => url.searchParams.get("preview");

async function read<T>(path: string, url: URL): Promise<T | null> {
  const token = previewToken(url);
  const response = await fetch(`${API}/api/content/${path}`, {
    headers: { Accept: "application/json", ...(token && { "X-Surface-Preview": token }) },
  });

  if (response.status === 404) return null;
  if (!response.ok) throw new Error(`${path}: the content API answered ${response.status}`);
  return response.json();
}

export interface Entry<K extends keyof Collections> {
  slug: string;
  data: Collections[K];
}

export const entries = async <K extends keyof Collections>(collection: K, url: URL) =>
  (await read<Entry<K>[]>(collection, url)) ?? [];

export const entry = <K extends keyof Collections>(collection: K, slug: string, url: URL) =>
  read<Entry<K>>(`${collection}/${encodeURIComponent(slug)}`, url);
