import type { GameLibrary, DrawSession, Historique } from './types';
import type { WriteQueue } from './write-queue.mjs';
export interface DrawTransaction { formatVersion: 1; library: GameLibrary; session: DrawSession; historique: Historique; }
export function enqueueDrawCommit(queue: WriteQueue, persist: (transaction: DrawTransaction) => Promise<void>, library: GameLibrary, session: DrawSession, historique: Historique): Promise<void>;
