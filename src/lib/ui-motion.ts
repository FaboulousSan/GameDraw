/** STAB-C9 : animations finies, sans dependance ni boucle de rendu. */
const REDUCED = "(prefers-reduced-motion: reduce)";
export const UI_EASING = "cubic-bezier(.2,.8,.2,1)";
export function prefersReducedMotion(): boolean {
  return typeof window !== "undefined" && typeof window.matchMedia === "function" && window.matchMedia(REDUCED).matches;
}
export function motionDuration(ms: number, reduced = prefersReducedMotion()): number {
  return reduced || !Number.isFinite(ms) ? 0 : Math.max(0, Math.min(ms, 300));
}
/** Navigation has its own live Eco policy, without changing user preferences. */
export function navigationEco(doc: Document | undefined = typeof document === "undefined" ? undefined : document): boolean {
  return doc?.documentElement?.getAttribute("data-gd-navigation-eco") === "on";
}
function watchNavigationEco(doc: Document, stop: () => void): MutationObserver | undefined {
  const Observer = doc.defaultView?.MutationObserver;
  if (!Observer || !doc.documentElement) return;
  const observer = new Observer(() => { if (navigationEco(doc)) stop(); });
  observer.observe(doc.documentElement, { attributes: true, attributeFilter: ["data-gd-navigation-eco"] });
  return observer;
}
export function motionScrollBehavior(): ScrollBehavior {
  const forced = typeof window !== "undefined" && typeof window.matchMedia === "function" && window.matchMedia("(forced-colors: active)").matches;
  return prefersReducedMotion() || forced || navigationEco() ? "instant" : "smooth";
}
/** Finite entrance shared by groups and keyed views. A view stops before
 * interaction, so a moving ancestor cannot displace a newly opened menu. */
function finiteEntrance(node: HTMLElement | SVGElement, frames: Keyframe[], duration: number, interactive = false, interactionNode: Element = node, respectNavigationEco = false) {
  const doc = node.ownerDocument;
  const media = doc.defaultView?.matchMedia?.(REDUCED);
  const forced = doc.defaultView?.matchMedia?.("(forced-colors: active)");
  const ms = motionDuration(duration, Boolean(media?.matches || forced?.matches));
  if (!ms || typeof node.animate !== "function" || doc.hidden || (respectNavigationEco && navigationEco(doc))) return;
  let animation: Animation;
  try { animation = node.animate(frames, { duration: ms, easing: UI_EASING, fill: "none" }); }
  catch { return; }
  let disposed = false;
  let ecoObserver: MutationObserver | undefined;
  const cleanup = () => {
    if (disposed) return;
    disposed = true;
    ecoObserver?.disconnect();
    media?.removeEventListener("change", onMotionChange);
    forced?.removeEventListener("change", onMotionChange);
    doc.removeEventListener("visibilitychange", onVisibilityChange);
    interactionNode.removeEventListener("pointerdown", stop, true);
    interactionNode.removeEventListener("focusin", stop, true);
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
    interactionNode.addEventListener("pointerdown", stop, true);
    interactionNode.addEventListener("focusin", stop, true);
  }
  if (respectNavigationEco) ecoObserver = watchNavigationEco(doc, stop);
  // A visibility or accessibility change may occur during WAAPI setup.
  onMotionChange();
  onVisibilityChange();
  if (respectNavigationEco && navigationEco(doc)) stop();
  return { destroy: stop };
}
/** One short WAAPI entrance per group, never on a cover or native dialog. */
export function motionEntrance(node: HTMLElement, duration = 200) {
  return finiteEntrance(node, [{ opacity: .65, transform: "translateY(5px)" }, { opacity: 1, transform: "translateY(0px)" }], duration, true);
}
/** Preserve the three tab modes; no persistent transform or fill. */
export function motionView(node: HTMLElement, direction = 0) {
  const offset = Math.sign(direction || 0) * 6;
  return finiteEntrance(node, offset
    ? [{ opacity: .90, transform: `translateX(${offset}px)` }, { opacity: 1, transform: "translateX(0px)" }]
    : [{ opacity: .90 }, { opacity: 1 }], offset ? 150 : 130, true, node, true);
}

/** Stable menu entrance: placement and focused-row geometry never move. */
export function motionContextMenu(node: HTMLElement) {
  return finiteEntrance(node, [{ opacity: .90 }, { opacity: 1 }], 120, false, node, true);
}

/** Native confirmation: geometry is fixed from the first frame; the emblem
 * alone may rotate. Eco/accessibility changes cancel, never replay. */
export function motionConfirmation(node: HTMLDialogElement) {
  const panel = finiteEntrance(node, [{ opacity: .92 }, { opacity: 1 }], 120, true, node, true);
  const ring = node.querySelector<SVGElement>(".confirmation-ring");
  const emblem = ring ? finiteEntrance(ring, [{ opacity: .15, transform: "rotate(-32deg)" }, { opacity: .65, transform: "none" }], 260, true, node, true) : undefined;
  return { destroy() { panel?.destroy(); emblem?.destroy(); } };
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
      const behavior = changed && previous && !navigationEco(node.ownerDocument) ? motionScrollBehavior() : "instant";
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
  let ecoObserver: MutationObserver | undefined;
  const detach = () => {
    ecoObserver?.disconnect(); ecoObserver = undefined;
    media?.removeEventListener("change", onMotion);
    forced?.removeEventListener("change", onMotion);
    doc.removeEventListener("visibilitychange", onVisibility);
  };
  const stop = () => {
    const previous = animation; animation = undefined;
    if (previous) { detach(); previous.onfinish = null; previous.oncancel = null; previous.cancel(); }
  };
  const play = () => {
    if (disposed || media?.matches || forced?.matches || doc.hidden || navigationEco(doc) || !layer.animate) return;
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
    ecoObserver = watchNavigationEco(doc, () => { if (animation === active) stop(); });
    active.onfinish = () => { if (animation === active) stop(); };
    active.oncancel = () => { if (animation === active) { animation = undefined; detach(); active.onfinish = null; active.oncancel = null; } };
    if (navigationEco(doc)) stop();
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


/** M07B: one finite click response per game detail, no timer or initial animation.
 * This is interaction feedback, never confirmation of a successful save. */
export function detailControlMotion(node: HTMLElement, enabled: boolean) {
  let disposed = false;
  let active: ReturnType<typeof finiteEntrance>;
  const stop = () => { active?.destroy(); active = undefined; };
  const click = (event: MouseEvent) => {
    if (disposed || !enabled || event.defaultPrevented || event.button !== 0) return;
    const target = event.target as Element | null;
    const control = target?.closest?.<HTMLButtonElement>("button[data-detail-motion]");
    if (!control || !node.contains(control) || control.disabled || control.getAttribute("aria-disabled") === "true") return;
    stop();
    const kind = control.getAttribute("data-detail-motion");
    const icon = kind === "rating" || kind === "heart" || kind === "award" ? control.querySelector<SVGElement>("svg") : null;
    if (icon && typeof icon.animate === "function") {
      // Animate the glyph, not the hit target. No extra DOM nodes or animation loops.
      const frames: Keyframe[] = kind === "heart" ? [
        { transform: "scale(1)" },
        { transform: "scale(1.32)", offset: .28 },
        { transform: "scale(.98)", offset: .52 },
        { transform: "scale(1.15)", offset: .73 },
        { transform: "scale(1)" },
      ] : kind === "award" ? [
        { transform: "translateY(0px) scale(1)" },
        { transform: "translateY(-3px) scale(1.22)", offset: .35 },
        { transform: "translateY(1px) scale(.96)", offset: .72 },
        { transform: "translateY(0px) scale(1)" },
      ] : [
        { transform: "scale(1) rotate(0deg)" },
        { transform: "scale(1.3) rotate(-8deg)", offset: .36 },
        { transform: "scale(.98) rotate(3deg)", offset: .75 },
        { transform: "scale(1) rotate(0deg)" },
      ];
      active = finiteEntrance(icon, frames, kind === "heart" ? 300 : 260, true, control);
    } else {
      active = finiteEntrance(control, [
        { opacity: .8, transform: "scale(.97)" },
        { opacity: 1, transform: "scale(1)" },
      ], 160, true);
    }
  };
  node.addEventListener("click", click);
  return {
    update(next: boolean) { if (disposed) return; enabled = next; if (!enabled) stop(); },
    destroy() { if (disposed) return; disposed = true; stop(); node.removeEventListener("click", click); },
  };
}
