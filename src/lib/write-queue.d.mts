/** Single renderer persistence queue. No timer, polling or automatic retry.
 * JSON snapshots are captured by callers before enqueue, not at execution.
 * This is not a transaction across files or a cross-process lock. */
export declare class WriteQueue {
    #private;
    get reserved(): boolean;
    get compositeActive(): boolean;
    composite<T>(task: () => Promise<T>): Promise<T>;
    whenIdle<T>(task: () => Promise<T>): Promise<T>;
    whenHandoff(task: () => Promise<{ status: "exitRequested" } | { status: "rejected"; message: string }>): Promise<void>;
    whenClosing<T>(task: () => Promise<T>, approvedFailures?: string[], approvedSealed?: boolean): Promise<T>;
    run<T>(task: () => Promise<T>, saveKey?: string): Promise<T>;
    commitDraw<T>(task: () => Promise<T>): Promise<T>;
    backup<T>(task: () => Promise<T>): Promise<T>;
    importArchive<T, R>(task: () => Promise<{status: "committed"; result: T} | {status: "rejected"; message: string}>, apply: (result: T) => R | Promise<R>): Promise<R>;
    /** Drain existing work, reject new tasks during destructive replacement.
     * On success the old renderer must never write the restored data again. */
    replaceAndSeal<T>(task: () => Promise<T>, keepSealedOnFailure?: boolean | ((error: unknown) => Promise<boolean>)): Promise<T>;
    /** Includes work enqueued while the previous batch is still running. */
    drain(): Promise<void>;
    status(): {
        pending: number;
        failedSaves: string[];
        sealed: boolean;
    };
    closeStatus(): ReturnType<WriteQueue["status"]> & {failureRevision: number};
    /** Diagnostic only: a subsequent operation may enqueue more work. */
    check(): Promise<{
        pending: number;
        failedSaves: string[];
        sealed: boolean;
    }>;
}
/** JSON-compatible Svelte proxies cannot be structuredClone'd reliably.
 * Serialise immediately so queued saves cannot observe later UI mutations. */
export declare function jsonSnapshot<T>(value: T): T;
