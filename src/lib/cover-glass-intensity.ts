/** Local decorative preference, independent of bitmap and native data. */
export const GLASS_INTENSITY_KEY = 'gamedraw.cover-glass-intensity.v1';
export type GlassIntensity = 'subtle' | 'balanced' | 'crystal';
export function normalizeGlassIntensity(value: unknown): GlassIntensity {
  return value === 'subtle' || value === 'crystal' ? value : 'balanced';
}
export function readGlassIntensity(getStorage: () => Pick<Storage,'getItem'>): GlassIntensity {
  try { return normalizeGlassIntensity(getStorage().getItem(GLASS_INTENSITY_KEY)); } catch { return 'balanced'; }
}
export function applyGlassIntensity(root: HTMLElement, value: unknown): GlassIntensity {
  const intensity = normalizeGlassIntensity(value);
  root.dataset.gdCoverGlassIntensity = intensity;
  return intensity;
}
export function saveGlassIntensity(root: HTMLElement, getStorage: () => Pick<Storage,'setItem'>, value: unknown): {intensity:GlassIntensity;persisted:boolean} {
  const intensity = applyGlassIntensity(root,value);
  try { getStorage().setItem(GLASS_INTENSITY_KEY,intensity); return {intensity,persisted:true}; }
  catch { return {intensity,persisted:false}; }
}
