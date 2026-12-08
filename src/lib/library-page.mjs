/** Bounded rendering only: never truncate the collection or its selection. */
export const LIBRARY_PAGE_SIZE = 60;
export function libraryPage(items, requested = 0) {
  const total = items.length;
  const pages = Math.max(1, Math.ceil(total / LIBRARY_PAGE_SIZE));
  const page = Math.max(0, Math.min(pages - 1, Number.isFinite(requested) ? Math.trunc(requested) : 0));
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
