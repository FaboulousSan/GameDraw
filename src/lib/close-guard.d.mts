export function createCloseGuard(options: {
  busy(): boolean;
  inspect(): {pending: number; failedSaves: string[]; sealed: boolean; failureRevision?: number};
  sessionActive(): boolean;
  confirm(recovery: boolean, session: boolean): Promise<boolean>;
  finish(quit: boolean, failedSaves: string[], sealed: boolean): Promise<void>;
  blocked(reason: 'busy' | 'error', error?: unknown): void;
}): (quit?: boolean) => Promise<boolean>;
