export function themeSweep(doc: Document, accent: string, reduced?: boolean): void;

export function themeTileMotion(node: HTMLElement): { destroy(): void };

export function gameCardMotion(node: HTMLElement, enabled?: boolean): { update(enabled: boolean): void; destroy(): void };

export function noticeModeMotion(node: HTMLElement): { destroy(): void };

export function settingsNavMotion(node: HTMLElement): { destroy(): void };

export function drawResultMotion(node: SVGSVGElement, active: boolean): { update(active: boolean): void; destroy(): void };

export function badgeCardMotion(node: HTMLElement): { destroy(): void };
