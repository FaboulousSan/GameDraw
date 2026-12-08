/** Debounce with generation-based cancellation; at most one active scan and
 * one pending latest request. Native reads already submitted cannot be aborted. */
export function createLatestSearch({ scan, publish, fail, busy, delay = 250, schedule = setTimeout, cancel = clearTimeout }) {
  let generation = 0, timer = null, queued = null, running = false, disposed = false;
  function clear() { if (timer !== null) { cancel(timer); timer = null; } queued = null; }
  async function pump() {
    if (disposed || running || !queued) return;
    const { query, id } = queued; queued = null; running = true;
    const current = () => !disposed && id === generation;
    try { const result = await scan(query, current); if (current()) publish(result); }
    catch (error) { if (current()) fail(error); }
    finally { running = false; if (current()) busy(false); void pump(); }
  }
  return {
    submit(query) {
      if (disposed) return;
      const id = ++generation; clear();
      if (!query.trim()) { publish(null); busy(false); return; }
      busy(true);
      timer = schedule(() => { timer = null; if (!disposed && id === generation) { queued = {query: query.trim(), id}; void pump(); } }, delay);
    },
    dispose() { disposed = true; generation++; clear(); },
  };
}
