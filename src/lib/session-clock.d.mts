export function startSessionClock(options: {
  endsAt: string | null;
  onTick: (remaining: number) => void;
  onFinish: () => void;
  document: Document;
  window: Window;
  now?: () => number;
  schedule?: typeof setTimeout;
  cancel?: typeof clearTimeout;
}): () => void;
