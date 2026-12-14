/** Coalesce native resize bursts, never publish an outdated snapshot. */
export function createWindowStateReader(
  read: () => Promise<boolean>, publish: (value: boolean) => void, report: (error: unknown) => void,
  frame?: { request: (callback: () => void) => number; cancel: (id: number) => void },
) {
  let requested = 0;
  let running = false;
  let disposed = false;
  let pendingFrame: number | null = null;
  let frameGeneration = 0;
  let lastPublished: boolean | undefined;
  function cancelFrame() {
    frameGeneration++;
    const previous = pendingFrame; pendingFrame = null;
    if (previous !== null) frame?.cancel(previous);
  }
  async function drain() {
    if (running || disposed || pendingFrame !== null) return;
    running = true;
    try {
      while (!disposed && pendingFrame === null) {
        const revision = requested;
        try {
          const value = await read();
          if (!disposed && revision === requested && lastPublished !== value) {
            publish(value);
            lastPublished = value;
          }
        } catch (error) {
          if (!disposed && revision === requested) report(error);
        }
        if (revision === requested) break;
      }
    } finally { running = false; }
  }
  return {
    refresh() { if (!disposed) { requested++; cancelFrame(); void drain(); } },
    refreshOnFrame() {
      if (disposed) return;
      requested++;
      if (!frame) { void drain(); return; }
      if (pendingFrame === null) {
        const token = ++frameGeneration;
        pendingFrame = frame.request(() => {
          if (disposed || token !== frameGeneration || pendingFrame === null) return;
          pendingFrame = null;
          void drain();
        });
      }
    },
    dispose() { disposed = true; cancelFrame(); },
  };
}
