import type { EntreeHistorique } from './types';
export interface LibraryPage<T> { items: T[]; page: number; pages: number; total: number; first: number; last: number }
export const LIBRARY_PAGE_SIZE: 60;
export function libraryPage<T>(items: readonly T[], requested?: number): LibraryPage<T>;
export function indexGameHistory(entries: readonly EntreeHistorique[]): Map<string, { minutes: number; latest: string }>;

export function filterCollection<T extends { nom: string; statut: string }>(items: T[], query: string, status?: string): T[];

export function alphabeticalCollection<T extends { nom: string }>(items: T[], language?: string): T[];

export type CollectionSort = 'az' | 'za' | 'rating-desc' | 'rating-asc' | 'favorites' | 'wishlist';
export const COLLECTION_SORTS: readonly CollectionSort[];
export function sortedCollection<T extends { nom: string; note?: number; coupDeCoeur?: boolean; envieDeFaire?: boolean }>(items: T[], language?: string, order?: CollectionSort): T[];

export function clampLibraryPage(total: number, requested?: number): number;
export function addCollectionSelection(selected: Set<string>, games: readonly {id: string}[]): Set<string>;
export function collectionIds(games: readonly {id: string}[]): Set<string>;
export function countSelectedIds(selected: ReadonlySet<string>, available: ReadonlySet<string>): number;
