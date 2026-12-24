import type { RecoveryReport } from './recovery-report';
/** Export only numeric aggregate fields from the existing native read-only scan.
 * This is a cover diagnostic, NOT a certification of the entire profile or backup. */
const fields = ['libraries','games','withoutCover','current','relocated','missing','invalid','unresolved','unreferenced','otherFiles','missingLibraries','problemCount'] as const;
export type HealthCounters = Pick<RecoveryReport, typeof fields[number]>;
export type CoverHealthSummary = {version:1;scope:'cover-header-scan';status:'review'|'no-reported-cover-issue'|'empty';counters:HealthCounters};
export function summarizeCoverHealth(report: RecoveryReport): CoverHealthSummary {
  const counters = {} as HealthCounters;
  for(const key of fields){
    const value=report[key];
    if(!Number.isSafeInteger(value)||value<0) throw new Error('Invalid diagnostic counter');
    counters[key]=value;
  }
  const issues=counters.relocated+counters.missing+counters.invalid+counters.unresolved;
  const total=issues+counters.current+counters.withoutCover;
  if(!Number.isSafeInteger(total)||issues!==counters.problemCount||total!==counters.games) throw new Error('Inconsistent diagnostic totals');
  const status=issues||counters.unreferenced||counters.otherFiles||counters.missingLibraries ? 'review' : counters.games===0 ? 'empty' : 'no-reported-cover-issue';
  return {version:1,scope:'cover-header-scan',status,counters};
}
export function trySummarizeCoverHealth(report: RecoveryReport | null): CoverHealthSummary | null {
  if(!report)return null;
  try{return summarizeCoverHealth(report);}catch{return null;}
}
export function serializeCoverHealth(summary: CoverHealthSummary): string {
  // Rebuild using the allowlist even if a caller supplies extra runtime properties.
  const verified=summarizeCoverHealth({...summary.counters,problems:[]});
  return JSON.stringify(verified,null,2);
}
