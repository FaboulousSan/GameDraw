export type SettingsSaveStatus = "idle" | "saving" | "saved" | "error";
/** Track only the latest requested settings write, never replay a stale snapshot. */
export function createSettingsSaveTracker<T>(persist: (value: T) => void | Promise<void>, report: (status: SettingsSaveStatus) => void) {
  let revision = 0;
  let disposed = false;
  return {
    async save(value: T): Promise<void> {
      if (disposed) return;
      const current = ++revision;
      report("saving");
      try {
        await persist(value);
        if (!disposed && current === revision) report("saved");
      } catch (error) {
        if (!disposed && current === revision) report("error");
        throw error;
      }
    },
    dispose() { disposed = true; revision++; },
  };
}
