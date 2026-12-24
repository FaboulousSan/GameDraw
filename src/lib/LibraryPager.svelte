<script lang="ts">
  import { ChevronLeft, ChevronRight, Layers } from '@lucide/svelte';
  import type { LibraryPage } from './library-page.mjs';
  let { info, langue, onPage, bottom = false }: { info: Omit<LibraryPage<unknown>, 'items'>; langue: string; bottom?: boolean; onPage: (page: number) => void } = $props();
  const en = $derived(langue === 'en');
</script>
<nav class="library-pager" aria-label={en ? (bottom ? 'Game pages, bottom' : 'Game pages, top') : (bottom ? 'Pages de jeux, bas' : 'Pages de jeux, haut')}>
  <div class="page-summary"><span class="pager-emblem" aria-hidden="true"><Layers size={18}/></span><div class="page-copy"><span class="range" aria-live={bottom ? "off" : "polite"}>{info.first}–{info.last} / {info.total} {en ? 'games' : 'jeux'}</span><div class="page-track" aria-hidden="true"><span style:width={`${info.total ? info.last / info.total * 100 : 0}%`}></span></div></div></div>
  <div class="page-actions">
    <button type="button" aria-label={en ? 'Previous page' : 'Page précédente'} disabled={info.page === 0} onclick={() => onPage(info.page - 1)}><ChevronLeft size={17} /></button>
    <label class="page-number">
      <span>Page</span>
      <select class="gd-native-select" aria-label={en ? 'Go to page' : 'Aller à la page'} value={String(info.page)} onchange={(e) => onPage(Number(e.currentTarget.value))}>
        {#each Array.from({length: info.pages}, (_, i) => i) as i}<option value={String(i)}>{i + 1}</option>{/each}
      </select>
      <span>/ {info.pages}</span>
    </label>
    <button type="button" aria-label={en ? 'Next page' : 'Page suivante'} disabled={info.page + 1 >= info.pages} onclick={() => onPage(info.page + 1)}><ChevronRight size={17} /></button>
  </div>
</nav>
<style>
  .library-pager { display:flex; align-items:center; justify-content:space-between; gap:8px; flex-wrap:wrap; padding:8px 10px; border:1px solid var(--border); border-radius:var(--radius-sm); background:linear-gradient(145deg,color-mix(in srgb,var(--accent) 5%,var(--card)),var(--card)); color:var(--text); font-size:.8rem; box-shadow:inset 0 1px color-mix(in srgb,var(--text) 9%,transparent); }
  .page-summary { display:flex; align-items:center; gap:9px; min-width:0; flex:1 1 150px; }
  .pager-emblem { display:grid; place-items:center; flex:0 0 34px; height:34px; border:1px solid var(--border); border-radius:10px; background:var(--input); color:var(--studio-text,var(--text)); }
  .page-copy { display:grid; gap:5px; flex:1; min-width:0; max-width:220px; }
  .page-track { height:4px; background:var(--input); border-radius:99px; overflow:hidden; }
  .page-track span { display:block; height:100%; background:var(--accent); border-radius:inherit; transition:width 180ms ease-out; }
  .range { color:var(--studio-muted,var(--muted)); overflow-wrap:anywhere; font-variant-numeric:tabular-nums; }
  .page-actions,.page-number { display:flex; gap:6px; align-items:center; min-width:0; }
  .page-actions button,.page-number select { min-height:36px; border:1px solid var(--border); border-radius:6px; background:var(--input); color:var(--text); font:inherit; }
  .page-actions button { min-width:38px; display:grid; place-items:center; cursor:pointer; transition:transform 150ms ease,border-color 150ms ease; }
  .page-actions button:not(:disabled):hover { border-color:var(--accent); transform:translateY(-1px); }
  .page-actions button:disabled { opacity:.45; cursor:default; }
  .page-number select { min-width:64px; max-width:110px; padding:3px 4px; }
  .page-actions button:focus-visible,.page-number select:focus-visible { outline:2px solid var(--accent); outline-offset:2px; }
  @media(max-width:380px) { .page-actions { flex:1 1 100%; justify-content:space-between; } }
  @media(prefers-reduced-motion:reduce) { .page-actions button,.page-track span { transition:none; transform:none!important; } }
  @media(forced-colors:active) { .library-pager,.pager-emblem,.page-actions button,.page-number select { border-color:ButtonText; box-shadow:none; } .page-track { border:1px solid ButtonText; height:6px; } .page-track span { background:Highlight; forced-color-adjust:none; transition:none; } .page-actions button { transition:none; transform:none!important; } .page-actions button:focus-visible,.page-number select:focus-visible { outline-color:Highlight; } }

  .library-pager { container-type:inline-size; min-width:0; }
  .page-number { font-variant-numeric:tabular-nums; white-space:nowrap; }
  .page-actions button:not(:disabled) { color:var(--studio-ink,var(--text)); }
  @container (max-width: 410px) {
    .page-summary,.page-actions { flex:1 1 100%; }
    .page-actions { justify-content:space-between; }
    .page-copy { max-width:none; }
  }
  @container (max-width: 250px) {
    .page-number span:first-child { display:none; }
    .page-number select { min-width:0; width:clamp(48px,29cqi,76px); }
    .page-actions,.page-number { gap:3px; flex-wrap:wrap; justify-content:center; }
  }
  :global(:root[data-gd-navigation-eco="on"]) .page-actions button,
  :global(:root[data-gd-navigation-eco="on"]) .page-track span { transition:none; transform:none!important; }
  @media (forced-colors:none) {
    .page-track span { background:linear-gradient(90deg,color-mix(in srgb,var(--accent) 68%,var(--text)),var(--accent)); }
    .page-actions button:not(:disabled):hover { background:color-mix(in srgb,var(--accent) 10%,var(--card)); }
    .page-actions button:focus-visible,.page-number select:focus-visible { outline-color:var(--studio-outline,var(--accent)); }
  }
</style>
