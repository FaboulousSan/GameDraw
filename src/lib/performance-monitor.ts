/** A11: explicit, bounded diagnostic. No collection before start or after stop. */
export interface NativeSample { pid: number; tickMs: number; cpuMs: number; workingSetBytes: number | null; logicalCpus: number }
export interface RenderSample { callbacksPerSecond: number | null; longestGapMs: number | null; elapsedMs: number; callbacks: number }
export interface MonitorResult { render: RenderSample; native: { pid: number; cpuPercent: number | null; workingSetBytes: number | null } | null }
export function nativeDelta(first: NativeSample | null, last: NativeSample | null): MonitorResult['native'] {
  if (!last || !Number.isSafeInteger(last.pid) || last.pid <= 0) return null;
  const valid = first && first.pid === last.pid && first.logicalCpus === last.logicalCpus && Number.isSafeInteger(last.logicalCpus) && last.logicalCpus > 0 && Number.isSafeInteger(last.tickMs) && Number.isSafeInteger(first.tickMs) && first.tickMs >= 0 && last.tickMs > first.tickMs && Number.isFinite(last.cpuMs) && Number.isFinite(first.cpuMs) && first.cpuMs >= 0 && last.cpuMs >= first.cpuMs;
  const cpu = valid ? (last.cpuMs - first.cpuMs) / (last.tickMs - first.tickMs) / last.logicalCpus * 100 : null;
  return { pid: last.pid, cpuPercent: cpu !== null && cpu >= 0 && cpu <= 100 ? cpu : null, workingSetBytes: last.workingSetBytes !== null && Number.isSafeInteger(last.workingSetBytes) && last.workingSetBytes >= 0 ? last.workingSetBytes : null };
}
export interface MonitorHost {
  now(): number; hidden(): boolean;
  frame(cb: FrameRequestCallback): number; cancelFrame(id: number): void;
  delay(cb: () => void, ms: number): number; cancelDelay(id: number): void;
  visibility(cb: () => void): () => void;
  native(): Promise<NativeSample>;
}
export type MonitorState = { phase: 'idle' | 'running' | 'cancelled' } | { phase: 'done'; result: MonitorResult };
export const SAMPLE_MS = 5000;
export const NATIVE_GRACE_MS = 1500;
export function createPerformanceMonitor(host: MonitorHost, publish: (state: MonitorState) => void) {
  let generation = 0, active = false, disposed = false, inFlight = false;
  let frame: number | null = null, timer: number | null = null, unlisten: (() => void) | null = null;
  function cleanup() {
    if (frame !== null) host.cancelFrame(frame);
    if (timer !== null) host.cancelDelay(timer);
    frame = timer = null; unlisten?.(); unlisten = null;
  }
  function stop() { if (!active) return; ++generation; active = false; cleanup(); publish({ phase: 'cancelled' }); }
  async function readNative(): Promise<NativeSample | null> {
    if (inFlight) return null;
    inFlight = true;
    try { return await host.native(); } catch { return null; } finally { inFlight = false; }
  }
  function start() {
    if (disposed || active || host.hidden()) return false;
    const token = ++generation; active = true;
    let first: NativeSample | null = null, firstSettled = false, previous: number | null = null, gaps = 0, longest = 0, callbacks = 0, firstFrame: number | null = null;
    const began = host.now();
    let sampling = true;
    const current = () => active && generation === token && !disposed;
    unlisten = host.visibility(() => { if (current() && host.hidden()) stop(); });
    publish({ phase: 'running' });
    if (!current()) return true;
    if (host.hidden()) { stop(); return true; }
    void readNative().then(value => { if (current()) { first = value; firstSettled = true; } });
    const tick: FrameRequestCallback = stamp => {
      if (!current() || !sampling) return;
      frame = null;
      if (host.hidden()) { stop(); return; }
      if (firstFrame === null) firstFrame = stamp;
      if (previous !== null && stamp > previous) { gaps++; longest = Math.max(longest, stamp - previous); }
      previous = stamp; callbacks++;
      frame = host.frame(tick);
    };
    frame = host.frame(tick);
    timer = host.delay(() => {
      if (!current() || !sampling) return;
      sampling = false;
      timer = null;
      if (host.hidden()) { stop(); return; }
      if (frame !== null) host.cancelFrame(frame); frame = null;
      const elapsedMs = host.now() - began;
      const span = previous !== null && firstFrame !== null ? previous - firstFrame : 0;
      const render: RenderSample = { elapsedMs, callbacks, callbacksPerSecond: gaps > 0 && span > 0 ? gaps * 1000 / span : null, longestGapMs: gaps > 0 ? longest : null };
      const finish = (last: NativeSample | null) => {
        if (!current()) return;
        if (host.hidden()) { stop(); return; }
        active = false; cleanup(); publish({ phase: 'done', result: { render, native: nativeDelta(first, last) } });
      };
      if (!firstSettled) { finish(null); return; }
      timer = host.delay(() => finish(null), NATIVE_GRACE_MS);
      void readNative().then(finish);
    }, SAMPLE_MS);
    return true;
  }
  return { start, stop, destroy() { disposed = true; ++generation; active = false; cleanup(); } };
}
