/** Drag a native window from a modal header, never from an interactive child. */
export function bindModalDrag(node: HTMLElement, start: () => Promise<void>, report: (error: unknown) => void = console.warn) {
  const down = (event: PointerEvent) => {
    if (event.button !== 0 || !event.isPrimary || event.defaultPrevented || event.pointerType !== 'mouse') return;
    const target = event.target;
    if (!(target instanceof Element) || target.closest('button,a,input,select,textarea,summary,[role="button"],[contenteditable]:not([contenteditable="false"]),[data-no-window-drag]')) return;
    event.preventDefault();
    void start().catch(report);
  };
  node.addEventListener('pointerdown', down);
  return {destroy: () => node.removeEventListener('pointerdown', down)};
}
