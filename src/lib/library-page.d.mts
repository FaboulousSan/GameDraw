import type { EntreeHistorique } from './types';
export interface LibraryPage<T> { items: T[]; page: number; pages: number; total: number; first: number; last: number }
export const LIBRARY_PAGE_SIZE: 60;
export function libraryPage<T>(items: readonly T[], requested?: number): LibraryPage<T>;
export function indexGameHistory(entries: readonly EntreeHistorique[]): Map<string, { minutes: number; latest: string }>;
