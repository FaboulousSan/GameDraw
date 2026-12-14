<script lang="ts">
  import { langueApp, tr } from "./i18n";
  import { motionDuration } from "./ui-motion";
  import { PartyPopper, Trophy, TriangleAlert, X, Bell } from "@lucide/svelte";
  import { fly } from "svelte/transition";
  import type { ToastPause } from "./toast-lifetime";

  let {
    message,
    type = "session",
    onClose,
    onPause = () => {},
  }: {
    message: string;
    type?: "session" | "succes" | "warning" | "test";
    onClose: () => void;
    onPause?: (reason: ToastPause, paused: boolean) => void;
  } = $props();
</script>

<div class="toast" class:succes={type === "succes"} class:warning={type === "warning"} transition:fly={{ y: 10, duration: motionDuration(220) }} role="status" aria-live={type === "warning" ? "assertive" : "polite"} aria-atomic="true"
  onpointerenter={(event) => { if (event.pointerType === "mouse") onPause("pointer", true); }} onpointerleave={(event) => { if (event.pointerType === "mouse") onPause("pointer", false); }}
  onpointercancel={(event) => { if (event.pointerType === "mouse") onPause("pointer", false); }}
  onfocusin={() => onPause("focus", true)} onfocusout={(event) => {
    if (!(event.relatedTarget instanceof Node) || !event.currentTarget.contains(event.relatedTarget)) onPause("focus", false);
  }}>
  {#if type === "succes"}
    <span class="toast-icon"><Trophy size={20} strokeWidth={2.2} /></span>
  {:else if type === "warning"}
    <span class="toast-icon"><TriangleAlert size={20} strokeWidth={2.2} /></span>
  {:else if type === "test"}
    <span class="toast-icon"><Bell size={20} strokeWidth={2.2} /></span>
  {:else}
    <span class="toast-icon"><PartyPopper size={20} strokeWidth={2.2} /></span>
  {/if}
  <div class="toast-copy">
    <span class="toast-kicker">GameDraw <span aria-hidden="true">·</span> {type === "succes" ? tr($langueApp,"Succès","Achievement") : type === "warning" ? tr($langueApp,"Attention","Notice") : type === "test" ? tr($langueApp,"Aperçu intégré","In-app preview") : tr($langueApp,"Session","Session")}</span>
    <p class="msg">{message}</p>
  </div>
  <button class="close" onclick={onClose} aria-label={tr($langueApp,"Fermer","Close")}>
    <X size={16} strokeWidth={2.2} />
  </button>
</div>

<style>
  .toast {
    position: fixed;
    right: var(--space-4);
    bottom: var(--space-4);
    z-index: 60;
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    padding: 15px 15px 16px;
    isolation:isolate;
    overflow-x:hidden; overflow-y:auto; overscroll-behavior:contain;
    max-height:calc(100dvh - 2 * var(--space-4));
    box-sizing: border-box;
    width: max-content;
    max-width: min(390px, calc(100vw - 2 * var(--space-4)));
    border: 1px solid color-mix(in srgb, var(--accent) 38%, var(--border));
    border-radius: 18px;
    background: var(--card);
    background: linear-gradient(145deg, var(--studio-top,color-mix(in srgb, var(--text) 5%, var(--card))), var(--studio-bottom,var(--card)) 75%);
    box-shadow: inset 0 1px color-mix(in srgb, var(--text) 12%, transparent), 0 12px 32px var(--studio-shadow,rgba(0,0,0,.2));
  }
  .toast::before { content:""; position:absolute; inset:0 auto 0 0; width:4px; background:var(--toast-accent,var(--accent)); opacity:.8; pointer-events:none; }
  .toast::after { content:""; position:absolute; z-index:-1; inset:0; pointer-events:none; background:radial-gradient(ellipse at 10% 0%,color-mix(in srgb,var(--toast-accent,var(--accent)) 19%,transparent),transparent 72%); opacity:.24; animation:toast-light 620ms ease-out 1; }
  .toast.warning,.toast.succes { --toast-accent:var(--warning); }
  .toast.warning { border-color: color-mix(in srgb, var(--warning) 65%, var(--border)); }
  .warning .toast-icon { background: color-mix(in srgb, var(--warning) 18%, var(--card)); color: var(--studio-text, var(--text)); }
  .toast.succes { border-color: color-mix(in srgb, var(--warning) 45%, var(--border)); }
  .toast-icon {
    display: grid; place-items: center; flex: 0 0 42px; height:42px;
    border-radius: 12px; color: var(--studio-text,var(--text)); animation:toast-emblem 360ms cubic-bezier(.2,.8,.2,1) 1;
    background: color-mix(in srgb, var(--accent) 20%, var(--card));
    border: 1px solid color-mix(in srgb, var(--accent) 35%, var(--border));
  }
  .succes .toast-icon { background: color-mix(in srgb, var(--warning) 18%, var(--card)); border-color: color-mix(in srgb, var(--warning) 38%, var(--border)); }
  .toast-copy { flex:1; min-width:0; display:grid; gap:4px; padding-top:1px; }
  .toast-kicker { color:var(--studio-muted,var(--muted)); font-weight:700; font-size:.69rem; letter-spacing:.045em; overflow-wrap:anywhere; }
  .msg { margin: 0; min-width: 0; font-family: var(--font-body); font-size:.9rem; color:var(--studio-text,var(--text)); flex: 1; line-height:1.4; overflow-wrap:anywhere; }
  .close { display:grid; place-items:center; background:transparent; border:none; color:var(--studio-muted,var(--muted)); cursor:pointer; padding:6px; min-width:32px; min-height:32px; border-radius:7px; flex-shrink:0; transition: background 140ms ease, color 140ms ease; }
  .toast:hover,.toast:focus-within { border-color:color-mix(in srgb,var(--toast-accent,var(--accent)) 66%,var(--border)); }
  .close:hover { background:var(--input); color:var(--text); }
  .close:focus-visible { outline:2px solid var(--accent); outline-offset:2px; }
  @keyframes toast-emblem { from { opacity:.6; transform:scale(.88) translateY(3px); } to { opacity:1; transform:none; } }
  @media (max-width:380px) { .toast { padding:11px; gap:8px; } .toast-icon { flex-basis:34px; height:34px; } }
  @media (prefers-reduced-motion: reduce) { .close { transition:none; } .toast::after,.toast-icon { animation:none; } }

  /* T8M: satin chassis, recessed close command and static faceted emblem. */
  .toast { border-color:var(--studio-outline,var(--border)); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 13%,transparent),inset 0 -1px color-mix(in srgb,var(--text) 7%,transparent),0 5px 12px var(--studio-shadow,rgba(0,0,0,.2)),0 14px 32px var(--studio-shadow,rgba(0,0,0,.2)); }
  .toast::before { inset:9px auto 9px 3px; width:3px; border-radius:4px; }
  .toast::after { opacity:0; }
  @keyframes toast-light { 0% { opacity:0; transform:translateX(-8px); } 38% { opacity:.24; } 100% { opacity:0; transform:none; } }
  .toast .toast-icon { position:relative; isolation:isolate; color:var(--studio-ink,var(--text)); background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); border-color:var(--studio-outline,var(--border)); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 14%,transparent),0 3px 8px var(--studio-shadow,transparent); }
  .toast.warning .toast-icon,.toast.succes .toast-icon { color:var(--studio-text,var(--text)); border-color:var(--studio-outline,var(--border)); }
  .toast-icon::before { content:""; position:absolute; inset:3px; border:1px dashed currentColor; border-radius:8px; opacity:.30; pointer-events:none; }
  .toast-copy { align-self:center; }
  .close { border:1px solid var(--border); background:var(--input); color:var(--studio-muted,var(--muted)); border-radius:9px; }
  .close:focus-visible { outline-color:var(--studio-outline,var(--accent)); }
  @media (hover:hover) and (pointer:fine) { .close:hover { border-color:var(--studio-outline,var(--accent)); color:var(--studio-text,var(--text)); } }
  @media (prefers-reduced-motion:reduce),(forced-colors:active) { .toast { transform:none !important; opacity:1 !important; } .toast::after,.toast-icon { animation:none; } .close { transition:none; } }
  @media (forced-colors:active) { .toast,.toast.warning,.toast.succes { background:Canvas; color:CanvasText; border-color:CanvasText; box-shadow:none; } .toast::before { background:Highlight; opacity:1; } .toast::after { display:none; } .toast .toast-icon,.toast.warning .toast-icon,.toast.succes .toast-icon,.close { background:Canvas; color:CanvasText; border-color:CanvasText; box-shadow:none; } .close:focus-visible { outline-color:Highlight; } }

  /* A10 — static notification materials, independent from surrounding view. */
  @media (forced-colors:none) {
    .toast {
      background:var(--gd-material-panel,linear-gradient(145deg, var(--studio-top,color-mix(in srgb, var(--text) 5%, var(--card))), var(--studio-bottom,var(--card)) 75%));
      box-shadow:var(--gd-material-depth,inset 0 1px color-mix(in srgb,var(--text) 13%,transparent),inset 0 -1px color-mix(in srgb,var(--text) 7%,transparent),0 5px 12px var(--studio-shadow,rgba(0,0,0,.2)),0 14px 32px var(--studio-shadow,rgba(0,0,0,.2)));
    }
  }
  .toast .close { position:sticky; top:0; }
  @media (max-width:380px) { .toast { max-width:calc(100vw - 16px); right:8px; bottom:8px; max-height:calc(100dvh - 16px); } }

</style>
