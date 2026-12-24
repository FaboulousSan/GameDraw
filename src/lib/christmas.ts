/** Local seasonal preferences, independent of the selected theme/material. */
export type ChristmasMode = 'off' | 'auto' | 'on';
export type ChristmasMotion = 'static' | 'brief' | 'continuous';
export type ChristmasSantaMode = 'off' | 'santa' | 'sleigh';
export const GARLAND_PATTERNS = [
  { id: 'alternate', fr: 'Clignotement alterné', en: 'Alternating blink', groups: 2, seconds: 6 },
  { id: 'breathe', fr: 'Respiration', en: 'Breathing', groups: 1, seconds: 7 },
  { id: 'chase', fr: 'Chenillard', en: 'Chasing lights', groups: 4, seconds: 4 },
  { id: 'wave', fr: 'Vague aller-retour', en: 'Back-and-forth wave', groups: 4, seconds: 8 },
  { id: 'twinkle', fr: 'Scintillement doux', en: 'Gentle twinkle', groups: 4, seconds: 7.2 },
  { id: 'mixed', fr: 'Multifonction', en: 'Combination', groups: 4, seconds: 24 },
] as const;
export const GARLAND_PALETTES = [
  { id: 'multicolor', fr: 'Multicolore', en: 'Multicolor', colors: ['#d75b65','#e6b75a','#69bda0','#70b8e3','#e6b75a','#d75b65','#69bda0','#70b8e3'] },
  { id: 'warm', fr: 'Blanc chaud', en: 'Warm white', colors: ['#f5d38b','#ffe6ab','#f5d38b','#ffe6ab','#f5d38b','#ffe6ab','#f5d38b','#ffe6ab'] },
  { id: 'ice', fr: 'Blanc glacé', en: 'Ice white', colors: ['#d7efff','#91c9ef','#d7efff','#91c9ef','#d7efff','#91c9ef','#d7efff','#91c9ef'] },
  { id: 'red-gold', fr: 'Rouge et or', en: 'Red and gold', colors: ['#dc6068','#f4c76d','#dc6068','#f4c76d','#dc6068','#f4c76d','#dc6068','#f4c76d'] },
  { id: 'forest', fr: 'Forêt enchantée', en: 'Enchanted forest', colors: ['#71c6a0','#b3db8e','#f2ca7a','#71c6a0','#b3db8e','#f2ca7a','#71c6a0','#b3db8e'] },
] as const;
export const GARLAND_SPEEDS = [
  { id: 'slow', fr: 'Lente', en: 'Slow', factor: 1.5 },
  { id: 'normal', fr: 'Normale', en: 'Normal', factor: 1 },
  { id: 'lively', fr: 'Dynamique', en: 'Lively', factor: .75 },
] as const;
export const GARLAND_INTENSITIES = [
  { id: 'soft', fr: 'Tamisée', en: 'Dimmed', core: .65, halo: .10 },
  { id: 'medium', fr: 'Équilibrée', en: 'Balanced', core: .85, halo: .17 },
  { id: 'bright', fr: 'Lumineuse', en: 'Bright', core: 1, halo: .23 },
  { id: 'radiant', fr: 'Très lumineuse', en: 'Extra bright', core: 1, halo: .42 },
] as const;
export type GarlandPalette = typeof GARLAND_PALETTES[number]['id'];
export type GarlandSpeed = typeof GARLAND_SPEEDS[number]['id'];
export type GarlandIntensity = typeof GARLAND_INTENSITIES[number]['id'];
export function garlandPalette(value: unknown) { return GARLAND_PALETTES.find(p => p.id === value) ?? GARLAND_PALETTES[0]; }
export function garlandSpeed(value: unknown) { return GARLAND_SPEEDS.find(p => p.id === value) ?? GARLAND_SPEEDS[1]; }
export function garlandIntensity(value: unknown) { return GARLAND_INTENSITIES.find(p => p.id === value) ?? GARLAND_INTENSITIES[2]; }
// Keep legacy presets exact; optional percentage is stored only for custom settings.
const BRIGHTNESS_STOPS = [
  { percent: 0, core: .30, halo: .025 },
  ...GARLAND_INTENSITIES.map((p, i) => ({percent: (i+1)*25, core:p.core, halo:p.halo})),
];
export function garlandBrightness(value: unknown, preset: unknown = 'bright'): number {
  return typeof value === 'number' && Number.isFinite(value)
    ? Math.max(0, Math.min(100, Math.round(value)))
    : (GARLAND_INTENSITIES.findIndex(p => p.id === garlandIntensity(preset).id)+1)*25;
}
export function garlandBrightnessPatch(value: unknown): Pick<ChristmasSettings, 'garlandIntensity' | 'garlandBrightness'> {
  const percent = garlandBrightness(value);
  const preset = GARLAND_INTENSITIES[Math.max(0, Math.min(3, Math.round(percent/25)-1))].id;
  return {garlandIntensity:preset, garlandBrightness:percent === garlandBrightness(undefined,preset) ? undefined : percent};
}
export function garlandOptics(preset: unknown, custom?: unknown) {
  const percent = garlandBrightness(custom, preset);
  const hi = Math.max(1, BRIGHTNESS_STOPS.findIndex(p => p.percent >= percent));
  const a = BRIGHTNESS_STOPS[hi-1], b = BRIGHTNESS_STOPS[hi];
  const t = (percent-a.percent)/(b.percent-a.percent);
  const blend = (x:number,y:number,f:number) => Number((x+(y-x)*f).toFixed(6));
  const shine = Math.max(0,(percent-75)/25);
  return {percent, core:blend(a.core,b.core,t), halo:blend(a.halo,b.halo,t),
    visualHalo:blend(blend(a.halo,b.halo,t), .66, shine), haloScale:blend(1,1.08,shine), animationFloor:blend(.06,.12,shine),
    highlightRx:blend(1.15,1.85,shine), highlightRy:blend(1.8,2.45,shine), highlightOpacity:blend(.8,1,shine)};
}
export function garlandDuration(pattern: unknown, speed: unknown): number {
  return GARLAND_PATTERNS.find(p => p.id === normalizeGarlandPattern(pattern))!.seconds * garlandSpeed(speed).factor;
}
export type GarlandPattern = typeof GARLAND_PATTERNS[number]['id'];
export function normalizeGarlandPattern(value: unknown): GarlandPattern {
  return GARLAND_PATTERNS.find(p => p.id === value)?.id ?? 'alternate';
}
/** Each bulb belongs to exactly one phase; default uses only two animated groups. */
export function garlandPhases(value: unknown, animated = true, speed: unknown = 'normal', bulbCount = 8) {
  const count = Number.isFinite(bulbCount) ? Math.max(4, Math.min(72, Math.floor(bulbCount / 2) * 2)) : 8;
  const pattern = GARLAND_PATTERNS.find(p => p.id === normalizeGarlandPattern(value))!;
  const groups = animated ? pattern.groups : 1;
  return Array.from({ length: groups }, (_, phase) => ({
    phase,
    delay: pattern.id === 'wave' || pattern.id === 'mixed' ? 0 : -phase * garlandDuration(pattern.id, speed) / groups,
    bulbs: Array.from({ length: count }, (_, i) => i).filter(i =>
      (pattern.id === 'chase' || pattern.id === 'wave' || pattern.id === 'mixed' ? Math.floor(i / 2) : i) % groups === phase),
  }));
}
export interface ChristmasSettings { mode: ChristmasMode; motion: ChristmasMotion; snow: boolean; snowContinuous: boolean; snowAccumulation?: boolean; santa: ChristmasSantaMode; santaContinuous: boolean; garland: boolean; garlandAnimated: boolean; garlandPattern: GarlandPattern; garlandPalette: GarlandPalette; garlandSpeed: GarlandSpeed; garlandIntensity: GarlandIntensity; garlandBrightness?: number; tree: boolean; seasonalReveal: boolean; taskbarIcon: boolean; trayIcon: boolean; desktopIcon: boolean }
export function normalizeChristmas(value: unknown): ChristmasSettings {
  const v = value && typeof value === 'object' ? value as Partial<ChristmasSettings> : {};
  return { mode: v.mode === 'off' || v.mode === 'on' ? v.mode : 'auto',
    motion: v.motion === 'static' || v.motion === 'continuous' ? v.motion : 'brief',
    snow: v.snow !== false, snowContinuous: v.snowContinuous !== false,
    ...(v.snowAccumulation === true ? {snowAccumulation:true} : {}),
    santa: v.santa === 'off' || v.santa === 'santa' || v.santa === 'sleigh' ? v.santa : (v.tree !== false || v.garland !== false ? 'sleigh' : 'off'),
    santaContinuous: v.santaContinuous !== false,
    garland: v.garland !== false, garlandAnimated: v.garlandAnimated !== false, garlandPattern: normalizeGarlandPattern(v.garlandPattern), garlandPalette: garlandPalette(v.garlandPalette).id, garlandSpeed: garlandSpeed(v.garlandSpeed).id, garlandIntensity: garlandIntensity(v.garlandIntensity).id,
    ...(typeof v.garlandBrightness === "number" && Number.isFinite(v.garlandBrightness) ? {garlandBrightness:garlandBrightness(v.garlandBrightness)} : {}), tree: v.tree !== false,
    seasonalReveal: v.seasonalReveal === true, taskbarIcon: v.taskbarIcon === true, trayIcon: v.trayIcon === true, desktopIcon: v.desktopIcon === true };
}
/** Reset only recipe fields (including optional custom brightness), not seasonal or animation switches. */
export function garlandRecipeReset(value: unknown): Pick<ChristmasSettings, 'garlandPattern' | 'garlandPalette' | 'garlandSpeed' | 'garlandIntensity' | 'garlandBrightness'> | null {
  const current = normalizeChristmas(value);
  const defaults = normalizeChristmas(undefined);
  const patch = { garlandPattern: defaults.garlandPattern, garlandPalette: defaults.garlandPalette,
    garlandSpeed: defaults.garlandSpeed, garlandIntensity: defaults.garlandIntensity,
    ...(current.garlandBrightness !== undefined ? {garlandBrightness: undefined} : {}) };
  return current.garlandPattern === patch.garlandPattern && current.garlandPalette === patch.garlandPalette &&
    current.garlandSpeed === patch.garlandSpeed && current.garlandIntensity === patch.garlandIntensity && current.garlandBrightness === undefined ? null : patch;
}
export function christmasActive(mode: ChristmasMode, date = new Date()): boolean {
  return mode === 'on' || (mode === 'auto' && date.getMonth() === 11);
}
export function christmasReveal<T extends string>(selected: T, value: unknown, date = new Date()): T | 'noel' {
  const p = normalizeChristmas(value);
  return p.seasonalReveal && christmasActive(p.mode, date) ? 'noel' : selected;
}
export function christmasSnowCount(profile: unknown): number {
  return profile === 'eco' ? 0 : profile === 'ultra' ? 24 : profile === 'premium' ? 18 : 12;
}

export interface ChristmasSnowFlake {
  x: number; size: number; duration: number; delay: number; drift: number;
  sway: number; opacity: number; blur: number; landing: number; scale: number;
  spin: number; crystal: boolean;
}
function snowNoise(index: number, salt = 0): number {
  const i = Number.isSafeInteger(index) && index >= 0 ? index + 1 : 1;
  const value = Math.sin((i * 12.9898) + (salt * 78.233)) * 43758.5453123;
  return value - Math.floor(value);
}
/** Stable deterministic flakes: same particle budget, more natural sizes and trajectories. */
export function christmasSnowFlake(index: number): ChristmasSnowFlake {
  const x = christmasSnowX(index);
  const depth = snowNoise(index, 1);
  const side = snowNoise(index, 2) >= .5 ? 1 : -1;
  const crystal = index % 3 === 0;
  const size = Number((crystal ? 5.6 + depth * 3.4 : 2.3 + depth * 2.8).toFixed(2));
  const duration = Number((6.8 + snowNoise(index, 3) * 5.1 + (1 - depth) * .9).toFixed(2));
  const delay = Number((snowNoise(index, 4) * -8.4).toFixed(2));
  const drift = Number((side * (12 + snowNoise(index, 5) * 24)).toFixed(2));
  const sway = Number(((4 + snowNoise(index, 6) * 10) * side).toFixed(2));
  const opacity = Number((.44 + depth * .42).toFixed(2));
  const blur = Number(((1 - depth) * 1.25).toFixed(2));
  const landing = Number((2 + depth * 8).toFixed(2));
  const scale = Number((.76 + depth * .34).toFixed(2));
  const spin = Number((side * (55 + snowNoise(index, 7) * 95)).toFixed(2));
  return { x, size, duration, delay, drift, sway, opacity, blur, landing, scale, spin, crystal };
}

/** Independent opt-in; the normal icon preference is never overwritten. */
export function christmasIcons(value: unknown, date = new Date()) {
  const p = normalizeChristmas(value);
  const active = christmasActive(p.mode, date);
  return { window: active && p.taskbarIcon, tray: active && p.trayIcon,
    desktop: active && p.desktopIcon, manageDesktop: p.desktopIcon };
}

/** Spread the existing bounded particle budget across the viewport. */
export function christmasSnowX(index: number): number {
  // Base-2 low-discrepancy sequence: every prefix fills gaps instead of
  // repeating near-identical columns every five flakes.
  let n = Number.isSafeInteger(index) && index >= 0 ? index + 1 : 1;
  let fraction = 0, weight = .5;
  while (n > 0) { fraction += (n % 2) * weight; n = Math.floor(n / 2); weight /= 2; }
  return 4 + 92 * fraction;
}

/** Garland-only motion: master static, Eco and hidden always win. */
export function christmasGarlandMotion(settings: ChristmasSettings, profile: unknown, visible: boolean): 'static' | 'continuous' {
  return visible && profile !== 'eco' && settings.mode !== 'off' && settings.garland && settings.garlandAnimated && settings.motion !== 'static' ? 'continuous' : 'static';
}

/** Observe only while ribbon motion is enabled; ignore stale deliveries. */
export function observeChristmasRibbon(node: HTMLElement, enabled: boolean, publish: (visible: boolean) => void) {
  let observer: IntersectionObserver | undefined;
  let running = false, destroyed = false;
  function update(next: boolean) {
    if (destroyed || running === next) return;
    running = next;
    if (observer) { observer.disconnect(); observer = undefined; }
    publish(false);
    if (!next) return;
    if (typeof IntersectionObserver === 'undefined') { publish(true); return; }
    const current = new IntersectionObserver(entries => {
      if (observer === current && entries.length) publish(entries[entries.length - 1].isIntersecting);
    });
    observer = current;
    observer.observe(node);
  }
  publish(false);
  update(enabled);
  return { update, destroy() { if (destroyed) return; update(false); destroyed = true; } };
}

/** The measured SVG width drives geometry; bulbs stay round, not horizontally stretched. */
export function garlandLayout(measured: number) {
  const width = Number.isFinite(measured) && measured > 0 ? Math.min(8192, Math.max(80, measured)) : 320;
  const count = Math.max(4, Math.min(72, Math.round(width / 80) * 2));
  const pitch = width / count;
  const positions = Array.from({length: count}, (_, i) => (i + .5) * pitch);
  const wire = 'M0 5' + Array.from({length: count / 2}, (_, i) =>
    `Q${(2*i+1)*pitch} 37 ${(2*i+2)*pitch} 5`).join('');
  // Keep the halo inside its own pitch, including the minimum 80px layout.
  const haloRx = Math.min(9.1, (pitch / 2 - 1) / 1.38);
  return { width, count, positions, wire, haloRx };
}

/** A single observer while the garland exists. No animation frame loop. */
export function observeGarlandWidth(node: SVGSVGElement, publish: (width: number) => void) {
  let disposed = false, previous = -1;
  const update = (width: number) => {
    if (!disposed && Number.isFinite(width) && width > 0 && width !== previous) {
      previous = width;
      publish(width);
    }
  };
  const measure = () => update(node.getBoundingClientRect().width);
  measure();
  const observer = typeof ResizeObserver === 'undefined' ? undefined : new ResizeObserver(entries => {
    if (!disposed) for (const entry of entries) if (entry.target === node) update(entry.contentRect.width);
  });
  if (observer) observer.observe(node);
  else window.addEventListener('resize', measure, { passive: true });
  return { destroy() {
    if (disposed) return;
    disposed = true;
    observer?.disconnect();
    if (!observer) window.removeEventListener('resize', measure);
  }};
}

/** Independent snowfall duration. Master static and accessibility still win. */
export function christmasSnowMotion(settings: ChristmasSettings, profile: unknown, visible: boolean): ChristmasMotion {
  if (!visible || settings.mode === 'off' || !settings.snow || profile === 'eco' || settings.motion === 'static') return 'static';
  return settings.snowContinuous ? 'continuous' : 'brief';
}

/** Santa's passage is independent of snow, lights and the tree. */
export function christmasSantaMotion(settings: ChristmasSettings, profile: unknown, visible: boolean): ChristmasMotion {
  if (!visible || settings.mode === 'off' || settings.santa === 'off' || profile === 'eco' || settings.motion === 'static') return 'static';
  return settings.santaContinuous ? 'continuous' : 'brief';
}

/** One shared motion policy for the ribbon and viewport snow, without polling. */
export function observeChristmasVisibility(doc: Document, publish: (visible: boolean) => void): () => void {
  const win = doc.defaultView;
  if (!win) { publish(false); return () => {}; }
  const reduced = win.matchMedia('(prefers-reduced-motion: reduce)');
  const forced = win.matchMedia('(forced-colors: active)');
  let disposed = false, previous: boolean | undefined;
  const update = () => {
    if (disposed) return;
    const visible = !doc.hidden && !reduced.matches && !forced.matches;
    if (visible !== previous) { previous = visible; publish(visible); }
  };
  doc.addEventListener('visibilitychange', update);
  reduced.addEventListener('change', update);
  forced.addEventListener('change', update);
  update();
  return () => {
    if (disposed) return;
    disposed = true;
    doc.removeEventListener('visibilitychange', update);
    reduced.removeEventListener('change', update);
    forced.removeEventListener('change', update);
  };
}

/** The optional bank is a bounded decorative layer, never a particle store. */
export function christmasSnowBank(settings: ChristmasSettings, profile: unknown, visible: boolean): 'off' | 'static' | 'settle' {
  if (settings.mode === 'off' || !settings.snow || settings.snowAccumulation !== true) return 'off';
  return christmasSnowMotion(settings,profile,visible) === 'static' ? 'static' : 'settle';
}
/** Local calendar; not tied to December-only icon or revelation policies. */
export function seasonalGreeting(mode: ChristmasMode, date = new Date()): 'christmas' | 'new-year' | null {
  if (mode === 'off' || !Number.isFinite(date.getTime())) return null;
  if (date.getMonth() === 11 && date.getDate() === 25) return 'christmas';
  if (date.getMonth() === 0 && date.getDate() === 1) return 'new-year';
  return null;
}
