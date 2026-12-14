import type { DrawSession, Game, GameLibrary } from "./types";

/** Resolve ephemeral multi-draw IDs against the current library, in draw order.
 * No snapshot of game metadata, no persistence, and no work for a single draw. */
export function resolveDrawAlternatives(library: GameLibrary | null, session: DrawSession, drawnIds: readonly string[]): { game: Game; position: number }[] {
  if (!library || drawnIds.length < 2 || library.platformId !== session.platformId || !session.gameId || drawnIds[0] !== session.gameId) return [];
  const wanted = new Set(drawnIds);
  const matches = new Map<string, Game>();
  for (const game of library.jeux) {
    if (wanted.has(game.id) && !matches.has(game.id)) {
      matches.set(game.id, game);
      if (matches.size === wanted.size) break;
    }
  }
  if (!matches.has(session.gameId)) return [];
  matches.delete(session.gameId);
  const alternatives: { game: Game; position: number }[] = [];
  for (let i = 1; i < drawnIds.length; i++) {
    const game = matches.get(drawnIds[i]);
    if (game) {
      alternatives.push({ game, position: i + 1 });
      matches.delete(game.id);
    }
  }
  return alternatives;
}
