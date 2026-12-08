/** Keep the existing opt-in status pulse, but animate only visible badges.
 * No timers or scroll handlers. Without IntersectionObserver, keep static LEDs. */
export function visiblePulse(node: HTMLElement) {
  const doc = node.ownerDocument;
  const view = doc.defaultView;
  if (!view || typeof IntersectionObserver !== 'function' || typeof MutationObserver !== 'function') return;
  const motion = view.matchMedia('(prefers-reduced-motion: reduce)');
  const forced = view.matchMedia('(forced-colors: active)');
  const observed = new Set<Element>();
  const visible = new Set<Element>();
  let disposed = false;
  const allowed = () => !doc.hidden && !motion.matches && !forced.matches;
  const paint = (badge: Element) => badge.toggleAttribute('data-pulse-visible', allowed() && visible.has(badge));
  const intersection = new IntersectionObserver(entries => {
    if (disposed) return;
    for (const entry of entries) {
      if (!observed.has(entry.target)) continue;
      if (entry.isIntersecting && entry.intersectionRatio > 0) visible.add(entry.target);
      else visible.delete(entry.target);
      paint(entry.target);
    }
  });
  const sync = () => {
    if (disposed) return;
    const next = new Set<Element>(Array.from(node.querySelectorAll('.badge-statut')));
    for (const badge of observed) if (!next.has(badge)) {
      intersection.unobserve(badge);
      observed.delete(badge);
      visible.delete(badge);
      badge.removeAttribute('data-pulse-visible');
    }
    for (const badge of next) if (!observed.has(badge)) {
      observed.add(badge);
      badge.removeAttribute('data-pulse-visible');
      intersection.observe(badge);
    }
  };
  const refresh = () => { if (!disposed) for (const badge of observed) paint(badge); };
  const mutations = new MutationObserver(sync);
  mutations.observe(node, { childList: true, subtree: true });
  doc.addEventListener('visibilitychange', refresh);
  motion.addEventListener('change', refresh);
  forced.addEventListener('change', refresh);
  sync();
  return { destroy() {
    if (disposed) return;
    disposed = true;
    intersection.disconnect(); mutations.disconnect();
    doc.removeEventListener('visibilitychange', refresh);
    motion.removeEventListener('change', refresh); forced.removeEventListener('change', refresh);
    for (const badge of observed) badge.removeAttribute('data-pulse-visible');
    observed.clear(); visible.clear();
  } };
}
