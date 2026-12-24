/** Keep the existing opt-in status pulse, but animate only visible badges.
 * No timers or scroll handlers. Without IntersectionObserver, keep static LEDs. */
function mountPulse(node: HTMLElement) {
  const doc = node.ownerDocument;
  const view = doc.defaultView;
  if (!view || typeof IntersectionObserver !== 'function' || typeof MutationObserver !== 'function') return;
  const motion = view.matchMedia('(prefers-reduced-motion: reduce)');
  const forced = view.matchMedia('(forced-colors: active)');
  const observed = new Set<Element>();
  const visible = new Set<Element>();
  const painted = new Set<Element>();
  let disposed = false;
  const allowed = () => !doc.hidden && !motion.matches && !forced.matches;
  const paint = (badge: Element) => {
    const next = allowed() && visible.has(badge);
    if (next === painted.has(badge)) return;
    if (next) painted.add(badge); else painted.delete(badge);
    badge.toggleAttribute('data-pulse-visible', next);
  };
  const intersection = new IntersectionObserver(entries => {
    if (disposed) return;
    for (const entry of entries) {
      if (!observed.has(entry.target)) continue;
      if (entry.isIntersecting && entry.intersectionRatio > 0) visible.add(entry.target);
      else visible.delete(entry.target);
      paint(entry.target);
    }
  });
  const setObserved = (badge: Element, enabled: boolean) => {
    if (enabled === observed.has(badge)) return;
    if (enabled) {
      observed.add(badge);
      badge.removeAttribute('data-pulse-visible');
      intersection.observe(badge);
    } else {
      intersection.unobserve(badge);
      observed.delete(badge);
      visible.delete(badge);
      painted.delete(badge);
      badge.removeAttribute('data-pulse-visible');
    }
  };
  const sync = () => {
    if (disposed) return;
    const next = new Set<Element>(Array.from(node.querySelectorAll('.badge-statut.pulse')));
    for (const badge of observed) if (!next.has(badge)) setObserved(badge, false);
    for (const badge of next) setObserved(badge, true);
  };
  const refresh = () => { if (!disposed) for (const badge of visible) paint(badge); };
  // Cover decoding and text updates do not alter the set of animated badges.
  const selector = '.badge-statut.pulse';
  const affectsBadges = (record: MutationRecord) => {
    if (record.type !== 'childList') return false;
    for (const added of Array.from(record.addedNodes)) {
      if (added instanceof Element && (added.matches(selector) || added.querySelector(selector))) return true;
    }
    for (const removed of Array.from(record.removedNodes)) {
      if (removed instanceof Element) for (const badge of observed) {
        if (removed.contains(badge)) return true;
      }
    }
    return false;
  };
  const mutations = new MutationObserver(records => {
    if (disposed) return;
    // Structural changes can affect a whole page. Reconcile once, including
    // any class edits in the same mutation batch, against the final DOM.
    if (records.some(affectsBadges)) { sync(); return; }
    // Class-only updates change membership of a single badge, not the page.
    for (const record of records) {
      if (record.type !== 'attributes' || !(record.target instanceof Element)) continue;
      const badge = record.target;
      if (!observed.has(badge) && !badge.matches(selector)) continue;
      setObserved(badge, badge !== node && node.contains(badge) && badge.matches(selector));
    }
  });
  mutations.observe(node, { childList: true, subtree: true, attributes: true, attributeFilter: ['class'] });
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
    observed.clear(); visible.clear(); painted.clear();
  } };
}

/** Static LED mode allocates no observers or visibility subscriptions. */
export function visiblePulse(node: HTMLElement, enabled = true) {
  let active: ReturnType<typeof mountPulse>;
  let current = false;
  let disposed = false;
  const update = (next: boolean) => {
    if (disposed || next === current) return;
    current = next;
    active?.destroy();
    active = next ? mountPulse(node) : undefined;
  };
  update(enabled);
  return { update, destroy() {
    if (disposed) return;
    disposed = true;
    active?.destroy();
    active = undefined;
  } };
}
