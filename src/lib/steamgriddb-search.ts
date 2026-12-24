/** HF4 — Précontrôle indépendant du frontend : recherche SteamGridDB. */
export type SteamGridSearchState = "ready" | "disabled" | "missing-key" | "empty-query";

export function evaluateSteamGridSearch({
  enabled, apiKey, query,
}: { enabled: boolean; apiKey: string; query: string }): SteamGridSearchState {
  if (!enabled) return "disabled";
  if (!apiKey.trim()) return "missing-key";
  if (!query.trim()) return "empty-query";
  return "ready";
}

/** Retourne le site public (jamais une URL injectée dans une WebView Tauri). */
export function steamGridWebSearchUrl(query: string): string {
  return `https://www.steamgriddb.com/search/grids?term=${encodeURIComponent(query.trim())}`;
}

/** Navigation API v2, 24 images par page ; total peut être absent. */
export function hasNextSteamGridPage({page, total, images}: {page: number; total: number; images: unknown[]}): boolean {
  if (page >= 100) return false;
  return total > 0 ? (page + 1) * 24 < total : images.length === 24;
}

/** Une page publique de jaquette SteamGridDB n'est pas une image directe. */
export function isPublicSteamGridPage(value: string): boolean {
  try {
    const url = new URL(value.trim());
    return url.protocol === "https:" && ["www.steamgriddb.com", "steamgriddb.com"].includes(url.hostname)
      && !url.username && !url.password && !url.port && !url.search && !url.hash
      && /^\/grid\/\d{1,16}$/.test(url.pathname);
  } catch { return false; }
}

/** N'autoriser que des URL absolues HTTPS pour l'import manuel web. */
export function isDirectImageUrl(value: string): boolean {
  try {
    const url = new URL(value.trim());
    return url.protocol === "https:" && !!url.hostname && !url.username && !url.password &&
      !(url.hostname === "www.steamgriddb.com" || url.hostname === "steamgriddb.com");
  } catch { return false; }
}

/** Identifiant public strict : jamais un lien arbitraire ni un ID de jeu. */
export function steamGridArtworkId(value: unknown): string | undefined {
  const id = typeof value === "number" && Number.isSafeInteger(value) ? String(value) : value;
  return typeof id === "string" && /^[1-9][0-9]{0,15}$/.test(id) ? id : undefined;
}

/** Conserve l'ID de la page choisie, non celui de l'URL CDN résolue. */
export function steamGridArtworkIdFromPage(value: string): string | undefined {
  if (!isPublicSteamGridPage(value)) return undefined;
  return steamGridArtworkId(new URL(value.trim()).pathname.slice(6));
}

export function steamGridArtworkLink(value: unknown): string | null {
  const id = steamGridArtworkId(value);
  return id ? `https://www.steamgriddb.com/grid/${id}` : null;
}

/** Honor an enabled explicit entry; otherwise prefer Steam, then IGDB, then SGDB.
 * null means only local/manual import is available. No key or config mutation. */
export type ArtworkSearchProvider = "steam" | "steamgriddb" | "igdb";
export function chooseArtworkProvider(enabled: Record<ArtworkSearchProvider, boolean>, requested?: ArtworkSearchProvider): ArtworkSearchProvider | null {
  if (requested && enabled[requested] === true) return requested;
  return (["steam", "igdb", "steamgriddb"] as const).find(provider => enabled[provider] === true) ?? null;
}
