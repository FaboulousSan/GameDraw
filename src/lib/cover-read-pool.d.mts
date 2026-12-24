export interface CoverReadDiagnostics {
  requests: number; shared: number; cancelled: number;
  dispatched: number; succeeded: number; failed: number; abandoned: number;
  queueWaitMs: number; readMs: number;
  active: number; queued: number; paused: boolean;
}
export function createCoverReadPool(read: (path: string) => Promise<string>, limit?: number): {
  read(path: string, signal?: AbortSignal): Promise<string>;
  setPaused(value: boolean): void;
  status(): {active: number; queued: number};
  diagnostics(): CoverReadDiagnostics;
};
export function bindCoverReadVisibility(pool: Pick<ReturnType<typeof createCoverReadPool>, "setPaused">, doc: Pick<Document, "hidden" | "addEventListener" | "removeEventListener">): () => void;
