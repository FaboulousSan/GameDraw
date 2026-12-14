// Observe the document only while the control is mounted. No RAF or polling.
export function watchBackToTop(host, publish, threshold = 320) {
  let active = true;
  let last;
  const refresh = () => {
    if (!active) return;
    const y = host.scrollY;
    // Geometry matters only for short documents below the normal threshold.
    let next = y > 0 && y >= threshold;
    if (y > 0 && !next) {
      const scroller = host.document.scrollingElement;
      const maxScroll = scroller ? scroller.scrollHeight - scroller.clientHeight : threshold;
      next = y >= Math.min(threshold, Math.max(1, maxScroll - 16));
    }
    if (next !== last) { last = next; publish(next); }
  };
  host.addEventListener('scroll', refresh, { passive: true });
  host.addEventListener('resize', refresh, { passive: true });
  refresh();
  return () => {
    active = false;
    host.removeEventListener('scroll', refresh);
    host.removeEventListener('resize', refresh);
  };
}
