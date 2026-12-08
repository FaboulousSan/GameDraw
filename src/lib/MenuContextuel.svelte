<script lang="ts">
  import { motionDuration } from "./ui-motion";
  import { fly } from "svelte/transition";
  import { contextMenuPosition } from "./context-menu-position.mjs";
  import { onMount } from "svelte";
  import { langueApp, tr } from "./i18n";
  import { Check } from "@lucide/svelte";
  import type { ActionMenu } from "./menu-contextuel";

  let {
    x,
    y,
    actions,
    titre = "",
    onClose,
  }: {
    x: number;
    y: number;
    actions: ActionMenu[];
    titre?: string;
    onClose: () => void;
  } = $props();

  let menuEl = $state<HTMLElement | null>(null);

  let position = $state({ x: 10, y: 10 });
  let previousFocus: HTMLElement | null = null;
  let settledActions: ActionMenu[] | null = null;

  // Measure the rendered content, not a row-count estimate: grouped menus and
  // long labels can be taller than a fixed estimate. CSS bounds actual size.
  $effect(() => {
    void actions; void titre;
    if (!menuEl) return;
    position = contextMenuPosition(x, y, menuEl.offsetWidth, menuEl.offsetHeight,
      document.documentElement.clientWidth, document.documentElement.clientHeight);
  });

  onMount(() => {
    previousFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    menuEl?.querySelector<HTMLButtonElement>("button:not(:disabled)")?.focus({ preventScroll: true });
  });

  function closeAndRestoreFocus() {
    if (previousFocus?.isConnected) previousFocus.focus({ preventScroll: true });
    onClose();
  }

  function naviguerClavier(e: KeyboardEvent) {
    if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); closeAndRestoreFocus(); return; }
    if (e.key === "Tab") { closeAndRestoreFocus(); return; }
    if (!["ArrowDown", "ArrowUp", "Home", "End"].includes(e.key)) return;
    const boutons = [...(menuEl?.querySelectorAll<HTMLButtonElement>("button:not(:disabled)") ?? [])];
    if (!boutons.length) return;
    e.preventDefault(); e.stopPropagation();
    const index = boutons.indexOf(document.activeElement as HTMLButtonElement);
    const prochain = e.key === "Home" ? 0 : e.key === "End" ? boutons.length - 1
      : (e.key === "ArrowUp" && index < 0 ? boutons.length - 1 : (index + (e.key === "ArrowDown" ? 1 : -1) + boutons.length) % boutons.length);
    boutons[prochain].focus();
  }

  function lancer(e: MouseEvent, a: ActionMenu) {
    e.stopPropagation();
    // Reject a repeated activation before Svelte removes the menu.
    if (settledActions === actions) return;
    settledActions = actions;
    closeAndRestoreFocus();
    a.action();
  }
</script>

<svelte:window
  onclick={onClose}
  oncontextmenu={onClose}
  onkeydown={(e) => { if (!e.defaultPrevented && e.key === "Escape") closeAndRestoreFocus(); }}
  onresize={onClose}
/>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div
  class="menu-contextuel"
  bind:this={menuEl}
  style="left: {position.x}px; top: {position.y}px;"
  in:fly={{ y: -3, duration: window.matchMedia("(forced-colors: active)").matches ? 0 : motionDuration(150) }}
  role="menu"
  aria-label={titre || tr($langueApp, "Actions contextuelles", "Context actions")}
  tabindex="-1"
  onkeydown={naviguerClavier}
  oncontextmenu={(e) => { e.preventDefault(); e.stopPropagation(); }}
>
  {#if titre}<div class="titre-menu">{titre}</div>{/if}
  {#each actions as a}
    {#if a.groupe}<div class="groupe-menu">{a.groupe}</div>{/if}
    {#if a.separateurAvant}
      <div class="separateur-menu"></div>
    {/if}
    <button class="item-menu" class:danger={a.danger} class:actif={a.actif} role="menuitem" tabindex="-1" type="button" onclick={(e) => lancer(e, a)}>
      <span class="menu-icon" aria-hidden="true">
        {#if a.icone}
          {@const Icone = a.icone}
          <Icone size={15} strokeWidth={2} />
        {:else}<svg viewBox="0 0 16 16" width="13" height="13" fill="none" stroke="currentColor" stroke-width="1.7"><path d="M6 4l4 4-4 4" stroke-linecap="round" stroke-linejoin="round"/></svg>{/if}
      </span>
      <span class="libelle-menu">{a.label}</span>
      {#if a.actif}<Check size={13} aria-hidden="true" color="var(--studio-ink, var(--accent))" />{/if}
    </button>
  {/each}
</div>

<style>
  .menu-contextuel {
    position: fixed;
    box-sizing: border-box;
    z-index: 200;
    width: min(256px, calc(100vw - 20px));
    max-height: calc(100vh - 20px);
    max-height: calc(100dvh - 20px);
    overflow-y: auto;
    overscroll-behavior: contain;
    padding: 6px;
    border-radius: 15px;
    border: 1px solid color-mix(in srgb, var(--border) 85%, transparent);
    background: linear-gradient(145deg, var(--studio-top,var(--card)), var(--studio-bottom,var(--card)));
    box-shadow: 0 12px 34px rgba(0, 0, 0, 0.24), inset 0 1px color-mix(in srgb, var(--text) 12%, transparent);
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .item-menu {
    display: flex;
    flex: 0 0 auto;
    align-items: center;
    gap: 8px;
    width: 100%;
    background: transparent;
    border: none;
    border-radius: 8px;
    padding: 7px 10px;
    text-align: left;
    color: var(--studio-text,var(--text));
    font-family: var(--font-body);
    font-size: 0.83rem;
    min-height: 36px;
    cursor: pointer;
    transition: background-color 150ms ease, color 150ms ease;
  }
  .menu-icon { flex:0 0 25px; height:25px; display:grid; place-items:center; border-radius:7px; color:var(--studio-ink,var(--accent)); background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); border:1px solid var(--border); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 12%,transparent); }
  .item-menu.danger .menu-icon { color:var(--studio-danger-ink,var(--danger)); background:var(--card); border-color:var(--border); }
  .item-menu:focus-visible { outline: 2px solid var(--studio-outline, var(--accent)); outline-offset: -2px; }
  .libelle-menu { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  .titre-menu { font-family: var(--font-display); font-weight: 700; padding: 9px 10px; font-size: 0.95rem; color: var(--studio-text,var(--text)); border:1px solid var(--border); border-radius:9px; background:var(--input); margin-bottom:3px; overflow-wrap: anywhere; }
  .groupe-menu { color: var(--studio-muted, var(--muted)); overflow-wrap: anywhere; font-size: 0.67rem; letter-spacing: 0.1em; text-transform: uppercase; font-weight: 800; padding: 8px 9px 4px; }
  .item-menu.actif { background:var(--input); box-shadow:inset 3px 0 var(--studio-outline,var(--accent)); }
  @media (hover:hover) and (pointer:fine) {
    .item-menu:hover { background:var(--input); }
    .item-menu.danger:hover { background:var(--input); }
  }
  .item-menu.danger {
    color: var(--studio-danger-ink,var(--danger));
  }

  .separateur-menu {
    flex-shrink: 0;
    height: 1px;
    margin: 3px 6px;
    background: color-mix(in srgb, var(--border) 70%, transparent);
  }
  @media (forced-colors: active) { .menu-contextuel, .menu-icon { border:1px solid ButtonText; } .item-menu.actif { outline:1px solid Highlight; outline-offset:-1px; box-shadow:none; } .item-menu:focus-visible { outline:2px dashed Highlight; } .item-menu { transition:none; } .menu-contextuel { transform:none!important; opacity:1!important; box-shadow:none; } .titre-menu { border-color:ButtonText; } }
  @media (forced-colors:active) and (hover:hover) and (pointer:fine) { .item-menu:hover:not(:focus-visible) { outline:1px solid Highlight; } }
  @media (prefers-reduced-motion: reduce) { .item-menu { transition:none; } .menu-contextuel { transform:none!important; opacity:1!important; } }
</style>
