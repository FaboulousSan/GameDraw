/** Read-only provider previews. These are not verified or persisted artworks. */
export type PreviewProvider = 'current' | 'steam' | 'steamgriddb' | 'igdb';
export type PreviewChoice = { id: string; label: string; provider: PreviewProvider; path: string | null; appId?: number };
export type PreviewSelection = { left: string | null; right: string | null };
export type PreviewResult = { id: number; nom: string; coverUrl: string | null };
export type GridPreviewResult = { id: number; thumb: string; authorName: string | null; style: string | null };
function httpsImage(value: string | null): string | null {
  if (!value) return null;
  try { const u = new URL(value); return u.protocol === 'https:' && !u.username && !u.password ? u.href : null; }
  catch { return null; }
}
const validId = (id: number) => Number.isSafeInteger(id) && id > 0;
export function providerPreviews(provider: 'steam' | 'igdb', results: readonly PreviewResult[]): PreviewChoice[] {
  const choices: PreviewChoice[] = [];
  const seen = new Set<number>();
  for (const result of results) {
    if (!validId(result.id) || seen.has(result.id) || (provider === 'steam' && result.id > 0xffffffff)) continue;
    const path = httpsImage(result.coverUrl);
    if (provider === 'igdb' && !path) continue;
    seen.add(result.id);
    choices.push({ id: `${provider}:${result.id}`, label: result.nom, provider, path, ...(provider === 'steam' ? {appId:result.id} : {}) });
  }
  return choices;
}
export function gridPreviews(results: readonly GridPreviewResult[]): PreviewChoice[] {
  const seen = new Set<number>();
  const choices: PreviewChoice[] = [];
  for (const result of results) {
    const path = httpsImage(result.thumb);
    if (!validId(result.id) || seen.has(result.id) || !path) continue;
    seen.add(result.id);
    choices.push({id:`steamgriddb:${result.id}`, label:`#${result.id} · ${result.authorName || result.style || 'SteamGridDB'}`, provider:'steamgriddb', path});
  }
  return choices;
}
/** One explicitly pinned, read-only remote preview, scoped by the caller to its game. */
export function pinPreview(choice: PreviewChoice | undefined): PreviewChoice | null {
  if (!choice || choice.provider === 'current') return null;
  if (choice.provider !== 'steam' && choice.provider !== 'igdb' && choice.provider !== 'steamgriddb') return null;
  const id = Number(choice.id.split(':')[1]);
  if (!validId(id) || choice.id !== `${choice.provider}:${id}`) return null;
  const path = httpsImage(choice.path);
  if (choice.provider === 'steam') {
    if (choice.appId !== id || id > 0xffffffff) return null;
    return {id:choice.id,label:choice.label,provider:choice.provider,path,appId:id};
  }
  return path ? {id:choice.id,label:choice.label,provider:choice.provider,path} : null;
}
export function comparisonChoices(current: string | null, label: string, candidates: readonly PreviewChoice[], pinned?: PreviewChoice | null): PreviewChoice[] {
  const choices: PreviewChoice[] = current?.trim() ? [{id:'current',label,provider:'current',path:current}] : [];
  const pin = pinPreview(pinned ?? undefined);
  if (pin) choices.push(pin);
  const seen = new Set(choices.map(c => c.id));
  for (const candidate of candidates) {
    if (candidate.provider === 'current' || candidate.id === 'current' || seen.has(candidate.id)) continue;
    choices.push(candidate); seen.add(candidate.id);
  }
  return choices;
}
export function reconcilePreviews(choices: readonly PreviewChoice[], requested?: PreviewSelection): PreviewSelection {
  const ids = new Set(choices.map(c => c.id));
  const left = requested?.left && ids.has(requested.left) ? requested.left : choices[0]?.id ?? null;
  const right = requested?.right && ids.has(requested.right) && requested.right !== left ? requested.right : choices.find(c => c.id !== left)?.id ?? null;
  return {left,right};
}
/** Prefer the pinned image and a new result when entering another provider/page. */
export function pinnedSelection(choices: readonly PreviewChoice[], candidates: readonly PreviewChoice[], pinned: PreviewChoice | null): PreviewSelection | undefined {
  if (!pinned || !choices.some(c => c.id === pinned.id)) return undefined;
  const ids = new Set(choices.map(c => c.id));
  return {left:pinned.id, right:candidates.find(c => c.id !== pinned.id && ids.has(c.id))?.id ?? null};
}
export function choosePreview(choices: readonly PreviewChoice[], selection: PreviewSelection, side: 'left' | 'right', id: string): PreviewSelection {
  const current = reconcilePreviews(choices, selection);
  if (!choices.some(c => c.id === id)) return current;
  const other = side === 'left' ? 'right' : 'left';
  if (current[other] === id) return {left:current.right,right:current.left};
  return {...current,[side]:id};
}
