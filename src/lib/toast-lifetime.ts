/** Single one-shot timer. Interactions pause the remaining lifetime, never poll. */
export type ToastKind = "session" | "succes" | "warning" | "test";
export type ToastPause = "pointer" | "focus";
export function canReplaceToast(active: ToastKind | null, incoming: ToastKind): boolean {
  return active !== "warning" || incoming === "warning";
}
export function createToastLifetime<T = ReturnType<typeof setTimeout>>(
  expire: () => void,
  clock = { now: () => performance.now(), schedule: (callback: () => void, ms: number) => setTimeout(callback, ms) as T, cancel: (handle: T) => clearTimeout(handle as ReturnType<typeof setTimeout>) },
) {
  let timer: T | null = null;
  let remaining = 0, deadline = 0, generation = 0;
  let active = false;
  const pauses = new Set<ToastPause>();
  function cancel() {
    generation++;
    if (timer !== null) clock.cancel(timer);
    timer = null;
  }
  function schedule() {
    if (!active || pauses.size || timer !== null) return;
    const token = ++generation;
    deadline = clock.now() + remaining;
    timer = clock.schedule(() => {
      if (token !== generation || !active) return;
      timer = null; active = false; remaining = 0; pauses.clear();
      expire();
    }, remaining);
  }
  return {
    start(duration: number) {
      cancel(); active = true; remaining = duration; schedule();
    },
    pause(reason: ToastPause, paused: boolean) {
      if (!active) return;
      if (paused) {
        if (pauses.has(reason)) return;
        pauses.add(reason);
        if (timer !== null) { remaining = Math.max(0, deadline - clock.now()); cancel(); }
      } else {
        pauses.delete(reason); schedule();
      }
    },
    clear() { cancel(); active = false; remaining = 0; pauses.clear(); },
  };
}
