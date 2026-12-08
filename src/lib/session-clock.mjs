/** Deadline-driven countdown. No recurring timer when idle or completed. */
export function startSessionClock({ endsAt, onTick, onFinish, document, window,
  now = Date.now, schedule = setTimeout, cancel = clearTimeout }) {
  const deadline = endsAt ? Date.parse(endsAt) : NaN;
  let timer = null, stopped = false, finished = false;
  function clear() { if (timer !== null) { cancel(timer); timer = null; } }
  function tick() {
    clear();
    if (stopped || finished) return;
    const remaining = Number.isFinite(deadline) ? Math.max(0, deadline - now()) : 0;
    onTick(remaining);
    if (remaining === 0) {
      finished = true;
      detach();
      if (Number.isFinite(deadline)) onFinish();
      return;
    }
    // Hidden windows need only the deadline. Visibility/focus refresh absolute time.
    const delay = document.hidden ? Math.min(remaining, 2147483647) : Math.min(remaining, 1000);
    timer = schedule(tick, delay);
  }
  function detach() {
    document.removeEventListener('visibilitychange', tick);
    window.removeEventListener('focus', tick);
  }
  document.addEventListener('visibilitychange', tick);
  window.addEventListener('focus', tick);
  tick();
  return () => { stopped = true; clear(); detach(); };
}
