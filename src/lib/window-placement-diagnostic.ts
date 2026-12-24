/** Local window diagnostic: no user paths, monitor names or library data. */
export type WindowPlacementDiagnostic = {
  displayCount: number; reachable: boolean; maximized: boolean; minimized: boolean;
  fullscreen: boolean; hasCheckpoint: boolean; pendingCheckpoint: boolean;
};
export type WindowMode = 'normal' | 'maximized' | 'minimized' | 'fullscreen';
export function parseWindowPlacement(value: unknown): WindowPlacementDiagnostic | null {
  if (!value || typeof value !== 'object') return null;
  const v = value as Record<string, unknown>;
  const {displayCount,reachable,maximized,minimized,fullscreen,hasCheckpoint,pendingCheckpoint}=v;
  if (typeof displayCount !== 'number' || !Number.isSafeInteger(displayCount) || displayCount < 0 ||
      typeof reachable !== 'boolean' || typeof maximized !== 'boolean' || typeof minimized !== 'boolean' ||
      typeof fullscreen !== 'boolean' || typeof hasCheckpoint !== 'boolean' || typeof pendingCheckpoint !== 'boolean') return null;
  return {displayCount,reachable,maximized,minimized,fullscreen,hasCheckpoint,pendingCheckpoint};
}
export function windowMode(d: WindowPlacementDiagnostic): WindowMode {
  return d.minimized ? 'minimized' : d.fullscreen ? 'fullscreen' : d.maximized ? 'maximized' : 'normal';
}
export function canRecenter(d: WindowPlacementDiagnostic | null): boolean {
  return d !== null && d.displayCount > 0 && !d.minimized && !d.fullscreen;
}
export function checkpointState(d: WindowPlacementDiagnostic): 'pending' | 'saved' | 'none' {
  return d.pendingCheckpoint ? 'pending' : d.hasCheckpoint ? 'saved' : 'none';
}
