import { readArtworkCollection, type Artwork, type ArtworkCollection } from './artwork-collections.ts';

/** Read-only comparison: the chosen primary is not changed by browsing. */
export type ArtworkComparison = { leftId: string | null; rightId: string | null };
export type ArtworkComparisonView = { selection: ArtworkComparison; left: Artwork | null; right: Artwork | null; canCompare: boolean; primaryId: string | null };
export function compareArtwork(collection: ArtworkCollection, requested?: ArtworkComparison): ArtworkComparisonView {
  const c = readArtworkCollection(collection);
  const byId = new Map(c.items.map(item => [item.id, item]));
  // Missing covers remain visible for diagnostics, but cannot occupy a comparison pane.
  const candidates = c.items.filter(item => item.availability !== 'missing');
  const valid = (id: string | null | undefined) => id != null && byId.has(id) && byId.get(id)!.availability !== 'missing';
  const leftId = valid(requested?.leftId) ? requested!.leftId : valid(c.primaryId) ? c.primaryId : candidates[0]?.id ?? null;
  const rightId = valid(requested?.rightId) && requested!.rightId !== leftId ? requested!.rightId : candidates.find(item => item.id !== leftId)?.id ?? null;
  const copy = (id: string | null): Artwork | null => {
    if (id === null) return null;
    const item = byId.get(id)!;
    return { ...item, origin: { ...item.origin } };
  };
  const left = copy(leftId);
  const right = copy(rightId);
  return { selection: { leftId, rightId }, left, right, canCompare: left !== null && right !== null, primaryId: c.primaryId };
}
export function swapArtworkComparison(collection: ArtworkCollection, selection: ArtworkComparison): ArtworkComparisonView {
  const current = compareArtwork(collection, selection);
  if (!current.canCompare) return current;
  return compareArtwork(collection, { leftId: current.selection.rightId, rightId: current.selection.leftId });
}
