/** Single delegated pointer controller: no component timers, no bitmap changes. */
export const GLASS_HOVER_KEY = 'gamedraw.cover-glass-hover.v1';
export function readGlassHover(getStorage: () => Pick<Storage,'getItem'>): boolean {
  try { return getStorage().getItem(GLASS_HOVER_KEY) !== 'off'; } catch { return true; }
}
export function applyGlassHover(root: HTMLElement, enabled: boolean): void {
  root.dataset.gdCoverGlassHover = enabled ? 'on' : 'off';
}
export function saveGlassHover(root: HTMLElement, getStorage: () => Pick<Storage,'setItem'>, enabled: boolean): boolean {
  applyGlassHover(root, enabled);
  try { getStorage().setItem(GLASS_HOVER_KEY, enabled ? 'on' : 'off'); return true; } catch { return false; }
}
export function glassPosition(x: number, y: number, rect: Pick<DOMRect,'left'|'top'|'width'|'height'>): {x:number;y:number} | null {
  if (![x,y,rect.left,rect.top,rect.width,rect.height].every(Number.isFinite) || rect.width <= 0 || rect.height <= 0) return null;
  const percent = (n: number) => Math.round(Math.max(0, Math.min(100,n))*10)/10;
  return {x:percent((x-rect.left)/rect.width*100), y:percent((y-rect.top)/rect.height*100)};
}
export function installGlassHover(doc: Document, win: Window): () => void {
  const root=doc.documentElement;
  const media=win.matchMedia('(any-hover: hover) and (any-pointer: fine) and (prefers-reduced-motion: no-preference) and (forced-colors: none)');
  let active: HTMLElement | null = null, pending=0, x=0, y=0;
  function eligible(el: HTMLElement): boolean {
    return !doc.hidden && media.matches && root.dataset.gdCoverGlassHover !== 'off' && root.dataset.gdCoverGlassEco !== 'on' && el.isConnected &&
      (el.matches('.gd-cover-finish-sample[data-finish="ice"]') || (root.dataset.gdCoverFinish==='ice' && el.matches('.gamedraw-cover-frame.ice-eligible')));
  }
  let lastX = -1, lastY = -1;
  function clear() {
    lastX = lastY = -1;
    if(pending) {win.cancelAnimationFrame(pending);pending=0;}
    if(active) {active.removeAttribute('data-gd-glass-hover');active.style.removeProperty('--gd-ice-x');active.style.removeProperty('--gd-ice-y');active=null;}
  }
  function paint() {
    pending=0;
    if(!active || !eligible(active)) {clear();return;}
    const pos=glassPosition(x,y,active.getBoundingClientRect());
    if(!pos) {clear();return;}
    if (pos.x !== lastX) active.style.setProperty('--gd-ice-x',`${pos.x}%`);
    if (pos.y !== lastY) active.style.setProperty('--gd-ice-y',`${pos.y}%`);
    if (lastX < 0) active.setAttribute('data-gd-glass-hover','');
    lastX = pos.x; lastY = pos.y;
  }
  function move(e: PointerEvent) {
    if(doc.hidden || e.pointerType!=='mouse' || !media.matches || (root.dataset.gdCoverGlassHover==='off' || root.dataset.gdCoverGlassEco==='on')) {clear();return;}
    const el=(e.target as Element | null)?.closest?.('.gamedraw-cover-frame.ice-eligible,.gd-cover-finish-sample[data-finish="ice"]') as HTMLElement | null | undefined;
    if(!el || !eligible(el)) {clear();return;}
    if(el!==active) {clear();active=el;}
    x=e.clientX;y=e.clientY;
    if(!pending) pending=win.requestAnimationFrame(paint);
  }
  function out(e: PointerEvent) {if(active && (!e.relatedTarget || !active.contains(e.relatedTarget as Node))) clear();}
  function hidden() {if(doc.hidden) clear();}
  // Reset on option changes, even when the pointer does not move.
  const observer=new MutationObserver(clear);
  observer.observe(root,{attributes:true,attributeFilter:['data-gd-cover-finish','data-gd-cover-glass-hover','data-gd-cover-glass-eco','data-gd-cover-glass-intensity']});
  doc.addEventListener('pointermove',move,{passive:true});
  doc.addEventListener('pointerout',out,{passive:true});
  doc.addEventListener('pointercancel',clear);
  doc.addEventListener('scroll',clear,{capture:true,passive:true});
  doc.addEventListener('visibilitychange',hidden);
  win.addEventListener('blur',clear);
  media.addEventListener('change',clear);
  return () => {clear();observer.disconnect();doc.removeEventListener('pointermove',move);doc.removeEventListener('pointerout',out);doc.removeEventListener('pointercancel',clear);doc.removeEventListener('scroll',clear,true);doc.removeEventListener('visibilitychange',hidden);win.removeEventListener('blur',clear);media.removeEventListener('change',clear);};
}
