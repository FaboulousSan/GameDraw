/** A short non-interactive accent sweep on an actual theme switch. */
let current = null;
export function themeSweep(doc, accent, reduced = doc.defaultView?.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false) {
  current?.();
  const forced = doc.defaultView?.matchMedia?.('(forced-colors: active)');
  if (reduced || forced?.matches || doc.hidden || !doc.body || typeof doc.body.animate !== 'function') return;
  const node = doc.createElement('div');
  node.setAttribute('aria-hidden', 'true');
  node.className = 'theme-motion-sweep';
  node.style.setProperty('--sweep-accent', accent);
  doc.body.append(node);
  const media = doc.defaultView?.matchMedia?.('(prefers-reduced-motion: reduce)');
  let animation;
  let disposed = false;
  function dispose() {
    if (disposed) return;
    disposed = true;
    if (current === dispose) current = null;
    node.remove();
    media?.removeEventListener('change', onChange);
    forced?.removeEventListener('change', onChange);
    doc.removeEventListener('visibilitychange', onChange);
    animation?.removeEventListener('finish', dispose);
    animation?.removeEventListener('cancel', dispose);
    animation?.cancel();
  }
  function onChange() { if (doc.hidden || media?.matches || forced?.matches) dispose(); }
  try { animation = node.animate([{opacity:.20}, {opacity:0}], {duration:240, easing:'ease-out',fill:'none'}); }
  catch { node.remove(); return; }
  current = dispose;
  animation.addEventListener('finish',dispose,{once:true});
  animation.addEventListener('cancel',dispose,{once:true});
  media?.addEventListener('change',onChange);
  forced?.addEventListener('change',onChange);
  doc.addEventListener('visibilitychange',onChange);
  // Recheck after setup; never leave a sweep active if policy changed.
  onChange();
}

/** Delegated preview sheen: one finite animation per gallery, no idle loop. */
export function themeTileMotion(node, options = {}) {
  const { tileSelector = ".gd-studio-tile", sheenSelector = "[data-theme-sheen]", duration = 460 } = options;
  const doc = node.ownerDocument;
  const media = doc.defaultView?.matchMedia?.('(prefers-reduced-motion: reduce)');
  const forced = doc.defaultView?.matchMedia?.('(forced-colors: active)');
  let enabled = options.enabled !== false;
  let active = null;
  let animation = null;
  let disposed = false;
  let watching = false;
  let removalObserver = null;
  function watch() {
    if (watching) return;
    watching = true;
    doc.addEventListener('visibilitychange', onChange);
    media?.addEventListener('change', onChange);
    forced?.addEventListener('change', onChange);
  }
  function unwatch() {
    removalObserver?.disconnect();
    removalObserver = null;
    if (!watching) return;
    watching = false;
    doc.removeEventListener('visibilitychange', onChange);
    media?.removeEventListener('change', onChange);
    forced?.removeEventListener('change', onChange);
  }
  function stop() {
    unwatch();
    const old = animation;
    animation = null;
    active = null;
    if (old) { old.onfinish = null; old.oncancel = null; old.cancel(); }
  }
  function enter(event) {
    const tile = event.target?.closest?.(tileSelector);
    if (disposed || !enabled || event.pointerType === 'touch' || !tile || !node.contains(tile) || tile === active || tile.disabled || tile.getAttribute('aria-disabled') === 'true' || doc.hidden || media?.matches || forced?.matches) return;
    // A touch/mouse click may emit focusin too: only keyboard-visible focus gets a sheen.
    if (event.type === 'focusin' && typeof tile.matches === 'function' && !tile.matches(':focus-visible')) return;
    if (event.relatedTarget?.nodeType && tile.contains(event.relatedTarget)) return;
    const sheen = tile.querySelector(sheenSelector);
    if (!sheen?.animate) return;
    stop();
    try {
      const next = sheen.animate([{opacity:0,transform:'translateX(-105%)'},{opacity:.7,offset:.3},{opacity:0,transform:'translateX(105%)'}], {duration,easing:'cubic-bezier(.2,.8,.2,1)',fill:'none'});
      active = tile; animation = next;
      watch();
      next.onfinish = next.oncancel = () => { if (animation === next) { unwatch(); next.onfinish = next.oncancel = null; animation = null; active = null; } };
      // A filtered or paginated gallery may remove the active card mid-sheen.
      // Watch structural changes only for the lifetime of this finite animation.
      const checkTarget = () => {
        if (animation === next && (!node.contains(tile) || !tile.contains(sheen))) stop();
      };
      const Observer = doc.defaultView?.MutationObserver;
      if (typeof Observer === 'function') {
        removalObserver = new Observer(checkTarget);
        removalObserver.observe(node, { childList: true, subtree: true });
      }
      checkTarget();
      onChange(); // Recheck the policy after animation setup.
    } catch { stop(); }
  }
  function onChange() { if (doc.hidden || media?.matches || forced?.matches) stop(); }
  node.addEventListener('pointerover', enter);
  node.addEventListener('focusin', enter);
  return { update(value) {
    enabled = value !== false;
    if (!enabled) stop();
  }, destroy() {
    if (disposed) return;
    disposed = true; stop();
    node.removeEventListener('pointerover', enter);
    node.removeEventListener('focusin', enter);
  } };
}

/** Reuse the studio controller on game grids. Sheen is confined to the card edge. */
export function gameCardMotion(node, enabled = true) {
  return themeTileMotion(node, {enabled, tileSelector: ".gd-game-card", sheenSelector: "[data-card-sheen]", duration: 420});
}

/** One short edge highlight for the notification mode selector. */
export function noticeModeMotion(node) {
  return themeTileMotion(node, {tileSelector: ".notice-mode-card", sheenSelector: "[data-notice-sheen]", duration: 380});
}

/** One short edge highlight for the settings categories. */
export function settingsNavMotion(node) {
  return themeTileMotion(node, {tileSelector: ".item-sidebar", sheenSelector: "[data-settings-sheen]", duration: 340});
}

/** Animate only the decorative confirmation ring after a committed draw. */
export function drawResultMotion(node, active = false) {
  const doc = node.ownerDocument;
  const media = doc.defaultView?.matchMedia?.('(prefers-reduced-motion: reduce)');
  const forced = doc.defaultView?.matchMedia?.('(forced-colors: active)');
  let animation = null;
  let previous = false;
  let disposed = false;
  let watching = false;
  function watch() {
    if (watching) return;
    watching = true;
    doc.addEventListener('visibilitychange', onChange);
    media?.addEventListener('change', onChange);
    forced?.addEventListener('change', onChange);
  }
  function unwatch() {
    if (!watching) return;
    watching = false;
    doc.removeEventListener('visibilitychange', onChange);
    media?.removeEventListener('change', onChange);
    forced?.removeEventListener('change', onChange);
  }
  function stop() {
    unwatch();
    const old = animation; animation = null;
    if (old) { old.onfinish = null; old.oncancel = null; old.cancel(); }
  }
  function update(value) {
    if (disposed || value === previous) return;
    previous = value; stop();
    if (!value || doc.hidden || media?.matches || forced?.matches) return;
    const ring = node.querySelector('[data-result-ring]');
    if (!ring?.animate) return;
    try {
      const next = ring.animate([{strokeDashoffset: 1}, {strokeDashoffset: 0}], {duration: 420, easing: 'cubic-bezier(.2,.8,.2,1)', fill: 'none'});
      animation = next;
      watch();
      next.onfinish = next.oncancel = () => {
        if (animation === next) { unwatch(); next.onfinish = next.oncancel = null; animation = null; }
      };
      onChange();
    } catch { stop(); }
  }
  function onChange() { if (doc.hidden || media?.matches || forced?.matches) stop(); }
  update(active);
  return { update, destroy() { if (disposed) return; disposed = true; stop(); } };
}

/** A single finite edge sheen shared across all achievement categories. */
export function badgeCardMotion(node) {
  return themeTileMotion(node, {tileSelector: '.carte-badge', sheenSelector: '[data-badge-sheen]', duration: 360});
}
