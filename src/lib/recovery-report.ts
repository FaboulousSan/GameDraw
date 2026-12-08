export type RecoveryProblem = { platform: string; gameId: string; gameName: string; status: "relocated" | "missing" | "invalid" | "unresolved"; candidate: string | null };
export type RecoveryReport = {
  libraries: number; games: number; withoutCover: number; current: number;
  relocated: number; missing: number; invalid: number; unresolved: number;
  unreferenced: number; otherFiles: number; missingLibraries: number;
  problemCount: number; problems: RecoveryProblem[];
};
