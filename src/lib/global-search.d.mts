import type { Platform, GameLibrary } from './types';
export interface GlobalSearchProgress { completed: number; total: number; platform: string | null; }
export interface GlobalSearchResult { platformId: string; platformNom: string; gameId: string; nom: string; cover: string | null; }
export function scanGlobalLibraries(platforms: readonly Platform[], query: string, options: {
  load: (id: string) => Promise<GameLibrary>;
  current: () => boolean;
  progress: (value: GlobalSearchProgress) => void;
}): Promise<GlobalSearchResult[]>;
