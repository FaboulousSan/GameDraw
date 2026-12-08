// Toute la logique du compte à rebours est en fonctions PURES ici, testables
// sans Tauri ni horloge réelle (paramètre `now` injectable). L'appelant
// (App.svelte) ne fait que lire session.endsAt et appeler ces fonctions à
// intervalle régulier — jamais de durée écoulée gardée en mémoire, toujours
// recalculée depuis la date de fin absolue stockée sur disque.

export type CountdownPhase = "normal" | "attention" | "urgent" | "termine";

/** Temps restant en ms, jamais négatif. `endsAt` null → 0 (pas de session active). */
export function computeRemainingMs(endsAt: string | null, now: number = Date.now()): number {
  if (!endsAt) return 0;
  const deadline = Date.parse(endsAt);
  return Number.isFinite(deadline) ? Math.max(0, deadline - now) : 0;
}

/** Date de fin absolue à stocker, calculée une seule fois au moment du tirage. */
export function computeEndsAt(minutes: number, from: number = Date.now()): string {
  return new Date(from + minutes * 60_000).toISOString();
}

/**
 * Phase du compte à rebours selon le pourcentage de temps restant :
 * - > 50% : normal (couleur accent du thème)
 * - 10-50% : attention (orange)
 * - < 10% : urgent (rouge, pulsation) — cf. plan de migration
 * - 0 ou pas de session : terminé
 */
export function countdownPhase(remainingMs: number, totalMs: number): CountdownPhase {
  if (totalMs <= 0 || remainingMs <= 0) return "termine";
  const pct = remainingMs / totalMs;
  if (pct <= 0.1) return "urgent";
  if (pct <= 0.5) return "attention";
  return "normal";
}

/** Formate en m:ss ou h:mm:ss selon la durée. */
export function formatDuration(ms: number): string {
  const totalSeconds = Math.ceil(ms / 1000);
  const h = Math.floor(totalSeconds / 3600);
  const m = Math.floor((totalSeconds % 3600) / 60);
  const s = totalSeconds % 60;
  const pad = (n: number) => String(n).padStart(2, "0");
  return h > 0 ? `${h}:${pad(m)}:${pad(s)}` : `${m}:${pad(s)}`;
}

/** Presentation only: bound invalid or out-of-range values before painting. */
export function remainingPercent(remainingMs: number, totalMs: number): number {
  if (!Number.isFinite(remainingMs) || !Number.isFinite(totalMs) || totalMs <= 0) return 0;
  return Math.min(100, Math.max(0, remainingMs / totalMs * 100));
}

/** A partially filled final segment stays visible until the deadline. */
export function segmentPercent(percent: number, index: number): number {
  if (!Number.isFinite(percent) || !Number.isInteger(index) || index < 0 || index >= 20) return 0;
  return Math.min(100, Math.max(0, (percent - index * 5) * 20));
}

/** Resolve the actual session, never a game from a different platform.
 * The exact historical draw is a fallback when the library is not open. */
export function sessionGameName(session: import("./types").DrawSession, library: import("./types").GameLibrary | null, history: import("./types").Historique): string {
  if (!session.platformId || !session.gameId) return "";
  const current = library?.platformId === session.platformId
    ? library.jeux.find(game => game.id === session.gameId)?.nom : undefined;
  if (current?.trim()) return current.trim();
  if (!session.drawnAt) return "";
  for (let i = history.entrees.length - 1; i >= 0; i--) {
    const entry = history.entrees[i];
    if (entry.platformId === session.platformId && entry.gameId === session.gameId && entry.drawnAt === session.drawnAt) return entry.nom?.trim() ?? "";
  }
  return "";
}
