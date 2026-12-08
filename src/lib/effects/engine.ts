// Moteur de particules générique — chaque effet de révélation n'est qu'une
// "recette" (émission initiale + comportement par frame), pas une
// implémentation séparée à maintenir. Porté depuis la maquette HTML validée.

export interface Particle {
  life: number; // <= 0 signifie mort ; démarrer à une valeur POSITIVE même
  // pour les particules à délai (voir feuxArtifice) — une vie négative au
  // départ empêche la boucle d'appeler update() et bloque la particule
  // pour toujours (bug déjà rencontré et corrigé sur la maquette).
  update(ctx: CanvasRenderingContext2D): void;
}

export interface RunParticlesOptions {
  /** Appelé une fois par frame après la mise à jour de toutes les particules
   * (ex. dessiner une couche persistante comme la neige accumulée). */
  postDraw?: (ctx: CanvasRenderingContext2D, w: number, h: number) => void;
}

// A single owner per canvas. Bound drawing work independently of display Hz.
const running = new WeakMap<HTMLCanvasElement, () => void>();
export const PARTICLE_FRAME_MS = 1000 / 60;
export const PARTICLE_MAX_PIXELS = 1_000_000;
export const PARTICLE_MAX_LIFETIME_MS = 60_000;
export function stopParticles(canvas: HTMLCanvasElement): void { running.get(canvas)?.(); }
export function particlesRunning(canvas: HTMLCanvasElement): boolean { return running.has(canvas); }

/** Logical coordinates stay in CSS pixels. Limit backing-store allocation even on HiDPI. */
export function particleSurface(w: number, h: number, dpr: number) {
  const width = Math.max(0, Math.round(Number.isFinite(w) ? w : 0));
  const height = Math.max(0, Math.round(Number.isFinite(h) ? h : 0));
  if (!width || !height) return { width, height, pixelWidth: 0, pixelHeight: 0 };
  const scale = Math.min(1.5, Math.max(1, Number.isFinite(dpr) ? dpr : 1), Math.sqrt(PARTICLE_MAX_PIXELS / (width * height)));
  const pixelWidth = Math.max(1, Math.min(PARTICLE_MAX_PIXELS, Math.floor(width * scale)));
  const pixelHeight = Math.max(1, Math.min(Math.floor(PARTICLE_MAX_PIXELS / pixelWidth), Math.floor(height * scale)));
  return { width, height, pixelWidth, pixelHeight };
}

/** One recipe update at most per RAF; no catch-up burst after a stall.
 * Fractional slowdown is preserved rather than rounded to skipped frames. */
export function particleFrameInterval(ralenti = 1): number {
  return PARTICLE_FRAME_MS * (Number.isFinite(ralenti) ? Math.min(8, Math.max(1, ralenti)) : 1);
}
export function runParticles(
  canvas: HTMLCanvasElement,
  spawn: (w: number, h: number) => Particle[],
  opts: RunParticlesOptions = {},
  ralenti = 1
): Promise<void> {
  stopParticles(canvas);
  const doc = canvas.ownerDocument, win = doc.defaultView;
  const media = win?.matchMedia("(prefers-reduced-motion: reduce)");
  const parent = canvas.parentElement;
  if (!win || !parent || !canvas.isConnected || doc.hidden || media?.matches) return Promise.resolve();
  const rect = parent.getBoundingClientRect();
  const { width, height, pixelWidth, pixelHeight } = particleSurface(rect.width, rect.height, win.devicePixelRatio);
  if (!width || !height) return Promise.resolve();
  canvas.width = pixelWidth;
  canvas.height = pixelHeight;
  const ctx = canvas.getContext("2d");
  if (!ctx) return Promise.resolve();
  ctx.setTransform(pixelWidth / width, 0, 0, pixelHeight / height, 0, 0);
  const interval = particleFrameInterval(ralenti);
  const started = win.performance.now();
  let particles: Particle[];
  try { particles = spawn(width, height); }
  catch (error) { console.warn("Effet de révélation non initialisé", error); return Promise.resolve(); }
  if (!particles.length) return Promise.resolve();
  return new Promise((resolve) => {
    let raf = 0, finished = false, nextFrame = started;
    let observer: ResizeObserver | undefined;
    function finish() {
      if (finished) return;
      finished = true;
      win!.cancelAnimationFrame(raf);
      observer?.disconnect();
      doc.removeEventListener("visibilitychange", onVisibility);
      media?.removeEventListener("change", onMotion);
      if (running.get(canvas) === finish) {
        running.delete(canvas);
        // Reset context as well as pixels, including a leaked save/clip on error.
        canvas.width = canvas.width;
      }
      resolve();
    }
    function onVisibility() { if (doc.hidden) finish(); }
    function onMotion() { if (media?.matches) finish(); }
    function tick(now: number) {
      if (finished) return;
      if (!canvas.isConnected || canvas.parentElement !== parent || doc.hidden || media?.matches || now - started >= PARTICLE_MAX_LIFETIME_MS) { finish(); return; }
      try {
        if (now + 0.25 >= nextFrame) {
          nextFrame = Math.max(nextFrame + interval, now + 0.25);
          ctx!.clearRect(0, 0, width, height);
          let alive = false;
          for (const p of particles) {
            if (!(p.life > 0) || !Number.isFinite(p.life)) continue;
            p.update(ctx!);
            if (p.life > 0 && Number.isFinite(p.life)) alive = true;
          }
          opts.postDraw?.(ctx!, width, height);
          if (!alive) { finish(); return; }
        }
        raf = win!.requestAnimationFrame(tick);
      } catch (error) { console.warn("Effet de révélation interrompu", error); finish(); }
    }
    running.set(canvas, finish);
    doc.addEventListener("visibilitychange", onVisibility);
    media?.addEventListener("change", onMotion);
    // Only while an effect is running; do not stretch particles after resize.
    if (typeof ResizeObserver !== "undefined") {
      observer = new ResizeObserver(() => {
        const r = parent.getBoundingClientRect();
        if (Math.round(r.width) !== width || Math.round(r.height) !== height) finish();
      });
      observer.observe(parent);
    }
    tick(started);
  });
}

export function cssVar(name: string): string {
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim();
}

// Durée "de référence" à laquelle chaque recette a été réglée au jugé
// (valeur par défaut de revealDurationMs) — un ralenti de 1 (comportement
// naturel, inchangé) en dessous ou à cette valeur ; au-dessus, on étire
// proportionnellement jusqu’à 8× ; le plafond de sécurité reste 60 s.
const DUREE_REFERENCE_MS = 1200;
export function ralentiDepuisDuree(dureeMs?: number): number {
  if (!Number.isFinite(dureeMs) || !dureeMs || dureeMs <= DUREE_REFERENCE_MS) return 1;
  return Math.min(8, dureeMs / DUREE_REFERENCE_MS);
}
export function accentColor(): string {
  return cssVar("--accent");
}
/** Palette dérivée du thème actif (accent/success/warning/danger) — utilisée
 * par les effets multicolores (confettis, feux d'artifice, encre). */
export function themePalette(): string[] {
  return [cssVar("--accent"), cssVar("--success"), cssVar("--warning"), cssVar("--danger")];
}
