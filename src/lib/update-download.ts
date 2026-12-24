/** Single transfer per application, independent of the lifetime of the Options view. */
export type DownloadRequest = { repository: string; tag: string; assetName: string; digest: string; size: number; channel: "stable" | "beta"; exe: string };
export type DownloadPhase = "idle" | "connecting" | "receiving" | "verifying" | "ready" | "error";
export type DownloadActivePhase = "connecting" | "receiving" | "verifying";
export type DownloadStep = "pending" | "current" | "complete" | "failed";
export type DownloadEvent = { requestId: number; received: number; total: number; phase: "receiving" | "verifying" };
export type DownloadState = { phase: DownloadPhase; requestId: number; request: DownloadRequest | null; received: number; total: number; path: string; error: string; failedAt: DownloadActivePhase | null };
export type DownloadTransport = {
  listen: (handler: (event: DownloadEvent) => void) => Promise<() => void>;
  download: (request: DownloadRequest, requestId: number) => Promise<string>;
};
export const downloadBusy = (state: DownloadState) => ["connecting", "receiving", "verifying"].includes(state.phase);
export const downloadPercent = (state: DownloadState) => state.total > 0 ? Math.min(100, Math.floor(state.received / state.total * 100)) : 0;
/** Presentation only: 100% of bytes is not a successful verification. */
export function downloadStages(state: DownloadState): [DownloadStep, DownloadStep, DownloadStep] {
  if (state.phase === "ready") return ["complete", "complete", "complete"];
  if (state.phase === "verifying") return ["complete", "current", "pending"];
  if (state.phase === "error") return state.failedAt === "verifying" ? ["complete", "failed", "pending"] : ["failed", "pending", "pending"];
  if (state.phase === "connecting" || state.phase === "receiving") return ["current", "pending", "pending"];
  return ["pending", "pending", "pending"];
}
/** A completed transfer is a historical receipt, not a permanent guarantee of bytes on disk. */
export function readyDownloadIdentity(state: DownloadState | null): string {
  const r = state?.request;
  if (!state || state.phase !== "ready" || !r || !state.path.trim() ||
      !Number.isSafeInteger(state.requestId) || state.requestId <= 0 ||
      !Number.isSafeInteger(r.size) || r.size <= 0 || r.size > 600 * 1024 * 1024 ||
      state.received !== r.size || state.total !== r.size || !/^sha256:[a-f0-9]{64}$/i.test(r.digest)) return "";
  return JSON.stringify([state.requestId, state.path, r.repository, r.tag, r.assetName, r.digest, r.size, r.channel, r.exe]);
}
/** Recheck before Explorer opens. A superseded transfer or closed view cannot reveal a stale path. */
export async function inspectReadyDownload(
  snapshot: DownloadState,
  current: () => DownloadState | null,
  matches: (path: string, digest: string, size: number) => Promise<boolean>,
  reveal: (path: string) => Promise<void>,
): Promise<"shown" | "invalid" | "stale"> {
  const key = readyDownloadIdentity(snapshot);
  if (!key || readyDownloadIdentity(current()) !== key || !snapshot.request) return "stale";
  const path = snapshot.path;
  const { digest, size } = snapshot.request;
  const valid = await matches(path, digest, size);
  if (readyDownloadIdentity(current()) !== key) return "stale";
  if (!valid) return "invalid";
  await reveal(path);
  return readyDownloadIdentity(current()) === key ? "shown" : "stale";
}
export function createDownloadController(transport: DownloadTransport) {
  let state: DownloadState = { phase: "idle", requestId: 0, request: null, received: 0, total: 0, path: "", error: "", failedAt: null };
  const subscribers = new Set<(value: DownloadState) => void>();
  function notify(subscriber: (value: DownloadState) => void, value: DownloadState) {
    // A view/notification observer is not part of the transfer transaction.
    try { subscriber({ ...value }); } catch { console.error("GameDraw: download observer failed"); }
  }
  function publish(value: DownloadState) {
    state = value;
    for (const subscriber of [...subscribers]) {
      // A subscriber may synchronously start another transfer on ready/error.
      // Its newer publication supersedes this one for remaining observers.
      if (state !== value) break;
      if (subscribers.has(subscriber)) notify(subscriber, value);
    }
  }
  return {
    subscribe(subscriber: (value: DownloadState) => void) {
      subscribers.add(subscriber); notify(subscriber, state); return () => { subscribers.delete(subscriber); };
    },
    async start(input: DownloadRequest): Promise<string> {
      if (downloadBusy(state)) throw Error("Un téléchargement GameDraw est déjà en cours.");
      if (!Number.isSafeInteger(input.size) || input.size <= 0 || !/^sha256:[a-f0-9]{64}$/i.test(input.digest)) throw Error("Taille ou empreinte du livrable invalide.");
      const request = Object.freeze({ ...input });
      const requestId = state.requestId + 1;
      publish({ phase: "connecting", requestId, request, received: 0, total: request.size, path: "", error: "", failedAt: null });
      let unlisten: (() => void) | undefined;
      try {
        unlisten = await transport.listen(event => {
          if (state.requestId !== requestId || event.requestId !== requestId || !downloadBusy(state)) return;
          if (event.total !== request.size || !Number.isSafeInteger(event.received) || event.received < state.received || event.received > event.total) return;
          if (event.phase !== "receiving" && event.phase !== "verifying") return;
          if (state.phase === "verifying" && event.phase !== "verifying") return;
          if (event.phase === "verifying" && event.received !== event.total) return;
          // Duplicate progress events do not change the transfer or the view.
          if (state.phase === event.phase && state.received === event.received) return;
          publish({ ...state, phase: event.phase, received: event.received });
        });
        const path = await transport.download(request, requestId);
        if (typeof path !== "string" || !path.trim()) throw Error("Chemin du fichier téléchargé absent.");
        publish({ ...state, phase: "ready", received: request.size, path });
        return path;
      } catch (error) {
        const failedAt = state.phase === "receiving" || state.phase === "verifying" ? state.phase : "connecting";
        publish({ ...state, phase: "error", error: String(error), failedAt });
        throw error;
      } finally {
        // Listener cleanup failure must not invalidate an already verified file.
        try { unlisten?.(); } catch { console.error("GameDraw: download listener cleanup failed"); }
      }
    },
  };
}
