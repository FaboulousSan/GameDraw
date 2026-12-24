import type { RecoveryProblem } from './recovery-report';
export type CoverIssueFilter = 'all' | RecoveryProblem['status'];
/** Search only the native detail sample, never extrapolate to the whole library. */
export function filterCoverIssues(problems:readonly RecoveryProblem[], status:CoverIssueFilter, query:string):RecoveryProblem[]{
  const needle=query.trim().toLocaleLowerCase();
  return problems.filter(p=>(status==='all'||p.status===status)&&(!needle||p.gameName.toLocaleLowerCase().includes(needle)||p.platform.toLocaleLowerCase().includes(needle)));
}
