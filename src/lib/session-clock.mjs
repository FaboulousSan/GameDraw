/** Deadline-driven countdown. No recurring timer when idle or completed. */
export function startSessionClock({ endsAt, onTick, onFinish, document, window,
  now = Date.now, schedule = setTimeout, cancel = clearTimeout }) {
  const deadline = endsAt ? Date.parse(endsAt) : NaN;
  let timer = null, stopped = false, finished = false, observedActive = false, generation = 0;
  function clear() {
    generation++;
    const previous = timer;
    timer = null;
    if (previous !== null) cancel(previous);
  }
  function tick() {
    if (stopped || finished) return;
    clear();
    const token = generation;
    const remaining = Number.isFinite(deadline) ? Math.max(0, deadline - now()) : 0;
    if (remaining === 0) {
      finished = true;
      detach();
      onTick(remaining);
      if (!stopped && observedActive && Number.isFinite(deadline)) onFinish();
      return;
    }
    observedActive = true;
    onTick(remaining);
    // An observer may stop or refresh the clock synchronously.
    if (stopped || finished || token !== generation) return;
    // Hidden windows need only the deadline. Visibility/focus refresh absolute time.
    const delay = document.hidden ? Math.min(remaining, 2147483647) : Math.min(remaining, 1000);
    timer = schedule(() => {
      if (stopped || finished || token !== generation) return;
      timer = null;
      tick();
    }, delay);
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
