import type { CoverReadDiagnostics } from './cover-read-pool.mjs';

// Keep the report explicitly numeric and local; no paths, IDs, images or errors.
const counters = ['requests','shared','cancelled','dispatched','succeeded','failed','abandoned','queueWaitMs','readMs'] as const;
export type CoverReadInterval = Pick<CoverReadDiagnostics, typeof counters[number]>;
export function compareCoverReads(before: CoverReadDiagnostics, after: CoverReadDiagnostics): CoverReadInterval | null {
  const values = {} as CoverReadInterval;
  for (const key of counters) {
    const a = before[key], b = after[key];
    if (!Number.isFinite(a) || !Number.isFinite(b) || a < 0 || b < a) return null;
    if (key !== 'queueWaitMs' && key !== 'readMs' && (!Number.isSafeInteger(a) || !Number.isSafeInteger(b))) return null;
    values[key] = b - a;
  }
  return values;
}
export function coverReadReport(snapshot: CoverReadDiagnostics, interval: CoverReadInterval | null): string {
  const clean = compareCoverReads({requests:0,shared:0,cancelled:0,dispatched:0,succeeded:0,failed:0,abandoned:0,queueWaitMs:0,readMs:0,active:0,queued:0,paused:false}, snapshot);
  if (!clean || !Number.isSafeInteger(snapshot.active) || snapshot.active < 0 || !Number.isSafeInteger(snapshot.queued) || snapshot.queued < 0 || typeof snapshot.paused !== 'boolean') return 'GameDraw cover fallback diagnostic: unavailable';
  const delta = interval && Object.fromEntries(counters.map(key => [key, typeof interval[key] === 'number' && Number.isFinite(interval[key]) && interval[key] >= 0 ? interval[key] : null]));
  return JSON.stringify({schema:1,scope:'native-cover-fallback-only',session:clean,active:snapshot.active,queued:snapshot.queued,paused:snapshot.paused,interval:delta},null,2);
}
