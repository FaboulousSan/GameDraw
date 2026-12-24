/** One close request at a time; the final reservation rechecks queue state.
 * Explicit confirmation permits recovery exit after a failed save, never installation. */
export function createCloseGuard({ busy, inspect, sessionActive, confirm, finish, blocked }) {
  let running = false;
  return async function requestClose(quit = false) {
    if (running) return false;
    if (busy()) { blocked('busy'); return false; }
    running = true;
    try {
      const observed = inspect();
      const state = { ...observed, failedSaves: [...observed.failedSaves] };
      if (state.pending) { blocked('busy'); return false; }
      const recovery = state.sealed || state.failedSaves.length > 0;
      const session = sessionActive();
      if (recovery || session) {
        if (!await confirm(recovery, session)) return false;
        quit = true;
      }
      if (busy()) { blocked('busy'); return false; }
      // Consent covers only the risks visible when the dialog was opened.
      // Keep the final native/queue reservation as the authoritative guard.
      const latest = inspect();
      if (latest.pending || (latest.sealed && !state.sealed) ||
          latest.failedSaves.some(key => !state.failedSaves.includes(key)) ||
          (latest.failedSaves.length > 0 && latest.failureRevision !== state.failureRevision) ||
          (!session && sessionActive())) { blocked('busy'); return false; }
      await finish(quit, state.failedSaves, state.sealed);
      return true;
    } catch (error) { blocked('error', error); return false; }
    finally { running = false; }
  };
}
