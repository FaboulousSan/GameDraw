/** Single renderer persistence queue. No timer, polling or automatic retry.
 * JSON snapshots are captured by callers before enqueue, not at execution.
 * This is not a transaction across files or a cross-process lock. */
export class WriteQueue {
  #tail = Promise.resolve();
  #pending = 0;
  #sealed = false;
  // Last failed attempt per key, ordered by submission (not completion).
  #failures = new Map();
  #attempt = 0;
  #failureRevision = 0;
  #reserved = false;
  #composite = false;

  get reserved() { return this.#reserved; }
  get compositeActive() { return this.#composite; }

  /** Hold a renderer-wide reservation over the gaps between native commands.
   * Do not enqueue this task itself: its internal saves must use run(). */
  async composite(task) {
    if (this.#sealed || this.#reserved || this.#composite)
      throw new Error("Another data operation is active; retry after completion.");
    this.#composite = true;
    try { return await task(); } finally { this.#composite = false; }
  }

  /** Temporary exclusive handoff; no polling, no change to restore sealing. */
  async whenIdle(task) {
    if (this.#sealed || this.#reserved || this.#composite || this.#pending || this.#failures.size)
      throw new Error("Persistence not idle or a save failed; retry after saving.");
    this.#reserved = true;
    try { return await task(); } finally { this.#reserved = false; }
  }

  /** Real portable exit: only a structured native rejection can reopen
   * the old renderer. A transport rejection can race a late native dispatch. */
  async whenHandoff(task) {
    return this.whenIdle(async () => {
      this.#sealed = true;
      const outcome = await task(); // transport errors always stay sealed
      if (outcome?.status === "rejected" && typeof outcome.message === "string") {
        this.#sealed = false;
        throw new Error(outcome.message);
      }
      if (outcome?.status !== "exitRequested") throw new Error("Unconfirmed handoff; restart GameDraw.");
    });
  }

  /** Close only, never use for installation. Recovery exit requires explicit
   * approval of the observed failures/sealed state; new work is rejected. */
  async whenClosing(task, approvedFailures = [], approvedSealed = false) {
    if (this.#reserved || this.#composite || this.#pending ||
        (this.#sealed && !approvedSealed) ||
        [...this.#failures.keys()].some(key => !approvedFailures.includes(key)))
      throw new Error("Persistence changed or is busy; retry closing.");
    this.#reserved = true;
    try { return await task(); } finally { this.#reserved = false; }
  }

  #recordFailure(key, attempt) {
    if (!key || (this.#failures.get(key) ?? 0) > attempt) return;
    this.#failures.set(key, attempt);
    this.#failureRevision++;
  }

  run(task, saveKey) {
    const attempt = saveKey ? ++this.#attempt : 0;
    if (this.#reserved) {
      this.#recordFailure(saveKey, attempt);
      return Promise.reject(new Error("Persistence reserved for update."));
    }
    if (this.#sealed) {
      this.#recordFailure(saveKey, attempt);
      return Promise.reject(new Error("Persistence paused: restart GameDraw after restore/reset."));
    }
    this.#pending++;
    const result = this.#tail.then(task);
    this.#tail = result.then(
      () => {
        // An older queued success cannot certify a newer rejected snapshot.
        if (saveKey && (this.#failures.get(saveKey) ?? 0) <= attempt) this.#failures.delete(saveKey);
        this.#pending--;
      },
      () => { this.#recordFailure(saveKey, attempt); this.#pending--; },
    );
    return result;
  }

  /** A draw writes three native files. A lost IPC response can mean a
   * committed draw, so never allow stale renderer snapshots after dispatch. */
  async commitDraw(task) {
    if (this.#sealed || this.#reserved || this.#composite)
      throw new Error("Persistence paused or another data operation is active.");
    const result = this.run(async () => {
      if (this.#failures.size) throw new Error("Tirage refusé : données non synchronisées / Draw refused: unsaved data.");
      this.#sealed = true;
      try {
        const value = await task();
        this.#sealed = false;
        return value;
      } catch (error) {
        throw new Error(`Tirage non confirmé : redémarre GameDraw / Draw unconfirmed: restart GameDraw. ${String(error)}`, { cause: error });
      }
    });
    this.#reserved = true;
    try { return await result; } finally { this.#reserved = false; }
  }

  /** Export after queued saves settle; later saves wait behind the export.
   * Never certify a snapshot if an earlier save failed or a composite is active. */
  backup(task) {
    if (this.#composite) return Promise.reject(new Error("Une opération de données est en cours / Data operation in progress."));
    return this.run(() => {
      if (this.#failures.size || this.#composite)
        throw new Error("Sauvegarde refusée : données non synchronisées / Backup refused: unsaved data.");
      return task();
    });
  }

  /** Single native ZIP commit. Reserve the queue before dispatch so no old
   * renderer snapshots can queue behind it. Only explicit rejection reopens
   * after dispatch failure; apply the committed state while still reserved. */
  async importArchive(task, apply) {
    if (!this.#composite || this.#reserved || this.#sealed) throw new Error("Import reservation required.");
    const result = this.run(async () => {
      if (!this.#composite || this.#failures.size)
        throw new Error("Import refusé : données non synchronisées / Import refused: unsaved data.");
      this.#sealed = true;
      const outcome = await task();
      if (outcome?.status === "rejected" && typeof outcome.message === "string") {
        this.#sealed = false;
        throw new Error(outcome.message);
      }
      if (outcome?.status !== "committed" || !outcome.result) throw new Error("Import non confirmé : redémarre GameDraw.");
      const value = await apply(outcome.result);
      this.#sealed = false;
      return value;
    });
    this.#reserved = true;
    try { return await result; } finally { this.#reserved = false; }
  }

  /** Existing work drains first. On success old renderer stays sealed until restart. */
  replaceAndSeal(task, keepSealedOnFailure = false) {
    if (this.#sealed || this.#reserved || this.#composite) return Promise.reject(new Error("Persistence already paused or a composite operation is active."));
    const result = this.run(async () => {
      try { return await task(); }
      catch (error) {
        // A transport failure can arrive after the native commit. Only reopen
        // after explicit proof that recovery is unnecessary; probe failure is sealed.
        // Keep the probe in the queue so drain/close see the entire operation.
        let keep = true;
        try {
          keep = typeof keepSealedOnFailure === 'function'
            ? (await keepSealedOnFailure(error)) !== false : keepSealedOnFailure;
        } catch { /* fail closed */ }
        if (!keep) this.#sealed = false;
        throw error;
      }
    });
    this.#sealed = true;
    return result;
  }

  /** Includes work enqueued while the previous batch is still running. */
  async drain() {
    let observed;
    do { observed = this.#tail; await observed; } while (observed !== this.#tail);
  }

  status() { return { pending: this.#pending + Number(this.#composite), failedSaves: [...this.#failures.keys()], sealed: this.#sealed }; }

  /** In-memory revision for close consent; no persisted data or identifiers added. */
  closeStatus() { return { ...this.status(), failureRevision: this.#failureRevision }; }

  /** Diagnostic only: a subsequent operation may enqueue more work. */
  async check() { await this.drain(); return this.status(); }
}

/** JSON-compatible Svelte proxies cannot be structuredClone'd reliably.
 * Serialise immediately so queued saves cannot observe later UI mutations. */
export function jsonSnapshot(value) { return JSON.parse(JSON.stringify(value)); }
