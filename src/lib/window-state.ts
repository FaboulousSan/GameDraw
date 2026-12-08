/** Coalesce native resize bursts, never publish an outdated snapshot. */
export function createWindowStateReader(read: () => Promise<boolean>, publish: (value: boolean) => void, report: (error: unknown) => void) {
  let requested = 0;
  let running = false;
  let disposed = false;
  async function drain() {
    if (running || disposed) return;
    running = true;
    try {
      while (!disposed) {
        const revision = requested;
        try {
          const value = await read();
          if (!disposed && revision === requested) publish(value);
        } catch (error) {
          if (!disposed && revision === requested) report(error);
        }
        if (revision === requested) break;
      }
    } finally { running = false; }
  }
  return {
    refresh() { if (!disposed) { requested++; void drain(); } },
    dispose() { disposed = true; },
  };
}
