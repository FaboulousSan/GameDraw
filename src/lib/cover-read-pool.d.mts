export function createCoverReadPool(read: (path: string) => Promise<string>, limit?: number): {
  read(path: string, signal?: AbortSignal): Promise<string>;
  status(): {active: number; queued: number};
};
