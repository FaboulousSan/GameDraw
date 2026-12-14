/** Static material presets, independent from theme palettes and FX budgets. */
export const MATERIALS = [
  { id: "classic", label: "Classic 1.0.8" },
  { id: "liquid", label: "Liquid Glass" },
  { id: "crystal", label: "Crystal 2.0" },
  { id: "satin", label: "Satin 2.0" },
  { id: "titanium", label: "Titanium" },
  { id: "obsidian", label: "Obsidian" },
  { id: "frosted", label: "Frosted" },
  { id: "soft-touch", label: "Soft Touch" },
  { id: "velvet", label: "Velvet" },
  { id: "pearl", label: "Pearl Glass" },
  { id: "ember", label: "Ember" },
] as const;
export type MaterialName = typeof MATERIALS[number]["id"];
export function normalizeMaterial(value: unknown): MaterialName {
  return MATERIALS.find(m => m.id === value)?.id ?? "classic";
}
export function applyMaterial(value: unknown, root: HTMLElement = document.documentElement): void {
  const name = normalizeMaterial(value);
  if (name === "classic") root.removeAttribute("data-gd-material");
  else if (root.getAttribute("data-gd-material") !== name) root.setAttribute("data-gd-material", name);
}

/** Only scopes with material-aware surfaces are exposed. */
export const MATERIAL_ZONES = ["draw", "library", "backlog", "header", "menus", "detail", "achievements", "notifications", "settings", "dialogs", "controls"] as const;
export type MaterialZone = typeof MATERIAL_ZONES[number];
/** Presentation grouping only: the persisted zone identifiers are unchanged. */
export const MATERIAL_ZONE_GROUPS = [
  { id: "play", fr: "Jeux et progression", en: "Games and progress", zones: ["draw", "library", "backlog", "detail", "achievements"] },
  { id: "shell", fr: "Interface et commandes", en: "Interface and controls", zones: ["header", "menus", "controls"] },
  { id: "services", fr: "Options et services", en: "Settings and services", zones: ["settings", "dialogs", "notifications"] },
] as const satisfies readonly { id: string; fr: string; en: string; zones: readonly MaterialZone[] }[];

export type MaterialOverrides = Partial<Record<MaterialZone, MaterialName>>;
export function normalizeMaterialOverrides(value: unknown): MaterialOverrides {
  const result: MaterialOverrides = {};
  if (!value || typeof value !== "object" || Array.isArray(value)) return result;
  for (const zone of MATERIAL_ZONES) {
    if (!Object.hasOwn(value, zone)) continue;
    const candidate = (value as Record<string, unknown>)[zone];
    const match = MATERIALS.find(m => m.id === candidate);
    if (match) result[zone] = match.id;
  }
  return result;
}
export function changeMaterialOverride(value: unknown, zone: MaterialZone, choice: unknown): MaterialOverrides {
  const next = normalizeMaterialOverrides(value);
  if (!MATERIAL_ZONES.includes(zone)) return next;
  if (choice === "inherit") delete next[zone];
  else if (MATERIALS.some(m => m.id === choice)) next[zone] = normalizeMaterial(choice);
  return next;
}
/** Restore only one presentation group to global inheritance. Unknown groups are no-ops. */
export function resetMaterialGroup(value: unknown, groupId: unknown): MaterialOverrides {
  const next = normalizeMaterialOverrides(value);
  const group = MATERIAL_ZONE_GROUPS.find(item => item.id === groupId);
  if (group) for (const zone of group.zones) delete next[zone];
  return next;
}
export function effectiveMaterial(global: unknown, overrides: unknown, zone: MaterialZone): MaterialName {
  return normalizeMaterialOverrides(overrides)[zone] ?? normalizeMaterial(global);
}
export function applyMaterialOverrides(value: unknown, root: HTMLElement = document.documentElement): void {
  const normalized = normalizeMaterialOverrides(value);
  for (const zone of MATERIAL_ZONES) {
    const key = `data-gd-material-${zone}`;
    const current = root.getAttribute(key);
    const next = normalized[zone];
    if (next === undefined) {
      if (current !== null) root.removeAttribute(key);
    } else if (current !== next) root.setAttribute(key, next);
  }
}

/** Optional, global static finish for non-Classic presets. 100 = original
 * highlight/edge/shadow intensity, halo is opt-in. No animation budget change. */
export const MATERIAL_FINISH_DEFAULT = Object.freeze({ gloss: 100, depth: 100, edge: 100, halo: 0 });
export type MaterialFinish = { -readonly [K in keyof typeof MATERIAL_FINISH_DEFAULT]: number };
export const FINISH_KEYS = ["gloss", "depth", "edge", "halo"] as const;
/** Local preview recipes only: no persisted preset identifier or schema change. */
export const MATERIAL_FINISH_PRESETS = [
  { id: "subtle", fr: "Discret", en: "Subtle", finish: { gloss: 30, depth: 40, edge: 45, halo: 0 } },
  { id: "balanced", fr: "Équilibré", en: "Balanced", finish: { gloss: 65, depth: 65, edge: 75, halo: 0 } },
  { id: "luminous", fr: "Lumineux", en: "Luminous", finish: { gloss: 100, depth: 80, edge: 90, halo: 35 } },
] as const satisfies readonly { id: string; fr: string; en: string; finish: MaterialFinish }[];
export function materialFinishEquals(a: MaterialFinish, b: MaterialFinish): boolean {
  return FINISH_KEYS.every(key => a[key] === b[key]);
}
/** Local editor helpers: identical values need no retained draft. */
export function countMaterialFinishChanges(current: MaterialFinish, saved: MaterialFinish): number {
  let count = 0;
  for (const key of FINISH_KEYS) if (current[key] !== saved[key]) count++;
  return count;
}
export function materialFinishDraft(value: MaterialFinish, saved: MaterialFinish): MaterialFinish | null {
  const next = normalizeMaterialFinish(value);
  return materialFinishEquals(next, saved) ? null : next;
}
export function normalizeMaterialFinish(value: unknown): MaterialFinish {
  const result: MaterialFinish = { ...MATERIAL_FINISH_DEFAULT };
  if (!value || typeof value !== "object" || Array.isArray(value)) return result;
  for (const key of FINISH_KEYS) {
    if (!Object.hasOwn(value, key)) continue;
    const n = (value as Record<string, unknown>)[key];
    if (typeof n === "number" && Number.isFinite(n)) result[key] = Math.min(100, Math.max(0, Math.round(n)));
  }
  return result;
}
export function isDefaultMaterialFinish(value: unknown): boolean {
  const finish = normalizeMaterialFinish(value);
  return FINISH_KEYS.every(key => finish[key] === MATERIAL_FINISH_DEFAULT[key]);
}
/** Only bounded numbers enter CSS. Empty means the exact A12 fallback. */
export function materialFinishProperties(value: unknown): Record<string, string> {
  const { gloss, depth, edge, halo } = normalizeMaterialFinish(value);
  const tint = (color: string, percent: number, base = "transparent") => `color-mix(in srgb,${color} ${percent}%,${base})`;
  return {
    "--gd-finish-top": gloss === 100 ? "" : tint("var(--studio-top,var(--card))", gloss, "var(--card)"),
    "--gd-finish-shadow": depth === 100 ? "" : tint("var(--studio-shadow,#0002)", depth),
    "--gd-finish-edge": edge === 100 ? "" : tint("var(--border)", edge),
    "--gd-finish-outline": edge === 100 ? "" : tint("var(--studio-outline,var(--border))", edge),
    "--gd-finish-bottom": edge === 100 ? "" : tint("var(--studio-bottom,var(--card))", edge),
    "--gd-finish-satin-edge": edge === 100 ? "" : tint("var(--text)", 15 * edge / 100),
    "--gd-finish-halo": halo === 0 ? "" : `,0 0 12px ${tint("var(--accent)", halo * 0.18)}`,
  };
}
export function applyMaterialFinish(value: unknown, root: HTMLElement = document.documentElement): void {
  for (const [key, next] of Object.entries(materialFinishProperties(value))) {
    const current = root.style.getPropertyValue(key);
    if (current === next) continue;
    if (next) root.style.setProperty(key, next);
    else root.style.removeProperty(key);
  }
}
/** Explicit initial values isolate the local draft from already applied root settings. */
export function materialFinishPreviewStyle(value: unknown): string {
  return Object.entries(materialFinishProperties(value)).map(([key, next]) => `${key}:${next || "initial"}`).join(";");
}
