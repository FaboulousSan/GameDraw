/** Single transfer per application, independent of the lifetime of the Options view. */
export type DownloadRequest = { repository: string; tag: string; assetName: string; digest: string; size: number; channel: "stable" | "beta"; exe: string };
export type DownloadPhase = "idle" | "connecting" | "receiving" | "verifying" | "ready" | "error";
export type DownloadEvent = { requestId: number; received: number; total: number; phase: "receiving" | "verifying" };
export type DownloadState = { phase: DownloadPhase; requestId: number; request: DownloadRequest | null; received: number; total: number; path: string; error: string };
export type DownloadTransport = {
  listen: (handler: (event: DownloadEvent) => void) => Promise<() => void>;
  download: (request: DownloadRequest, requestId: number) => Promise<string>;
};
export const downloadBusy = (state: DownloadState) => ["connecting", "receiving", "verifying"].includes(state.phase);
export const downloadPercent = (state: DownloadState) => state.total > 0 ? Math.min(100, Math.floor(state.received / state.total * 100)) : 0;
export function createDownloadController(transport: DownloadTransport) {
  let state: DownloadState = { phase: "idle", requestId: 0, request: null, received: 0, total: 0, path: "", error: "" };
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
      publish({ phase: "connecting", requestId, request, received: 0, total: request.size, path: "", error: "" });
      let unlisten: (() => void) | undefined;
      try {
        unlisten = await transport.listen(event => {
          if (state.requestId !== requestId || event.requestId !== requestId || !downloadBusy(state)) return;
          if (event.total !== request.size || !Number.isSafeInteger(event.received) || event.received < state.received || event.received > event.total) return;
          if (event.phase !== "receiving" && event.phase !== "verifying") return;
          if (state.phase === "verifying" && event.phase !== "verifying") return;
          if (event.phase === "verifying" && event.received !== event.total) return;
          publish({ ...state, phase: event.phase, received: event.received });
        });
        const path = await transport.download(request, requestId);
        if (!path) throw Error("Chemin du fichier téléchargé absent.");
        publish({ ...state, phase: "ready", received: request.size, path });
        return path;
      } catch (error) {
        publish({ ...state, phase: "error", error: String(error) });
        throw error;
      } finally {
        // Listener cleanup failure must not invalidate an already verified file.
        try { unlisten?.(); } catch { console.error("GameDraw: download listener cleanup failed"); }
      }
    },
  };
}
