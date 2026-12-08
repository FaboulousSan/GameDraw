/** Native modal for destructive data actions. The owning component decides
 * whether Escape is allowed; clicking the backdrop never confirms anything. */
export function dataModal(node, requestCancel) {
  const previous = node.ownerDocument.activeElement;
  const cancel = event => { event.preventDefault(); requestCancel(); };
  node.addEventListener('cancel', cancel);
  node.showModal();
  node.querySelector('.gd-delete-secondary')?.focus();
  return { destroy() {
    node.removeEventListener('cancel', cancel);
    if (node.open) node.close();
    if (previous?.isConnected && !node.ownerDocument.querySelector('dialog[open]')) previous.focus({preventScroll:true});
  } };
}
