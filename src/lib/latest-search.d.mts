export function createLatestSearch<T>(options: {
  scan: (query: string, current: () => boolean) => Promise<T>;
  publish: (result: T | null) => void;
  fail: (error: unknown) => void;
  busy: (active: boolean) => void;
  delay?: number;
  schedule?: typeof setTimeout;
  cancel?: typeof clearTimeout;
}): { submit(query: string): void; dispose(): void };
