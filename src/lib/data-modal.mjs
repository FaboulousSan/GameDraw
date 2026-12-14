/** Native modal for destructive data actions. The owning component decides
 * whether Escape is allowed; clicking the backdrop never confirms anything. */
export function dataModal(node, requestCancel) {
  const previous = node.ownerDocument.activeElement;
  let disposed = false;
  const cancel = event => { event.preventDefault(); if (!disposed) requestCancel(); };
  node.showModal();
  node.addEventListener('cancel', cancel);
  node.querySelector('.gd-delete-secondary')?.focus();
  return { destroy() {
    if (disposed) return;
    disposed = true;
    node.removeEventListener('cancel', cancel);
    if (node.open) node.close();
    if (previous?.isConnected && !node.ownerDocument.querySelector('dialog[open]')) previous.focus({preventScroll:true});
  } };
}
