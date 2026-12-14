/** Jaquettes officielles publiques de Steam : aucune clé SteamGridDB ni scraping. */
export function steamPortraitCandidates(appId: number): string[] {
  if (!Number.isSafeInteger(appId) || appId <= 0 || appId > 0xffffffff) return [];
  const base = `https://shared.steamstatic.com/store_item_assets/steam/apps/${appId}`;
  return [`${base}/library_600x900_2x.jpg`, `${base}/library_600x900.jpg`, `${base}/library_600x900.png`];
}

/** Association stable, issue uniquement d’un résultat Steam choisi. */
export function steamStoreLink(appId: number | undefined): string | null {
  return typeof appId === "number" && Number.isSafeInteger(appId) && appId > 0 && appId <= 0xffffffff
    ? `https://store.steampowered.com/app/${appId}/` : null;
}

/** Preview only the exact app's official CDN paths, then bounded legacy candidates. */
export function steamPreviewCandidates(appId: number, preferred: string | null | undefined): string[] {
  const legacy = steamPortraitCandidates(appId);
  if (!legacy.length) return [];
  let safe: string | undefined;
  try {
    const url = new URL(preferred ?? "");
    const prefix = `/store_item_assets/steam/apps/${appId}/`;
    if (url.origin === "https://shared.steamstatic.com" && !url.username && !url.password && !url.hash
      && url.pathname.startsWith(prefix) && /\.(?:jpg|jpeg|png|webp)$/i.test(url.pathname)
      && (!url.search || /^\?t=\d{1,20}$/.test(url.search))) safe = url.href;
  } catch { /* Missing or malformed metadata: use known portrait paths. */ }
  return [...new Set([...(safe ? [safe] : []), ...legacy])];
}

export function isPortraitPreview(width: number, height: number): boolean {
  return Number.isFinite(width) && Number.isFinite(height) && width > 0 && height > width;
}
