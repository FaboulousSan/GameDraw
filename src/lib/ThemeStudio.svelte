<script lang="ts">
  import { themeTileMotion } from './theme-motion.mjs';
  import { THEME_ORDER, THEME_LABELS, themePreviewStyle } from './themes';
  import type { ThemeName } from './types';
  import { tr } from './i18n';
  import { compileStudioSearch } from './reveal-studio.mjs';
  import type { AppConfig } from './types';
  import type { SettingsSaveStatus } from './settings-save';
  let { value, langue, onChange, saveStatus }: { value: ThemeName; langue: AppConfig['langue']; onChange: (theme: ThemeName) => void | Promise<void>; saveStatus?: SettingsSaveStatus } = $props();
  const previews = THEME_ORDER.map(id => ({ id, label: THEME_LABELS[id], style: themePreviewStyle(id) }));
  let search = $state("");
  let searchInput = $state<HTMLInputElement>();
  const matches = $derived(compileStudioSearch(search));
  const visiblePreviews = $derived(previews.filter(theme => matches(theme.id, theme.label)));
  function clearSearch() {
    search = "";
    searchInput?.focus();
  }
  let pending = $state(false);
  let error = $state(false);
  $effect(() => { if (saveStatus === "saved") error = false; });
  async function choisir(id: ThemeName) {
    if (pending || (id === value && !error)) return;
    pending = true;
    error = false;
    try { await onChange(id); }
    catch { if (saveStatus !== "saved") error = true; }
    finally { pending = false; }
  }
</script>
<section class="gd-theme-studio" aria-labelledby="theme-studio-title" aria-busy={pending}>
  <div class="gd-studio-heading">
    <div><p class="eyebrow">Theme Studio+</p><h2 id="theme-studio-title">{tr(langue, 'Choisis ton univers', 'Choose your look')}</h2></div>
    <span class="gd-studio-count">{previews.length} {tr(langue, 'thèmes', 'themes')}</span>
  </div>
  <p class="gd-studio-description">{tr(langue, 'Aperçus des couleurs réelles. Clique pour appliquer un thème.', 'Actual palette previews. Click to apply a theme.')}</p>
  <div class="theme-search-tools">
    <div class="theme-search-field">
      <label for="theme-studio-search">{tr(langue,"Rechercher un thème","Search themes")}</label>
      <span class="theme-search-input">
        <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" aria-hidden="true"><circle cx="10.5" cy="10.5" r="6.5"/><path d="m16 16 4 4"/></svg>
        <input id="theme-studio-search" type="search" bind:this={searchInput} bind:value={search} placeholder={tr(langue,"Nom du thème…","Theme name…")} />
        <button type="button" class="theme-search-clear" disabled={!search} onclick={clearSearch} aria-label={tr(langue,"Effacer la recherche","Clear search")}><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true"><path d="m6 6 12 12M18 6 6 18"/></svg></button>
      </span>
    </div>
    <div class="theme-search-meta">
      <span class="theme-active"><span class="theme-active-dot" aria-hidden="true"></span>{tr(langue,"Thème actif :","Active theme:")} <strong>{THEME_LABELS[value]}</strong></span>
      <span role="status" aria-atomic="true">{visiblePreviews.length}/{previews.length} {tr(langue,"thèmes affichés","themes shown")}</span>
    </div>
  </div>
  <div class="gd-studio-grid" use:themeTileMotion>
    {#each visiblePreviews as theme (theme.id)}
      <button type="button" class="gd-studio-tile" aria-pressed={value === theme.id} aria-disabled={pending} style={theme.style} onclick={() => choisir(theme.id)}>
        <span class="gd-studio-preview" aria-hidden="true">
          <span class="gd-studio-mini-header"><span class="gd-studio-dot"></span><span class="gd-studio-mini-title">GameDraw</span><span class="gd-studio-mini-tab"></span><span class="gd-studio-mini-window"><i></i><i></i></span></span>
          <span class="gd-studio-mini-body"><span class="gd-studio-mini-side"><i></i><i></i><i></i></span><span class="gd-studio-mini-panel"><span class="gd-studio-mini-hero"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="5"/><path d="M8 8h.01M16 8h.01M12 12h.01M8 16h.01M16 16h.01" stroke-width="3"/></svg><b>{tr(langue,'Tirage','Draw')}</b></span><small>{tr(langue,'Bibliothèque','Library')}</small><span class="gd-studio-mini-action">{tr(langue,'Jouer','Play')}</span></span></span>
          <span class="gd-studio-preview-sheen" data-theme-sheen></span>
        </span>
        <span class="gd-studio-swatches" aria-hidden="true"><i></i><i></i><i></i><i></i></span>
        <span class="gd-studio-tile-label"><span>{theme.label}</span>{#if value === theme.id}<span class="gd-studio-check" aria-hidden="true">✓</span>{/if}</span>
      </button>
    {:else}
      <div class="theme-search-empty">{tr(langue,"Aucun thème ne correspond. Essaie un autre nom.","No matching theme. Try another name.")}</div>
    {/each}
  </div>
  {#if pending}<p role="status" class="gd-studio-description gd-studio-feedback">{tr(langue,'Enregistrement du thème…','Saving theme…')}</p>{/if}
  {#if error}<p role="alert" class="gd-studio-description gd-studio-feedback">{tr(langue,'Enregistrement non confirmé. Clique à nouveau pour réessayer.','Save not confirmed. Click again to retry.')}</p>{/if}
</section>

<style>
  .theme-search-tools { display:grid; gap:9px; min-width:0; padding:11px 12px; border:1px solid var(--studio-outline,var(--border)); border-radius:12px; background:var(--studio-bottom,var(--card)); }
  .theme-search-field { display:grid; gap:5px; min-width:0; }
  .theme-search-field label { color:var(--studio-muted,var(--muted)); font-size:.78rem; font-weight:600; }
  .theme-search-input { display:flex; align-items:center; gap:8px; min-width:0; padding:4px 5px 4px 10px; border:1px solid var(--border); border-radius:9px; background:var(--input); color:var(--studio-text,var(--text)); }
  .theme-search-input > svg { flex:none; }
  .theme-search-input input { flex:1; min-width:0; width:100%; padding:5px 0; border:0; background:transparent; color:var(--text); font:inherit; }
  .theme-search-input input::-webkit-search-cancel-button { display:none; }
  .theme-search-input input:focus-visible { outline:2px solid var(--accent); outline-offset:2px; }
  .theme-search-clear { flex:none; display:grid; place-items:center; width:32px; height:32px; border:1px solid var(--border); border-radius:7px; color:var(--text); background:var(--card); cursor:pointer; }
  .theme-search-clear:disabled { color:var(--muted); cursor:default; }
  .theme-search-clear:focus-visible { outline:2px solid var(--accent); outline-offset:2px; }
  .theme-search-meta { display:flex; justify-content:space-between; align-items:center; flex-wrap:wrap; gap:5px 10px; color:var(--studio-muted,var(--muted)); font-size:.75rem; overflow-wrap:anywhere; }
  .theme-active { display:inline; color:var(--studio-text,var(--text)); }
  .theme-active-dot { display:inline-block; width:7px; height:7px; margin-right:6px; border-radius:50%; background:var(--accent); }
  .gd-studio-grid { grid-template-columns:repeat(auto-fill,minmax(min(124px,100%),1fr)); }
  .theme-search-empty { grid-column:1/-1; padding:18px 12px; text-align:center; color:var(--studio-muted,var(--muted)); border:1px dashed var(--border); border-radius:10px; overflow-wrap:anywhere; }
  @media (forced-colors:active) { .theme-search-tools,.theme-search-input,.theme-search-empty,.theme-search-clear { background:Canvas; color:CanvasText; border-color:CanvasText; } .theme-search-clear:disabled { color:GrayText; border-color:GrayText; } .theme-search-clear:focus-visible,.theme-search-input input:focus-visible { outline-color:Highlight; } .theme-active-dot { background:Highlight; } }
</style>
