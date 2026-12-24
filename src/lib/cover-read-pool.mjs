/** Bounded, in-flight-only sharing of native cover fallback reads.
 * No persistent Base64 cache. A cancelled queued request never starts. */
export function createCoverReadPool(read, limit = 2) {
  if (!Number.isInteger(limit) || limit < 1) throw new RangeError('Invalid cover read limit');
  const jobs = new Map();
  // Separate FIFO from the path index: no scan of pending/active jobs on enqueue.
  const waiting = new Set();
  let active = 0;
  let paused = false;
  let scheduled = false;
  // Numeric, session-local counters only: never retain paths, data URLs or errors.
  const totals = {requests:0, shared:0, cancelled:0, dispatched:0, succeeded:0, failed:0, abandoned:0, queueWaitMs:0, readMs:0};
  const now = () => performance.now();
  const abortError = () => Object.assign(new Error('Cover request cancelled'), { name: 'AbortError' });
  function settle(job, error, value) {
    if (jobs.get(job.path) === job) jobs.delete(job.path);
    active--;
    if (job.dispatchedAt !== null) {
      totals.readMs += Math.max(0, now() - job.dispatchedAt);
      if (error) totals.failed++; else totals.succeeded++;
    }
    for (const consumer of job.consumers) {
      consumer.cleanup();
      if (error) consumer.reject(error); else consumer.resolve(value);
    }
    job.consumers.clear();
    pump();
  }
  function pump() {
    if (scheduled || paused || active >= limit || !waiting.size) return;
    scheduled = true;
    // Coalesce a burst of consumers. Reserve only when actually dispatching,
    // so a visibility change in the same turn prevents new native work.
    queueMicrotask(() => {
      scheduled = false;
      while (!paused && active < limit && waiting.size) {
        const job = waiting.values().next().value;
        waiting.delete(job);
        if (!job.consumers.size) continue;
        job.started = true; active++;
        job.dispatchedAt = now();
        totals.dispatched++;
        totals.queueWaitMs += Math.max(0, job.dispatchedAt - job.queuedAt);
        let result;
        try { result = read(job.path); }
        catch (error) { result = Promise.reject(error); }
        Promise.resolve(result).then(
          value => settle(job, null, value),
          error => settle(job, error || new Error('Cover read failed')),
        );
      }
    });
  }
  return {
    read(path, signal) {
      totals.requests++;
      if (signal?.aborted) { totals.cancelled++; return Promise.reject(abortError()); }
      let job = jobs.get(path);
      if (!job) { job = {path, started:false, consumers:new Set(), queuedAt:now(), dispatchedAt:null}; jobs.set(path, job); waiting.add(job); }
      else totals.shared++;
      return new Promise((resolve, reject) => {
        const consumer = {resolve, reject, cleanup: () => signal?.removeEventListener('abort', abort)};
        function abort() {
          consumer.cleanup(); job.consumers.delete(consumer); totals.cancelled++; reject(abortError());
          if (!job.started && !job.consumers.size && jobs.get(path) === job) {
            jobs.delete(path); waiting.delete(job); totals.abandoned++;
          }
        }
        job.consumers.add(consumer);
        signal?.addEventListener('abort', abort, {once:true});
        pump();
      });
    },
    // Only dispatched reads drain normally; queued reads wait without rejecting consumers.
    setPaused(value) { paused = Boolean(value); if (!paused) pump(); },
    status() { return {active, queued: waiting.size}; },
    diagnostics() { return { ...totals, active, queued: waiting.size, paused }; },
  };
}

/** Tie dispatch to document visibility; no polling and no interruption of native IPC. */
export function bindCoverReadVisibility(pool, doc) {
  const refresh = () => pool.setPaused(doc.hidden);
  doc.addEventListener('visibilitychange', refresh);
  refresh();
  return () => { doc.removeEventListener('visibilitychange', refresh); pool.setPaused(false); };
}
