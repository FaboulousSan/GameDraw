export type DrawAvailability = "ready" | "busy" | "platform-loading" | "locked" | "empty" | "filtered";
/** UI eligibility only. The draw transaction still rechecks its actual pool. */
export function drawAvailability(state: {platform: boolean; platformLoading: boolean; busy: boolean; locked: boolean; total: number; eligible: number}): DrawAvailability {
  if (state.busy) return "busy";
  if (state.platformLoading) return "platform-loading";
  if (state.locked) return "locked";
  if (!state.platform || state.total <= 0) return "empty";
  if (state.eligible <= 0) return "filtered";
  return "ready";
}
