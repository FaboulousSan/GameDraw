import { completionPercent } from "./completion-progress.mjs";
/** Read-only presentation helpers: unknown or repeated historical IDs do not inflate progress. */
export function badgeProgress(definitions: readonly {id: string}[], unlocked: ReadonlySet<string>) {
  const ids = new Set<string>();
  let count = 0;
  for (const {id} of definitions) {
    if (ids.has(id)) continue;
    ids.add(id);
    if (unlocked.has(id)) count++;
  }
  return { count, total: ids.size, percent: completionPercent(count, ids.size) };
}
const dateFormatters = new Map<string, Intl.DateTimeFormat>();
export function formatStatsDate(iso: string, language: string, full = false): string {
  const date = new Date(iso);
  if (!Number.isFinite(date.getTime())) return language === 'en' ? 'Unknown date' : 'Date inconnue';
  const locale = language === 'en' ? 'en-US' : 'fr-FR';
  const key = `${locale}:${full}`;
  let formatter = dateFormatters.get(key);
  if (!formatter) {
    formatter = new Intl.DateTimeFormat(locale, {day:'numeric', month:'short', ...(full ? {year:'numeric'} : {})});
    dateFormatters.set(key, formatter);
  }
  return formatter.format(date);
}
/** Top layer, browser-managed focus trap; restore the originating button on teardown. */
export function openBadgeDialog(node: HTMLDialogElement, onDismiss: () => void) {
  const doc = node.ownerDocument;
  const previous = doc.activeElement;
  let disposed = false, dismissed = false, outsideDown = false;
  const outside = (event: MouseEvent) => {
    if (event.target !== node) return false;
    const r = node.getBoundingClientRect();
    return event.clientX < r.left || event.clientX > r.right || event.clientY < r.top || event.clientY > r.bottom;
  };
  const reset = () => { outsideDown = false; };
  const down = (event: PointerEvent) => {
    outsideDown = !disposed && !dismissed && event.isPrimary !== false && event.button === 0 && outside(event);
  };
  const backdrop = (event: MouseEvent) => {
    const close = outsideDown && event.detail !== 0 && event.button === 0 && outside(event);
    reset();
    if (close && !disposed && !dismissed) { dismissed = true; onDismiss(); }
  };
  node.showModal();
  node.addEventListener("pointerdown", down);
  node.addEventListener("pointercancel", reset);
  node.addEventListener("click", backdrop);
  node.querySelector<HTMLButtonElement>('.fermer-agrandi')?.focus();
  return { destroy() {
    if (disposed) return;
    disposed = true;
    reset();
    node.removeEventListener("pointerdown", down);
    node.removeEventListener("pointercancel", reset);
    node.removeEventListener("click", backdrop);
    if (node.open) node.close();
    if (previous instanceof HTMLElement && previous.isConnected && !doc.querySelector('dialog[open]')) previous.focus({preventScroll:true});
  } };
}

/** First record wins, matching the previous Array.find behaviour. */
export function badgeDateIndex(records: readonly {id:string; dateDebloquee:string}[]): Map<string,string> {
  const index = new Map<string,string>();
  for (const record of records) if (!index.has(record.id)) index.set(record.id, record.dateDebloquee);
  return index;
}

/** Periods are slices of the cached 182-day calendar; intensity is relative to the selected period. */
export function activityPeriod<T extends {date:string; compte:number; niveau:number}>(calendar: readonly T[], length: number) {
  const count = Number.isFinite(length) ? Math.max(0, Math.trunc(length)) : 0;
  const selected = count > 0 ? calendar.slice(-count) : [];
  let draws = 0, active = 0, peak = 0;
  for (const day of selected) {
    draws += day.compte;
    if (day.compte > 0) active++;
    peak = Math.max(peak, day.compte);
  }
  const days = selected.map(day => ({...day, niveau: peak > 0 ? Math.min(4, Math.ceil(day.compte / peak * 4)) : 0}));
  return {days, draws, active, peak};
}

export type BadgeFilter = "all" | "unlocked" | "locked";
const normalized = (value:string) => value.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
/** Filters are presentation only: never mutate definitions, hidden IDs or unlocked records. */
export function filterBadges<T extends {id:string; label:string; description:string; categorie:string; palier?:string}>(
  definitions: readonly T[], unlocked: ReadonlySet<string>, hidden: ReadonlySet<string>, showHidden: boolean, state: BadgeFilter, query: string,
): T[] {
  const words = normalized(query).trim().split(/\s+/).filter(Boolean);
  return definitions.filter(def => {
    if (!showHidden && hidden.has(def.id)) return false;
    if (state === "unlocked" && !unlocked.has(def.id)) return false;
    if (state === "locked" && unlocked.has(def.id)) return false;
    if (!words.length) return true;
    const haystack = normalized(`${def.label} ${def.description} ${def.categorie} ${def.palier ?? ""}`);
    return words.every(word => haystack.includes(word));
  });
}
