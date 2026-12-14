// Moteur de particules générique — chaque effet de révélation n'est qu'une
// "recette" (émission initiale + comportement par frame), pas une
// implémentation séparée à maintenir. Porté depuis la maquette HTML validée.

export interface Particle {
  life: number; // <= 0 signifie mort ; démarrer à une valeur POSITIVE même
  // pour les particules à délai (voir feuxArtifice) — une vie négative au
  // départ empêche la boucle d'appeler update() et bloque la particule
  // pour toujours (bug déjà rencontré et corrigé sur la maquette).
  update(ctx: CanvasRenderingContext2D, elapsedMs: number): void;
}

export interface RunParticlesOptions {
  /** Appelé une fois par frame après la mise à jour de toutes les particules
   * (ex. dessiner une couche persistante comme la neige accumulée). */
  postDraw?: (ctx: CanvasRenderingContext2D, w: number, h: number) => void;
  /** Opt-in only for audited reveal recipes: drawing commands have no state reads. */
  fixedTimeline?: boolean;
  /** Analytical trajectories use elapsed wall time, never catch-up simulation. */
  elapsedTimeline?: boolean;
}

// A single owner per canvas. Bound drawing work independently of display Hz.
const running = new WeakMap<HTMLCanvasElement, () => void>();
export const PARTICLE_FRAME_MS = 1000 / 60;
export const PARTICLE_MAX_PIXELS = 1_000_000;
export const PARTICLE_MAX_LIFETIME_MS = 60_000;

// A02: budgets apply only to the decorative particle renderer. No timer or
// global observer is created by selecting a profile. Classic is the legacy path.
export const FX_PROFILES = ["classic", "eco", "balanced", "premium", "ultra"] as const;
export type FxPerformanceProfile = typeof FX_PROFILES[number];
export interface FxBudget { readonly fps: number; readonly maxPixels: number; readonly maxDpr: number; readonly stopOffscreen: boolean }
const FX_BUDGETS: Readonly<Record<FxPerformanceProfile, FxBudget>> = Object.freeze({
  classic: Object.freeze({ fps: 60, maxPixels: PARTICLE_MAX_PIXELS, maxDpr: 1.5, stopOffscreen: false }),
  eco: Object.freeze({ fps: 30, maxPixels: 250_000, maxDpr: 1, stopOffscreen: true }),
  balanced: Object.freeze({ fps: 45, maxPixels: 500_000, maxDpr: 1.25, stopOffscreen: true }),
  premium: Object.freeze({ fps: 60, maxPixels: 750_000, maxDpr: 1.5, stopOffscreen: true }),
  ultra: Object.freeze({ fps: 60, maxPixels: PARTICLE_MAX_PIXELS, maxDpr: 1.5, stopOffscreen: true }),
});
export function normalizeFxProfile(value: unknown): FxPerformanceProfile {
  return typeof value === "string" && (FX_PROFILES as readonly string[]).includes(value) ? value as FxPerformanceProfile : "classic";
}
export function fxBudget(value: unknown): FxBudget { return FX_BUDGETS[normalizeFxProfile(value)]; }

export function stopParticles(canvas: HTMLCanvasElement): void { running.get(canvas)?.(); }
export function particlesRunning(canvas: HTMLCanvasElement): boolean { return running.has(canvas); }

/** Logical coordinates stay in CSS pixels. Limit backing-store allocation even on HiDPI. */
export function particleSurface(w: number, h: number, dpr: number, profile: unknown = "classic") {
  const width = Math.max(0, Math.round(Number.isFinite(w) ? w : 0));
  const height = Math.max(0, Math.round(Number.isFinite(h) ? h : 0));
  if (!width || !height) return { width, height, pixelWidth: 0, pixelHeight: 0 };
  const budget = fxBudget(profile);
  const scale = Math.min(budget.maxDpr, Math.max(1, Number.isFinite(dpr) ? dpr : 1), Math.sqrt(budget.maxPixels / (width * height)));
  const pixelWidth = Math.max(1, Math.min(budget.maxPixels, Math.floor(width * scale)));
  const pixelHeight = Math.max(1, Math.min(Math.floor(budget.maxPixels / pixelWidth), Math.floor(height * scale)));
  return { width, height, pixelWidth, pixelHeight };
}

/** One recipe update at most per RAF; no catch-up burst after a stall.
 * Fractional slowdown is preserved rather than rounded to skipped frames. */
export function particleFrameInterval(ralenti = 1, profile: unknown = "classic"): number {
  return (1000 / fxBudget(profile).fps) * (Number.isFinite(ralenti) ? Math.min(8, Math.max(1, ralenti)) : 1);
}
// A07: execute legacy recipe state transitions without touching a real Canvas
// on intermediate simulation steps. Only the 42 audited recipes opt in.
// Gradients and drawing operations are deliberately inert; no Proxy, allocation,
// GPU command or style lookup is needed per skipped drawing operation.
const ignoreDraw = () => {};
const silentGradient = Object.freeze({ addColorStop: ignoreDraw });
const simulationContext = {
  save: ignoreDraw, restore: ignoreDraw, translate: ignoreDraw, rotate: ignoreDraw,
  beginPath: ignoreDraw, closePath: ignoreDraw, arc: ignoreDraw, ellipse: ignoreDraw,
  moveTo: ignoreDraw, lineTo: ignoreDraw, quadraticCurveTo: ignoreDraw,
  fill: ignoreDraw, stroke: ignoreDraw, fillRect: ignoreDraw, fillText: ignoreDraw,
  createLinearGradient: () => silentGradient, createRadialGradient: () => silentGradient,
} as unknown as CanvasRenderingContext2D;
export const PARTICLE_MAX_SIM_STEPS = 4;

/** A bounded fixed-step clock. Discard excess debt after a stall instead of
 * issuing an unbounded burst. Recipe time is not the session clock. */
export function particleStepPlan(elapsedMs: number, stepMs: number, completed: number) {
  const target = Math.max(completed, Math.floor((Math.max(0, elapsedMs) + 0.25) / stepMs) + 1);
  return { steps: Math.min(PARTICLE_MAX_SIM_STEPS, target - completed), completed: target };
}

export function runRevealParticles(canvas: HTMLCanvasElement, spawn: (w: number, h: number) => Particle[], opts: RunParticlesOptions = {}, ralenti = 1): Promise<void> {
  return runParticles(canvas, spawn, { ...opts, fixedTimeline: true }, ralenti);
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
  const forced = win?.matchMedia("(forced-colors: active)");
  const blocked = () => doc.hidden || media?.matches || forced?.matches;
  const parent = canvas.parentElement;
  if (!win || !parent || !canvas.isConnected || blocked()) return Promise.resolve();
  const profile = normalizeFxProfile(canvas.dataset?.gdFxProfile);
  const budget = fxBudget(profile);
  const rect = parent.getBoundingClientRect();
  const { width, height, pixelWidth, pixelHeight } = particleSurface(rect.width, rect.height, win.devicePixelRatio, profile);
  if (!width || !height) return Promise.resolve();
  canvas.width = pixelWidth;
  canvas.height = pixelHeight;
  const releaseSurface = () => { canvas.width = 1; canvas.height = 1; };
  let ctx: CanvasRenderingContext2D | null;
  try {
    ctx = canvas.getContext("2d");
    if (!ctx) { releaseSurface(); return Promise.resolve(); }
    ctx.setTransform(pixelWidth / width, 0, 0, pixelHeight / height, 0, 0);
  } catch (error) {
    console.warn("Surface de révélation indisponible", error);
    releaseSurface();
    return Promise.resolve();
  }
  const interval = particleFrameInterval(ralenti, profile);
  const started = win.performance.now();
  const timed = opts.fixedTimeline === true && !opts.elapsedTimeline && (profile === "eco" || profile === "balanced");
  const stepInterval = particleFrameInterval(ralenti, "classic");
  let completedSteps = 0;
  let particles: Particle[];
  try { particles = spawn(width, height); }
  catch (error) { console.warn("Effet de révélation non initialisé", error); releaseSurface(); return Promise.resolve(); }
  if (!particles.length) { releaseSurface(); return Promise.resolve(); }
  return new Promise((resolve) => {
    let raf = 0, finished = false, nextFrame = started;
    let observer: ResizeObserver | undefined;
    let visibilityObserver: IntersectionObserver | undefined;
    function finish() {
      if (finished) return;
      finished = true;
      win!.cancelAnimationFrame(raf);
      observer?.disconnect();
      visibilityObserver?.disconnect();
      doc.removeEventListener("visibilitychange", onVisibility);
      media?.removeEventListener("change", onMotion);
      forced?.removeEventListener("change", onMotion);
      if (running.get(canvas) === finish) {
        running.delete(canvas);
        // Release the backing store, including a leaked save/clip on error.
        releaseSurface();
      }
      resolve();
    }
    function onVisibility() { if (doc.hidden) finish(); }
    function onMotion() { if (blocked()) finish(); }
    function tick(now: number) {
      if (finished) return;
      if (!canvas.isConnected || canvas.parentElement !== parent || blocked() || now - started >= PARTICLE_MAX_LIFETIME_MS) { finish(); return; }
      try {
        if (now + 0.25 >= nextFrame) {
          nextFrame = Math.max(nextFrame + interval, now + 0.25);
          const elapsedMs = Math.max(0, now - started);
          const plan = timed ? particleStepPlan(elapsedMs, stepInterval, completedSteps) : { steps: 1, completed: 0 };
          completedSteps = plan.completed;
          for (let step = 0; step < plan.steps; step++) {
            const drawing = step === plan.steps - 1;
            const context = drawing ? ctx! : simulationContext;
            if (drawing) ctx!.clearRect(0, 0, width, height);
            // Stable in-place compaction: retain drawing order and avoid revisiting dead particles.
            let alive = 0;
            for (let i = 0, count = particles.length; i < count; i++) {
              const p = particles[i];
              if (!(p.life > 0) || !Number.isFinite(p.life)) continue;
              p.update(context, elapsedMs);
              // A recipe may stop or replace its own effect synchronously.
              if (finished) return;
              if (p.life > 0 && Number.isFinite(p.life)) particles[alive++] = p;
            }
            particles.length = alive;
            opts.postDraw?.(context, width, height);
            if (finished) return;
            if (!alive) { finish(); return; }
          }
        }
        raf = win!.requestAnimationFrame(tick);
      } catch (error) { console.warn("Effet de révélation interrompu", error); finish(); }
    }
    running.set(canvas, finish);
    try {
      doc.addEventListener("visibilitychange", onVisibility);
      media?.addEventListener("change", onMotion);
      forced?.addEventListener("change", onMotion);
      // Only while an effect is running; do not stretch particles after resize.
      if (typeof ResizeObserver !== "undefined") {
        observer = new ResizeObserver(() => {
          // A queued notification can survive disconnect or effect replacement.
          if (finished) return;
          const r = parent.getBoundingClientRect();
          if (Math.round(r.width) !== width || Math.round(r.height) !== height) finish();
        });
        observer.observe(parent);
      }
      // Offscreen cancellation for opt-in profiles, not a permanent observer.
      if (budget.stopOffscreen && typeof IntersectionObserver !== "undefined") {
        visibilityObserver = new IntersectionObserver(entries => {
          if (!finished && entries.some(entry => entry.target === parent && !entry.isIntersecting)) finish();
        });
        visibilityObserver.observe(parent);
      }
      tick(started);
    } catch (error) {
      // Partial setup must release the canvas owner, observers and subscriptions.
      console.warn("Initialisation de la révélation interrompue", error);
      finish();
    }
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
  const style = getComputedStyle(document.documentElement);
  return ["--accent", "--success", "--warning", "--danger"].map(name => style.getPropertyValue(name).trim());
}
