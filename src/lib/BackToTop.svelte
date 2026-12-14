<script lang="ts">
  import { onMount } from "svelte";
  import { tr, type LangueApp } from "./i18n";
  import { motionScrollBehavior } from "./ui-motion";
  import { watchBackToTop } from "./back-to-top.mjs";
  let { langue }: { langue: LangueApp } = $props();
  let visible = $state(false);
  onMount(() => watchBackToTop(window, value => visible = value));
  function goTop() {
    // Keep keyboard focus in the document after the floating button disappears.
    document.querySelector<HTMLElement>('.onglet[aria-current="page"]')?.focus({ preventScroll: true });
    window.scrollTo({ top: 0, behavior: motionScrollBehavior() });
  }
</script>

{#if visible}
  <button type="button" class="back-to-top" onclick={goTop} title={tr(langue, "Remonter en haut", "Back to top")}>
    <svg viewBox="0 0 24 24" fill="none" aria-hidden="true"><path d="M12 19V5m-6 6 6-6 6 6" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>
    <span>{tr(langue, "Remonter", "Back to top")}</span>
  </button>
{/if}

<style>
  .back-to-top {
    position:fixed; right:clamp(12px,2vw,24px); bottom:clamp(12px,2vw,24px); z-index:55;
    display:inline-flex; align-items:center; justify-content:center; gap:8px; min-height:44px;
    padding:9px 14px; border:1px solid color-mix(in srgb,var(--accent) 45%,var(--border));
    border-radius:999px; background:var(--gd-material-panel,linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--input))));
    color:var(--studio-text,var(--text)); box-shadow:0 6px 20px var(--studio-shadow,#0005),inset 0 1px color-mix(in srgb,var(--text) 12%,transparent);
    font:600 .85rem var(--font-body); transition:border-color var(--ui-fast) ease, box-shadow var(--ui-fast) ease;
  }
  .back-to-top svg { width:20px; height:20px; color:var(--studio-ink,var(--accent)); flex:none; }
  .back-to-top:hover { border-color:var(--accent); box-shadow:0 6px 20px var(--studio-shadow,#0005),inset 0 0 0 1px var(--accent); }
  .back-to-top:focus-visible { outline:2px solid var(--accent); outline-offset:3px; }
  @media (prefers-reduced-motion:reduce) { .back-to-top { transition:none; } }
  @media (forced-colors:active) { .back-to-top { background:ButtonFace; color:ButtonText; border-color:ButtonText; box-shadow:none; } .back-to-top svg { color:ButtonText; } .back-to-top:focus-visible { outline-color:Highlight; } }
</style>
