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
  const cancel = event => { event.preventDefault(); if (!disposed) requestClose(); };
  const down = event => { outsideDown = outside(event); };
  const click = event => { const close = outsideDown && outside(event); outsideDown = false; if (close && !disposed) requestClose(); };
  node.addEventListener('cancel', cancel);
  node.addEventListener('pointerdown', down);
  node.addEventListener('click', click);
  node.showModal();
  return { destroy() {
    if (disposed) return;
    disposed = true;
    node.removeEventListener('cancel', cancel);
    node.removeEventListener('pointerdown', down);
    node.removeEventListener('click', click);
    if (node.open) node.close();
    // The source menu item is removed when opened; restore its surviving trigger.
    if (!doc.querySelector('dialog[open]') && (doc.activeElement === doc.body || node.contains(doc.activeElement))) {
      doc.querySelector('.btn-importer-unifie')?.focus({preventScroll:true});
    }
  } };
}
