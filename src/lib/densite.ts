import type { Densite } from "./types";

// La densité règle les espacements, jamais la largeur du viewport.
const ECHELLES: Record<Densite, number> = {
  compact: 0.75,
  normal: 1,
  confortable: 1.25,
  spacieux: 1.5,
};

const BASES = { 1: 4, 2: 8, 3: 16, 4: 24, 5: 36 } as const;

export function applyDensite(densite: Densite): void {
  const echelle = ECHELLES[densite] ?? 1;
  const root = document.documentElement.style;
  for (const [n, base] of Object.entries(BASES)) {
    root.setProperty(`--space-${n}`, `${Math.round(base * echelle)}px`);
  }
  root.removeProperty("--main-max-width");
}
