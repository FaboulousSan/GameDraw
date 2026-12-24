/** Install the native close listener once, then acknowledge readiness.
 * Retry only on explicit focus/startup calls. Never replay early close intent. */
export function createCloseListener(options: {
  listen: (handler: (quit: boolean) => void) => Promise<() => void>;
  register: () => Promise<boolean>;
  request: (quit: boolean) => void;
  early: () => void;
  error: (error: unknown) => void;
}) {
  let disposed = false, registered = false;
  let stop: (() => void) | undefined;
  let flight: Promise<void> | undefined;
  async function connect() {
    try {
      if (disposed) return;
      if (!stop) {
        const unlisten = await options.listen(quit => {
          if (!disposed) options.request(quit === true);
        });
        if (disposed) { unlisten(); return; }
        stop = unlisten;
      }
      if (disposed) return;
      const early = await options.register();
      if (disposed) return;
      if (typeof early !== "boolean") throw new Error("Unconfirmed close listener registration");
      registered = true;
      if (early) options.early();
    } catch (error) {
      if (!disposed) options.error(error);
    }
  }
  return {
    refresh(): Promise<void> {
      if (disposed || registered) return Promise.resolve();
      if (!flight) flight = Promise.resolve().then(connect).finally(() => { flight = undefined; });
      return flight;
    },
    dispose() { disposed = true; stop?.(); stop = undefined; },
  };
}
