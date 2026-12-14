/** STAB-C9 : animations finies, sans dependance ni boucle de rendu. */
const REDUCED = "(prefers-reduced-motion: reduce)";
export const UI_EASING = "cubic-bezier(.2,.8,.2,1)";
export function prefersReducedMotion(): boolean {
  return typeof window !== "undefined" && typeof window.matchMedia === "function" && window.matchMedia(REDUCED).matches;
}
export function motionDuration(ms: number, reduced = prefersReducedMotion()): number {
  return reduced || !Number.isFinite(ms) ? 0 : Math.max(0, Math.min(ms, 300));
}
export function motionScrollBehavior(): ScrollBehavior {
  const forced = typeof window !== "undefined" && typeof window.matchMedia === "function" && window.matchMedia("(forced-colors: active)").matches;
  return prefersReducedMotion() || forced ? "instant" : "smooth";
}
/** Finite entrance shared by groups and keyed views. A view stops before
 * interaction, so a moving ancestor cannot displace a newly opened menu. */
function finiteEntrance(node: HTMLElement, frames: Keyframe[], duration: number, interactive = false) {
  const doc = node.ownerDocument;
  const media = doc.defaultView?.matchMedia?.(REDUCED);
  const forced = doc.defaultView?.matchMedia?.("(forced-colors: active)");
  const ms = motionDuration(duration, Boolean(media?.matches || forced?.matches));
  if (!ms || typeof node.animate !== "function" || doc.hidden) return;
  let animation: Animation;
  try { animation = node.animate(frames, { duration: ms, easing: UI_EASING, fill: "none" }); }
  catch { return; }
  let disposed = false;
  const cleanup = () => {
    if (disposed) return;
    disposed = true;
    media?.removeEventListener("change", onMotionChange);
    forced?.removeEventListener("change", onMotionChange);
    doc.removeEventListener("visibilitychange", onVisibilityChange);
    node.removeEventListener("pointerdown", stop, true);
    node.removeEventListener("focusin", stop, true);
    animation.removeEventListener("finish", cleanup);
    animation.removeEventListener("cancel", cleanup);
  };
  const stop = () => { if (!disposed) { cleanup(); animation.cancel(); } };
  const onMotionChange = () => { if (media?.matches || forced?.matches) stop(); };
  const onVisibilityChange = () => { if (doc.hidden) stop(); };
  media?.addEventListener("change", onMotionChange);
  forced?.addEventListener("change", onMotionChange);
  doc.addEventListener("visibilitychange", onVisibilityChange);
  animation.addEventListener("finish", cleanup);
  animation.addEventListener("cancel", cleanup);
  if (interactive) {
    node.addEventListener("pointerdown", stop, true);
    node.addEventListener("focusin", stop, true);
  }
  // A visibility or accessibility change may occur during WAAPI setup.
  onMotionChange();
  onVisibilityChange();
  return { destroy: stop };
}
/** One short WAAPI entrance per group, never on a cover or native dialog. */
export function motionEntrance(node: HTMLElement, duration = 200) {
  return finiteEntrance(node, [{ opacity: .65, transform: "translateY(5px)" }, { opacity: 1, transform: "translateY(0px)" }], duration, true);
}
/** Preserve the three tab modes; no persistent transform or fill. */
export function motionView(node: HTMLElement, direction = 0) {
  const offset = Math.sign(direction || 0) * 10;
  return finiteEntrance(node, offset
    ? [{ opacity: .78, transform: `translateX(${offset}px)` }, { opacity: 1, transform: "translateX(0px)" }]
    : [{ opacity: .78 }, { opacity: 1 }], offset ? 200 : 170, true);
}

/** T2A: move a small decorative rail under the active tab. The solid active
 * button stays readable even when the rail is travelling or JS is unavailable. */
export function motionNavigation(node: HTMLElement) {
  const rail = node.querySelector<HTMLElement>("[data-nav-rail]");
  if (!rail) return;
  let disposed = false;
  let previous: HTMLElement | null = null;
  let previousGeometry = "";
  let previousRailX = "";
  const update = () => {
    if (disposed) return;
    const active = node.querySelector<HTMLElement>("button.active");
    if (!active || active.offsetWidth === 0 || node.clientWidth === 0) { rail.removeAttribute("data-ready"); previous = null; previousGeometry = ""; previousRailX = ""; return; }
    const changed = active !== previous;
    const railX = `${active.offsetLeft + active.offsetWidth / 2 - 14}px`;
    if (railX !== previousRailX) { rail.style.setProperty("--rail-x", railX); previousRailX = railX; }
    if (!rail.hasAttribute("data-ready")) rail.setAttribute("data-ready", "true");
    const left = active.offsetLeft, right = left + active.offsetWidth;
    const geometry = `${node.clientWidth}:${node.scrollWidth}:${left}:${right}`;
    if ((changed || geometry !== previousGeometry) && node.scrollWidth > node.clientWidth) {
      // Initial layout and resize must expose the active tab too. Manual
      // scrolling is not observed, so browsing other tabs is never interrupted.
      const behavior = changed && previous ? motionScrollBehavior() : "instant";
      // During a resize, keep the keyboard-focused tab in view rather than
      // jumping back to the selected tab. Actual selection still wins.
      const focused = node.ownerDocument.activeElement;
      const target = !changed && focused instanceof HTMLElement && node.contains(focused) && focused.matches("button") ? focused : active;
      const targetLeft = target.offsetLeft, targetRight = targetLeft + target.offsetWidth;
      if (targetLeft < node.scrollLeft) node.scrollTo({ left: Math.max(0, targetLeft - 3), behavior });
      else if (targetRight > node.scrollLeft + node.clientWidth) node.scrollTo({ left: targetRight - node.clientWidth + 3, behavior });
    }
    previousGeometry = geometry;
    previous = active;
  };
  const resize = typeof ResizeObserver === "function" ? new ResizeObserver(update) : null;
  const observeSizes = () => {
    resize?.disconnect();
    resize?.observe(node);
    node.querySelectorAll("button").forEach(button => resize?.observe(button));
  };
  const observer = new MutationObserver(records => {
    if (disposed) return;
    if (records.some(record => record.type === "childList")) observeSizes();
    update();
  });
  observer.observe(node, { subtree: true, childList: true, attributes: true, attributeFilter: ["class"] });
  observeSizes();
  update();
  return { destroy() { if (disposed) return; disposed = true; observer.disconnect(); resize?.disconnect(); rail.removeAttribute("data-ready"); } };
}

/** T2C6: a finite satin sweep on entry into the header; no mousemove or polling. */
export function motionHeader(node: HTMLElement) {
  const layer = node.querySelector<HTMLElement>("[data-header-sheen]");
  if (!layer) return;
  const doc = node.ownerDocument;
  const media = doc.defaultView?.matchMedia?.(REDUCED);
  const forced = doc.defaultView?.matchMedia?.("(forced-colors: active)");
  let animation: Animation | undefined;
  let disposed = false;
  const detach = () => {
    media?.removeEventListener("change", onMotion);
    forced?.removeEventListener("change", onMotion);
    doc.removeEventListener("visibilitychange", onVisibility);
  };
  const stop = () => {
    const previous = animation; animation = undefined;
    if (previous) { detach(); previous.onfinish = null; previous.oncancel = null; previous.cancel(); }
  };
  const play = () => {
    if (disposed || media?.matches || forced?.matches || doc.hidden || !layer.animate) return;
    if (animation?.playState === "running") return;
    stop();
    try { animation = layer.animate([
      { opacity: 0, transform: "translateX(-105%)" },
      { opacity: .7, offset: .22 },
      { opacity: .85, offset: .46 },
      { opacity: .52, offset: .76 },
      { opacity: 0, transform: "translateX(105%)" },
    ], { duration: 720, easing: UI_EASING, fill: "none" }); } catch { return; }
    const active = animation;
    media?.addEventListener("change", onMotion);
    forced?.addEventListener("change", onMotion);
    doc.addEventListener("visibilitychange", onVisibility);
    active.onfinish = () => { if (animation === active) stop(); };
    active.oncancel = () => { if (animation === active) { animation = undefined; detach(); active.onfinish = null; active.oncancel = null; } };
  };
  const pointer = (event: PointerEvent) => { if (event.pointerType !== "touch") play(); };
  const focus = (event: FocusEvent) => {
    if (event.target instanceof Element && event.target.matches(":focus-visible") &&
      (!(event.relatedTarget instanceof Node) || !node.contains(event.relatedTarget))) play();
  };
  const onMotion = () => { if (media?.matches || forced?.matches) stop(); };
  const onVisibility = () => { if (doc.hidden) stop(); };
  node.addEventListener("pointerenter", pointer);
  node.addEventListener("focusin", focus);
  return { destroy() { if (disposed) return; disposed = true; stop(); node.removeEventListener("pointerenter", pointer); node.removeEventListener("focusin", focus); } };
}

/** Confirm only an acknowledged write, not a saved-state remount or category change. */
export function saveConfirmationMotion(node: HTMLElement, state: "idle" | "saving" | "saved" | "error") {
  let previous = state;
  let disposed = false;
  let active: ReturnType<typeof finiteEntrance>;
  function update(next: typeof state) {
    if (disposed || next === previous) return;
    const confirmed = previous === "saving" && next === "saved";
    previous = next;
    active?.destroy();
    active = undefined;
    if (confirmed) active = finiteEntrance(node, [
      { opacity: .65, transform: "scale(.86)" },
      { opacity: 1, transform: "scale(1)" },
    ], 280);
  }
  return { update, destroy() { if (disposed) return; disposed = true; active?.destroy(); active = undefined; } };
}
