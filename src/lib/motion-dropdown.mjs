/** Finite, event-driven dropdown. Svelte owns the value; this action owns visibility/focus. */
export function motionDropdown(root) {
  const trigger = root.querySelector('[data-dropdown-trigger]');
  const menu = root.querySelector('[data-dropdown-menu]');
  if (!trigger || !menu) return;
  const doc = root.ownerDocument;
  const win = doc.defaultView;
  let opened = false;
  const options = () => [...menu.querySelectorAll('[role="option"]:not(:disabled)')];
  const selected = () => options().find(item => item.getAttribute('aria-selected') === 'true');
  function place() {
    const rect = trigger.getBoundingClientRect();
    const bounds = root.getBoundingClientRect();
    if (!opened) return;
    // Absolute menus are clipped by overflow ancestors, not just the viewport.
    let leftEdge = 0, topEdge = 0;
    let rightEdge = doc.documentElement.clientWidth, bottomEdge = doc.documentElement.clientHeight;
    for (let parent = root.parentElement; parent && parent !== doc.documentElement; parent = parent.parentElement) {
      const style = win.getComputedStyle(parent);
      if (style.overflowX === 'visible' && style.overflowY === 'visible') continue;
      const box = parent.getBoundingClientRect();
      const left = box.left + parent.clientLeft, top = box.top + parent.clientTop;
      if (style.overflowX !== 'visible') { leftEdge = Math.max(leftEdge, left); rightEdge = Math.min(rightEdge, left + parent.clientWidth); }
      if (style.overflowY !== 'visible') { topEdge = Math.max(topEdge, top); bottomEdge = Math.min(bottomEdge, top + parent.clientHeight); }
    }
    if (rect.bottom <= topEdge || rect.top >= bottomEdge || rect.right <= leftEdge || rect.left >= rightEdge) { close(false); return; }
    const below = Math.max(0, bottomEdge - bounds.bottom - 12);
    const above = Math.max(0, bounds.top - topEdge - 12);
    const up = below < Math.min(280, menu.scrollHeight) && above > below;
    const available = up ? above : below;
    const menuWidth = Math.min(Math.max(220, rect.width), rightEdge - leftEdge - 16);
    // Do not open an inaccessible menu if even one row cannot fit.
    if (available < 48 || menuWidth < 64) { close(menu.contains(doc.activeElement)); return; }
    menu.dataset.direction = up ? 'up' : 'down';
    menu.style.maxHeight = `${Math.min(320, available)}px`;
    menu.style.width = `${menuWidth}px`;
    const left = Math.max(leftEdge + 8, Math.min(rect.right - menuWidth, rightEdge - menuWidth - 8));
    menu.style.left = `${left - bounds.left - root.clientLeft}px`;
    // Repositioning can shorten or flip the menu; retain the focused row.
    if (menu.contains(doc.activeElement)) revealItem(doc.activeElement);
  }
  function focusItem(item) {
    if (!item) return;
    item.focus({ preventScroll: true });
    revealItem(item);
  }
  function revealItem(item) {
    // Only scroll the menu, not the page/header. Align oversized rows at the top.
    const a = item.getBoundingClientRect(), b = menu.getBoundingClientRect();
    const top = b.top + menu.clientTop + 4;
    const bottom = b.top + menu.clientTop + menu.clientHeight - 4;
    if (a.top < top || a.height > bottom - top) menu.scrollTop += a.top - top;
    else if (a.bottom > bottom) menu.scrollTop += a.bottom - bottom;
  }
  const outside = event => { if (!root.contains(event.target)) close(false); };
  const onScroll = event => { if (!(event.target instanceof win.Node) || !menu.contains(event.target)) place(); };
  const onVisibility = () => { if (doc.hidden) close(false); };
  function open(preferLast = false) {
    if (opened || doc.hidden || trigger.disabled || !options().length) return;
    opened = true;
    menu.hidden = false;
    trigger.setAttribute('aria-expanded', 'true');
    place();
    if (!opened) return;
    focusItem(selected() || (preferLast ? options().at(-1) : options()[0]));
    doc.addEventListener('pointerdown', outside, true);
    doc.addEventListener('visibilitychange', onVisibility);
    win.addEventListener('resize', place);
    win.addEventListener('scroll', onScroll, true);
  }
  function close(restoreFocus) {
    if (!opened) return;
    opened = false;
    trigger.setAttribute('aria-expanded', 'false');
    if (restoreFocus && trigger.isConnected) trigger.focus({ preventScroll: true });
    menu.hidden = true;
    doc.removeEventListener('pointerdown', outside, true);
    doc.removeEventListener('visibilitychange', onVisibility);
    win.removeEventListener('resize', place);
    win.removeEventListener('scroll', onScroll, true);
  }
  function click(event) {
    if (trigger.contains(event.target)) { opened ? close(true) : open(); return; }
    if (opened && event.target.closest('[role="option"]')) close(true);
  }
  function key(event) {
    const k = event.key;
    if (!opened) {
      if (event.target === trigger && (k === 'ArrowDown' || k === 'ArrowUp')) {
        event.preventDefault(); open(k === 'ArrowUp');
      }
      return;
    }
    if (k === 'Escape') { event.preventDefault(); event.stopPropagation(); close(true); return; }
    if (k === 'Tab') {
      // Let the browser move from the trigger to the next/previous control.
      close(true); return;
    }
    const list = options();
    if (!list.length) { close(true); return; }
    const i = list.indexOf(doc.activeElement);
    let next;
    if (k === 'ArrowDown') next = list[(i + 1) % list.length];
    else if (k === 'ArrowUp') next = list[(i <= 0 ? list.length : i) - 1];
    else if (k === 'Home') next = list[0];
    else if (k === 'End') next = list.at(-1);
    else if (k.length === 1 && k !== ' ' && !event.ctrlKey && !event.altKey && !event.metaKey) {
      const normalize = s => s.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLocaleLowerCase();
      const ordered = [...list.slice(i + 1), ...list.slice(0, i + 1)];
      next = ordered.find(el => normalize(el.dataset.label || el.textContent.trim()).startsWith(normalize(k)));
    }
    if (next) { event.preventDefault(); event.stopPropagation(); focusItem(next); }
    // Enter/Space activate the focused native button and its Svelte callback.
  }
  function focusout(event) { if (opened && !root.contains(event.relatedTarget)) close(false); }
  root.addEventListener('click', click);
  root.addEventListener('keydown', key);
  root.addEventListener('focusout', focusout);
  return { destroy() {
    close(false);
    root.removeEventListener('click', click);
    root.removeEventListener('keydown', key);
    root.removeEventListener('focusout', focusout);
  } };
}
