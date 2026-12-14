export function createManualDrawGate(): {
  promise: Promise<boolean>;
  stop(): boolean;
  dispose(): boolean;
};
