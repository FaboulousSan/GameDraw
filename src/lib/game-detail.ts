/** View-only helpers. Do not change the stored Game schema or round play time. */
export function parsePlayHours(value: string, badInput = false): { ok: true; value: number | null } | { ok: false } {
  if (badInput) return { ok: false };
  if (!value.trim()) return { ok: true, value: null };
  const hours = Number(value);
  return Number.isFinite(hours) && hours >= 0 ? { ok: true, value: hours } : { ok: false };
}
export function challengeProgress(challenges: readonly { complete: boolean }[]) {
  const total = challenges.length;
  const done = challenges.filter(d => d.complete).length;
  return { total, done, ratio: total ? done / total : 0 };
}
