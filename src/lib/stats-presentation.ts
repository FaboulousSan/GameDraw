/** Read-only presentation helpers: unknown or repeated historical IDs do not inflate progress. */
export function badgeProgress(definitions: readonly {id: string}[], unlocked: ReadonlySet<string>) {
  const ids = new Set(definitions.map(d => d.id));
  const count = [...ids].filter(id => unlocked.has(id)).length;
  return { count, total: ids.size, percent: ids.size ? Math.round(count / ids.size * 100) : 0 };
}
export function formatStatsDate(iso: string, language: string, full = false): string {
  const date = new Date(iso);
  if (!Number.isFinite(date.getTime())) return language === 'en' ? 'Unknown date' : 'Date inconnue';
  return new Intl.DateTimeFormat(language === 'en' ? 'en-US' : 'fr-FR', {day:'numeric', month:'short', ...(full ? {year:'numeric'} : {})}).format(date);
}
/** Top layer, browser-managed focus trap; restore the originating button on teardown. */
export function openBadgeDialog(node: HTMLDialogElement, onDismiss: () => void) {
  const previous = node.ownerDocument.activeElement;
  node.showModal();
  node.querySelector<HTMLButtonElement>('.fermer-agrandi')?.focus();
  const backdrop = (event: MouseEvent) => {
    if (event.target !== node) return;
    const r = node.getBoundingClientRect();
    if (event.clientX < r.left || event.clientX > r.right || event.clientY < r.top || event.clientY > r.bottom) onDismiss();
  };
  node.addEventListener("click", backdrop);
  return { destroy() {
    node.removeEventListener("click", backdrop);
    if (node.open) node.close();
    if (previous instanceof HTMLElement && previous.isConnected) previous.focus({preventScroll:true});
  } };
}
