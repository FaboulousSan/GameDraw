import { compileGameTitleSearch } from "./game-title-search.mjs";

/** Bounded rendering only: never truncate the collection or its selection. */
export const LIBRARY_PAGE_SIZE = 60;
/** Clamp navigation without allocating a page slice. */
export function clampLibraryPage(total, requested = 0) {
  const pages = Math.max(1, Math.ceil(total / LIBRARY_PAGE_SIZE));
  return Math.max(0, Math.min(pages - 1, Number.isFinite(requested) ? Math.trunc(requested) : 0));
}
export function libraryPage(items, requested = 0) {
  const total = items.length;
  const pages = Math.max(1, Math.ceil(total / LIBRARY_PAGE_SIZE));
  const page = clampLibraryPage(total, requested);
  const start = page * LIBRARY_PAGE_SIZE;
  const end = Math.min(total, start + LIBRARY_PAGE_SIZE);
  return { items: items.slice(start, end), page, pages, total, first: total ? start + 1 : 0, last: end };
}
/** Exactly the same per-game aggregation as the previous two scans. */
export function indexGameHistory(entries) {
  const index = new Map();
  for (const e of entries) {
    const current = index.get(e.gameId);
    if (!current) index.set(e.gameId, { minutes: e.goalMinutes ?? 0, latest: e.drawnAt });
    else {
      current.minutes += e.goalMinutes ?? 0;
      if (e.drawnAt > current.latest) current.latest = e.drawnAt;
    }
  }
  return index;
}

/** One traversal, no intermediate search array. Skip title normalization for
 * games excluded by the status filter. No cache to invalidate on edits. */
export function filterCollection(items, query, status = "Tous") {
  const q = query.trim();
  if (!q && status === "Tous") return items;
  const matchesTitle = compileGameTitleSearch(q);
  return items.filter(game => (status === "Tous" || game.statut === status) && (!q || matchesTitle(game.nom)));
}

/** Sort the presentation, never the persisted collection (cover imports rely on append order).
 * Stable for equal titles, accent/case insensitive and natural numeric ordering.
 * Collators are constructed once; the reactive views sort before filtering/paging. */
const titleCollators = {
  fr: new Intl.Collator("fr", { sensitivity: "base", numeric: true }),
  en: new Intl.Collator("en", { sensitivity: "base", numeric: true }),
};
export function alphabeticalCollection(items, language = "fr") {
  const collator = titleCollators[language === "en" ? "en" : "fr"];
  return items.length < 2 ? items : [...items].sort((a, b) => collator.compare(a.nom, b.nom));
}

/** Display order only. Stable alphabetical ties for all non-title sorts. */
export const COLLECTION_SORTS = ['az','za','rating-desc','rating-asc','favorites','wishlist'];
export function sortedCollection(items, language = 'fr', order = 'az') {
  if (order === 'az' || !COLLECTION_SORTS.includes(order)) return alphabeticalCollection(items, language);
  if (items.length < 2) return items;
  const collator = titleCollators[language === 'en' ? 'en' : 'fr'];
  const rating = game => Number.isFinite(game.note) ? game.note : 0;
  const name = (a,b) => collator.compare(a.nom,b.nom);
  return [...items].sort((a,b) => {
    if (order === 'za') return name(b,a);
    const diff = order === 'rating-desc' ? rating(b)-rating(a) : order === 'rating-asc' ? rating(a)-rating(b) : order === 'favorites' ? Number(b.coupDeCoeur === true)-Number(a.coupDeCoeur === true) : Number(b.envieDeFaire === true)-Number(a.envieDeFaire === true);
    return diff || name(a,b);
  });
}

/** Both bulk-selection commands are additive, including hidden selections.
 * Return the original set when nothing changes; never mutate it. */
export function addCollectionSelection(selected, games) {
  let next = selected;
  for (const { id } of games) {
    if (next.has(id)) continue;
    if (next === selected) next = new Set(selected);
    next.add(id);
  }
  return next;
}
/** Avoid an intermediate array when building the lazy reactive ID indexes. */
export function collectionIds(games) {
  const ids = new Set();
  for (const { id } of games) ids.add(id);
  return ids;
}
export function countSelectedIds(selected, available) {
  let count = 0;
  for (const id of selected) if (available.has(id)) count++;
  return count;
}
