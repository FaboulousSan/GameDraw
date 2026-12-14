/** Renderer memory only. Never serialize or log credentials. */
let current = { clientId: "", accessToken: "" };
export function igdbSession() { return { ...current }; }
export function setIgdbSession(clientId: string, accessToken: string) { current = { clientId: clientId.trim(), accessToken: accessToken.trim() }; }
export function clearIgdbSession() { current = { clientId: "", accessToken: "" }; }
