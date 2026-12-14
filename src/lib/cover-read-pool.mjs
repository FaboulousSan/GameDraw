/** Bounded, in-flight-only sharing of native cover fallback reads.
 * No persistent Base64 cache. A cancelled queued request never starts. */
export function createCoverReadPool(read, limit = 2) {
  if (!Number.isInteger(limit) || limit < 1) throw new RangeError('Invalid cover read limit');
  const jobs = new Map();
  let active = 0;
  const abortError = () => Object.assign(new Error('Cover request cancelled'), { name: 'AbortError' });
  function settle(job, error, value) {
    if (jobs.get(job.path) === job) jobs.delete(job.path);
    active--;
    for (const consumer of job.consumers) {
      consumer.cleanup();
      if (error) consumer.reject(error); else consumer.resolve(value);
    }
    job.consumers.clear();
    pump();
  }
  function pump() {
    for (const job of jobs.values()) {
      if (active >= limit) break;
      if (job.started || !job.consumers.size) continue;
      job.started = true; active++;
      Promise.resolve().then(() => {
        // A consumer may abort after reserving a slot but before dispatching IPC.
        if (!job.consumers.size) {
          // Detach before rejecting: a new consumer can arrive in the microtask
          // gap before settle(). It must not join an already abandoned job.
          if (jobs.get(job.path) === job) jobs.delete(job.path);
          throw abortError();
        }
        return read(job.path);
      }).then(
        value => settle(job, null, value),
        error => settle(job, error || new Error('Cover read failed')),
      );
    }
  }
  return {
    read(path, signal) {
      if (signal?.aborted) return Promise.reject(abortError());
      let job = jobs.get(path);
      if (!job) { job = {path, started:false, consumers:new Set()}; jobs.set(path, job); }
      return new Promise((resolve, reject) => {
        const consumer = {resolve, reject, cleanup: () => signal?.removeEventListener('abort', abort)};
        function abort() {
          consumer.cleanup(); job.consumers.delete(consumer); reject(abortError());
          if (!job.started && !job.consumers.size && jobs.get(path) === job) jobs.delete(path);
        }
        job.consumers.add(consumer);
        signal?.addEventListener('abort', abort, {once:true});
        pump();
      });
    },
    status() { return {active, queued: [...jobs.values()].filter(job => !job.started).length}; },
  };
}
