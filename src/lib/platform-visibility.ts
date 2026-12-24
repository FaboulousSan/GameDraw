import type { Platform } from './types';

/** Old profiles with no active platform remain usable without rewriting them. */
export function visiblePlatforms(platforms: readonly Platform[]): Platform[] {
  const active = platforms.filter(p => p.actif);
  return active.length ? active : platforms.slice(0, 1).map(p => ({ ...p, actif: true }));
}

/** A visibility change is not a deletion. Retain all IDs, names and ordering. */
export function planPlatformVisibility(platforms: readonly Platform[], id: string, enabled: boolean, selected: string | null) {
  if (!platforms.some(p => p.id === id)) return null;
  const visible = visiblePlatforms(platforms);
  const next = platforms.map(p => ({ ...p, actif: p.id === id ? enabled : visible.some(v => v.id === p.id) }));
  const active = next.filter(p => p.actif);
  if (!active.length) return null;
  const target = active.some(p => p.id === selected) ? selected! : active[0].id;
  return { platforms: next, selected: target };
}

/** Only a verified empty legacy Switch library is hidden; an explicit choice wins. */
export function shouldCheckLegacySwitch(platforms: readonly Platform[]): boolean {
  return platforms.some(p => p.id === 'pc' && p.actif) && platforms.some(p => p.id === 'switch' && p.actif && p.visibilityChosen !== true);
}
export function hideLegacyEmptySwitch(platforms: readonly Platform[], library: {platformId: string; jeux: readonly unknown[]} | null): Platform[] | null {
  if (!shouldCheckLegacySwitch(platforms) || !library || library.platformId !== 'switch' || !Array.isArray(library.jeux) || library.jeux.length !== 0) return null;
  return platforms.map(p => p.id === 'switch' ? {...p, actif: false, visibilityChosen: true} : {...p});
}
export type IncludedPack = 'pc' | 'switch1' | 'switch2' | 'switchTous' | 'tous';
/** Only active platform catalogues are offered; the combined pack is explicit. */
export function availableIncludedPacks(platforms: readonly Platform[]): IncludedPack[] {
  const active = new Set(visiblePlatforms(platforms).map(p => p.id));
  const ids: IncludedPack[] = [];
  if (active.has('pc')) ids.push('pc');
  if (active.has('switch')) ids.push('switch1', 'switch2', 'switchTous');
  if (active.has('pc') && active.has('switch')) ids.push('tous');
  return ids;
}
export function defaultIncludedPack(ids: readonly IncludedPack[], selected: string | null): IncludedPack | null {
  if (selected === 'pc' && ids.includes('pc')) return 'pc';
  if (selected === 'switch' && ids.includes('switchTous')) return 'switchTous';
  return ids[0] ?? null;
}
