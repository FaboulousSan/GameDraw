import { compileGameTitleSearch } from "./game-title-search.mjs";

/** Read active libraries sequentially. Progress counts completed scans, not
 * bytes. A native read in flight cannot be aborted; stale generations publish
 * neither progress nor results. No cache, extra IPC, or background timer. */
export async function scanGlobalLibraries(platforms, query, { load, current, progress }) {
  const active = platforms.filter(p => p.actif).map(p => ({id:p.id, nom:p.nom}));
  const q = query.trim();
  const matchesTitle = compileGameTitleSearch(q);
  const results = [];
  let completed = 0;
  for (const p of active) {
    if (!current()) return [];
    progress({completed, total:active.length, platform:p.nom});
    if (!current()) return [];
    const lib = await load(p.id);
    if (!current()) return [];
    for (const jeu of lib.jeux) {
      if (!q || matchesTitle(jeu.nom)) {
        results.push({platformId:p.id, platformNom:p.nom, gameId:jeu.id, nom:jeu.nom, cover:jeu.cover});
      }
    }
    completed++;
  }
  if (!current()) return [];
  progress({completed, total:active.length, platform:null});
  return current() ? results : [];
}
