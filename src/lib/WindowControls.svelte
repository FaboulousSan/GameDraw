<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { createWindowStateReader } from "./window-state";
  import { tr, type LangueApp } from "./i18n";
  import { Minus, Square, Copy, X } from "@lucide/svelte";

  // La fenêtre appartient à Tauri ; les boutons déclenchent les mêmes actions
  // natives que la barre de titre Windows. La croix utilise le garde partagé
  // avec Alt+F4 et la barre système. Ne jamais utiliser destroy() ici.
  let { onRequestClose, langue = "fr" }: { onRequestClose?: () => void; langue?: LangueApp } = $props();
  const currentWindow = getCurrentWindow();
  let maximized = $state(false);
  let maximizing = $state(false);
  let refresh = () => {};

  onMount(() => {
    let mounted = true;
    let unlisten: (() => void) | undefined;
    const reader = createWindowStateReader(() => currentWindow.isMaximized(), value => { maximized = value; },
      error => console.warn("GameDraw : état de la fenêtre indisponible", error),
      { request: callback => window.requestAnimationFrame(callback), cancel: id => window.cancelAnimationFrame(id) });
    refresh = reader.refresh;
    refresh();
    void currentWindow.onResized(() => reader.refreshOnFrame()).then((stop) => {
      if (mounted) unlisten = stop;
      else stop();
    }).catch((error) => console.warn("GameDraw : suivi redimensionnement indisponible", error));
    return () => {
      mounted = false;
      reader.dispose();
      refresh = () => {};
      unlisten?.();
    };
  });

  async function act(action: "minimize" | "maximize" | "close") {
    try {
      if (action === "minimize") await currentWindow.minimize();
      else if (action === "maximize") {
        if (maximizing) return;
        maximizing = true;
        try { await currentWindow.toggleMaximize(); }
        finally { maximizing = false; refresh(); }
      } else if (onRequestClose) onRequestClose();
      else await currentWindow.close();
    } catch (error) {
      console.error(`GameDraw : action fenêtre ${action} impossible`, error);
    }
  }
</script>

<svelte:window onfocus={() => refresh()}/>

<div class="window-controls" role="group" aria-label={tr(langue, "Contrôles de la fenêtre", "Window controls")}>
  <button type="button" class="window-control" title={tr(langue, "Réduire", "Minimize")} aria-label={tr(langue, "Réduire la fenêtre", "Minimize window")} onclick={() => void act("minimize")}>
    <Minus size={16} strokeWidth={1.9} />
  </button>
  <button type="button" class="window-control" disabled={maximizing} title={maximized ? tr(langue, "Restaurer", "Restore") : tr(langue, "Agrandir", "Maximize")} aria-label={maximized ? tr(langue, "Restaurer la fenêtre", "Restore window") : tr(langue, "Agrandir la fenêtre", "Maximize window")} onclick={() => void act("maximize")}>
    {#if maximized}<Copy size={14} strokeWidth={1.8} />{:else}<Square size={13} strokeWidth={1.8} />{/if}
  </button>
  <button type="button" class="window-control close" title={tr(langue, "Fermer", "Close")} aria-label={tr(langue, "Fermer GameDraw", "Close GameDraw")} onclick={() => void act("close")}>
    <X size={18} strokeWidth={1.8} />
  </button>
</div>

<style>
  .window-controls {
    display: flex;
    flex: 0 0 auto;
    align-items: stretch;
    align-self: stretch;
    height: 48px;
    margin-right: -10px;
  }
  .window-control {
    display: grid;
    place-items: center;
    width: 43px;
    height: 100%;
    border: 0;
    border-radius: 0;
    background: transparent;
    color: var(--studio-muted,var(--muted));
    opacity: 1;
    transition: color 140ms ease, background-color 140ms ease;
    cursor: default;
  }
  @media (hover: hover) and (pointer: fine) {
    .window-control:not(:disabled):hover {
      background: color-mix(in srgb, var(--accent) 15%, var(--card));
      color: var(--studio-text,var(--text));
      opacity: 1;
    }
    .window-control.close:not(:disabled):hover {
      background: #d83048;
      color: #fff;
      opacity: 1;
    }
  }
  .window-control:focus-visible {
    outline: 2px solid var(--studio-outline,var(--accent));
    outline-offset: -3px;
  }
  .window-control:disabled { opacity:.55; cursor:wait; }
  /* T8V: system colors and a full keyboard ring even when hovered. */
  @media (forced-colors: active) {
    .window-control { transition:none; }
    .window-control:disabled { opacity:1; color:GrayText; outline:1px dashed GrayText; outline-offset:-3px; }
    @media (hover: hover) and (pointer: fine) {
      .window-control:not(:disabled):hover { outline:1px solid Highlight; outline-offset:-2px; }
    }
    .window-control:not(:disabled):focus-visible { outline:2px solid Highlight; outline-offset:-3px; }
  }
  @media (prefers-reduced-motion: reduce) { .window-control { transition:none; } }
  @media (max-width: 450px) {
    .window-control { width: 39px; }
  }
</style>
