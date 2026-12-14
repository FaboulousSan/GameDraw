/** A manual reveal is an explicit, one-shot gate, not an animation timeout.
 * No timer, randomness or disk access. Dispose releases a pending wait without
 * committing the preselected result. Each call creates an independent gate. */
export function createManualDrawGate() {
  let settle;
  const promise = new Promise(resolve => { settle = resolve; });
  function finish(reveal) {
    if (!settle) return false;
    const resolve = settle;
    settle = undefined;
    resolve(reveal);
    return true;
  }
  return { promise, stop: () => finish(true), dispose: () => finish(false) };
}
