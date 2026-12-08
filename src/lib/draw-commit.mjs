import { jsonSnapshot } from './write-queue.mjs';

/** A single ordered IPC write. Snapshot immediately, before any earlier work
 * drains. The native implementation owns the journal and recovery. */
export function enqueueDrawCommit(queue, persist, library, session, historique) {
  const key = 'draw-transaction';
  try {
    const transaction = jsonSnapshot({ formatVersion: 1, library, session, historique });
    return queue.commitDraw(() => persist(transaction));
  } catch (error) {
    return queue.run(() => Promise.reject(error), key);
  }
}
