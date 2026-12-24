/** Local appearance only: never part of game data, native config or image bytes. */
export const COVER_FINISH_KEY = 'gamedraw.cover-finish.v1';
export type CoverFinish = 'normal' | 'ice';
type StorageReader = Pick<Storage, 'getItem'>;
type StorageWriter = Pick<Storage, 'setItem'>;
export function normalizeCoverFinish(value: unknown): CoverFinish { return value === 'ice' ? 'ice' : 'normal'; }
export function readCoverFinish(getStorage: () => StorageReader): CoverFinish {
  try { return normalizeCoverFinish(getStorage().getItem(COVER_FINISH_KEY)); } catch { return 'normal'; }
}
export function applyCoverFinish(root: HTMLElement, value: unknown): CoverFinish {
  const finish = normalizeCoverFinish(value);
  root.dataset.gdCoverFinish = finish;
  return finish;
}
export function saveCoverFinish(root: HTMLElement, getStorage: () => StorageWriter, value: unknown): { finish: CoverFinish; persisted: boolean } {
  const finish = applyCoverFinish(root, value);
  try { getStorage().setItem(COVER_FINISH_KEY, finish); return { finish, persisted: true }; }
  catch { return { finish, persisted: false }; }
}
