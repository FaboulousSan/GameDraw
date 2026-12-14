import type { RevealEffectName } from './effects/effects';
export const REVEAL_EN: Readonly<Record<RevealEffectName,string>>;
export const FAMILY_EN: readonly string[];
export function compileStudioSearch(query: string): (...labels: string[]) => boolean;
export function matchesReveal(query: string,...labels: string[]): boolean;
export function adjacentReveal<T extends string>(ids: readonly T[], current: T, direction: -1 | 1): T | null;
export const DRAW_EN: Readonly<Record<import("./animations/animations").AnimationStyleName,string>>;
export const DRAW_FAMILY_EN: readonly string[];
export const REVEAL_GLYPHS: Readonly<Record<RevealEffectName,string>>;

export function studioSaveLabel(status: import("./settings-save").SettingsSaveStatus, langue: string): string;

export const DRAW_GLYPHS: Readonly<Record<import("./animations/animations").AnimationStyleName,string>>;
