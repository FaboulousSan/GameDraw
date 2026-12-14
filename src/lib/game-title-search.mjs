/** Case-insensitive literal title search. Fold Latin accents only; keep
 * meaningful marks in other scripts (e.g. Japanese dakuten). Canonical
 * normalization also equates composed and decomposed spellings. No cache. */
export function normalizeGameTitle(value) {
  const lower = value.toLowerCase();
  if (/^[\x00-\x7F]*$/.test(lower)) return lower;
  return lower.normalize('NFD').replace(/(\p{Script=Latin})\p{M}+/gu, '$1').normalize('NFC');
}
export function compileGameTitleSearch(query) {
  const needle = normalizeGameTitle(query.trim());
  if (!needle) return () => true;
  return title => normalizeGameTitle(title).includes(needle);
}
