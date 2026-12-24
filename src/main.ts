import { mount } from "svelte";
import "./app.css";
import "./lib/cover-finish.css";
import { applyGlassIntensity, readGlassIntensity } from "./lib/cover-glass-intensity";
import { applyGlassHover, readGlassHover, installGlassHover } from "./lib/cover-glass-hover";
import { applyCoverFinish, readCoverFinish } from "./lib/cover-finish";
import "./lib/animations/animations.css";
import App from "./App.svelte";
import { api, installCoverReadVisibility } from "./lib/api";

// Filet de sécurité global : toute erreur JS/promesse non interceptée finit
// dans error.log (même fichier que les erreurs Rust), pas seulement dans la
// console DevTools qu'on n'aura pas sous les yeux une fois l'app packagée.
window.addEventListener("error", (e) => {
  void api.logError(`window.onerror: ${e.message} (${e.filename}:${e.lineno})`).catch(() => {});
});
window.addEventListener("unhandledrejection", (e) => {
  void api.logError(`unhandledrejection: ${String(e.reason)}`).catch(() => {});
});

const target = document.getElementById("app");
if (!target) {
  window.dispatchEvent(new CustomEvent("gamedraw:fatal", { detail: "Conteneur #app absent du document." }));
  throw new Error("GameDraw: #app absent");
}

applyCoverFinish(document.documentElement, readCoverFinish(() => window.localStorage));

applyGlassIntensity(document.documentElement, readGlassIntensity(() => window.localStorage));
applyGlassHover(document.documentElement, readGlassHover(() => window.localStorage));
const disposeGlassHover = installGlassHover(document, window);
const disposeCoverVisibility = installCoverReadVisibility(document);
if (import.meta.hot) import.meta.hot.dispose(() => { disposeGlassHover(); disposeCoverVisibility(); });

let app: ReturnType<typeof mount>;
try {
  app = mount(App, { target });
} catch (error) {
  disposeGlassHover();
  disposeCoverVisibility();
  const message = `Montage Svelte impossible : ${String(error)}`;
  window.dispatchEvent(new CustomEvent("gamedraw:fatal", { detail: message }));
  void api.logError(message).catch(() => {});
  throw error;
}

export default app;
