/** Read-only snapshot of a ZIP; not a restore authorization or a full schema check. */
export type BackupFieldComparison = {
  comparedGames: number; changedGames: number; unchangedGames: number;
  favorites: number; progress: number; ratings: number; playtime: number;
  coverReferences: number; gameInformation: number;
};
export type BackupComparison = {
  currentLibraries: number; currentGames: number;
  commonLibraries: number; currentOnlyLibraries: number; backupOnlyLibraries: number;
  commonGames: number; currentOnlyGames: number; backupOnlyGames: number;
  fields?: BackupFieldComparison;
};
export type BackupInspection = {
  files: number; directories: number; bytes: number; jsonChecked: number;
  libraries: number; games: number; hasConfig: boolean; hasPlatforms: boolean;
  comparison?: BackupComparison;
};
export function validateBackupInspection(value: unknown): BackupInspection {
  if (!value || typeof value !== 'object') throw new Error('Invalid backup diagnostic');
  const v = value as Record<string, unknown>;
  const fields = ['files','directories','bytes','jsonChecked','libraries','games'] as const;
  const counters = {} as Pick<BackupInspection, typeof fields[number]>;
  for (const field of fields) {
    const n = v[field];
    if (typeof n !== 'number' || !Number.isSafeInteger(n) || n < 0) throw new Error('Invalid backup diagnostic');
    counters[field] = n;
  }
  if (typeof v.hasConfig !== 'boolean' || typeof v.hasPlatforms !== 'boolean' || counters.files === 0 || counters.files + counters.directories > 20000 || counters.bytes > 4 * 1024 ** 3 || counters.jsonChecked > counters.files || counters.libraries + Number(v.hasConfig) + Number(v.hasPlatforms) > counters.jsonChecked || (!counters.libraries && counters.games)) throw new Error('Inconsistent backup diagnostic');
  const result: BackupInspection = {...counters, hasConfig:v.hasConfig, hasPlatforms:v.hasPlatforms};
  if (v.comparison !== undefined) result.comparison = validateBackupComparison(v.comparison, result);
  return result;
}
export function backupInspectionNeedsReview(report: BackupInspection): boolean {
  return !report.hasConfig || !report.hasPlatforms || report.jsonChecked === 0;
}

/** Membership and optional selected-field counters. Legacy reports stay readable. */
export function validateBackupComparison(value: unknown, report: BackupInspection): BackupComparison {
  if (!value || typeof value !== 'object' || Array.isArray(value)) throw new Error('Invalid backup comparison');
  const v = value as Record<string, unknown>;
  const fields = ['currentLibraries','currentGames','commonLibraries','currentOnlyLibraries','backupOnlyLibraries','commonGames','currentOnlyGames','backupOnlyGames'] as const;
  const result = {} as BackupComparison;
  for (const field of fields) {
    const n = v[field];
    if (typeof n !== 'number' || !Number.isSafeInteger(n) || n < 0 || n > 20000) throw new Error('Invalid comparison counter');
    result[field] = n;
  }
  if (report.games > 20000 || report.libraries > 20000 ||
      result.commonLibraries + result.currentOnlyLibraries !== result.currentLibraries ||
      result.commonLibraries + result.backupOnlyLibraries !== report.libraries ||
      result.commonGames + result.currentOnlyGames !== result.currentGames ||
      result.commonGames + result.backupOnlyGames !== report.games ||
      (!result.currentLibraries && result.currentGames) || (!result.commonLibraries && result.commonGames)) throw new Error('Inconsistent comparison');
  if (v.fields !== undefined) result.fields = validateBackupFields(v.fields, result.commonGames);
  return result;
}

export function validateBackupFields(value: unknown, commonGames: number): BackupFieldComparison {
  if (!value || typeof value !== 'object' || Array.isArray(value)) throw new Error('Invalid field comparison');
  const v = value as Record<string, unknown>;
  const categories = ['favorites','progress','ratings','playtime','coverReferences','gameInformation'] as const;
  const fields = ['comparedGames','changedGames','unchangedGames',...categories] as const;
  const result = {} as BackupFieldComparison;
  for (const field of fields) {
    const n = v[field];
    if (typeof n !== 'number' || !Number.isSafeInteger(n) || n < 0 || n > commonGames) throw new Error('Invalid field comparison counter');
    result[field] = n;
  }
  if (result.comparedGames !== commonGames || result.changedGames + result.unchangedGames !== commonGames ||
      categories.some(field => result[field] > result.changedGames) ||
      categories.reduce((total, field) => total + result[field], 0) < result.changedGames) throw new Error('Inconsistent field comparison');
  return result;
}
