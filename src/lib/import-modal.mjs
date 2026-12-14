/** Native top layer, with an explicit close policy owned by the import component. */
export function importModal(node, requestClose) {
  const doc = node.ownerDocument;
  let outsideDown = false;
  let disposed = false;
  const outside = event => {
    if (event.target !== node) return false;
    const rect = node.getBoundingClientRect();
    return event.clientX < rect.left || event.clientX > rect.right || event.clientY < rect.top || event.clientY > rect.bottom;
  };
  const cancel = event => { event.preventDefault(); reset(); if (!disposed) requestClose(); };
  const down = event => { outsideDown = !disposed && event.isPrimary !== false && (event.button ?? 0) === 0 && outside(event); };
  const reset = () => { outsideDown = false; };
  const click = event => { const close = outsideDown && event.detail !== 0 && (event.button ?? 0) === 0 && outside(event); outsideDown = false; if (close && !disposed) requestClose(); };
  node.showModal();
  node.addEventListener('cancel', cancel);
  node.addEventListener('pointerdown', down);
  node.addEventListener('click', click);
  node.addEventListener('pointercancel', reset);
  return { destroy() {
    if (disposed) return;
    disposed = true;
    node.removeEventListener('cancel', cancel);
    node.removeEventListener('pointerdown', down);
    node.removeEventListener('click', click);
    node.removeEventListener('pointercancel', reset);
    reset();
    if (node.open) node.close();
    // The source menu item is removed when opened; restore its surviving trigger.
    if (!doc.querySelector('dialog[open]') && (doc.activeElement === doc.body || node.contains(doc.activeElement))) {
      doc.querySelector('.btn-importer-unifie')?.focus({preventScroll:true});
    }
  } };
}
