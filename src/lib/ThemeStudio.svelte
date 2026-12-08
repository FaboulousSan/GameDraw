<script lang="ts">
  import { themeTileMotion } from './theme-motion.mjs';
  import { THEME_ORDER, THEME_LABELS, themePreviewStyle } from './themes';
  import type { ThemeName } from './types';
  import { tr } from './i18n';
  import type { AppConfig } from './types';
  import type { SettingsSaveStatus } from './settings-save';
  let { value, langue, onChange, saveStatus }: { value: ThemeName; langue: AppConfig['langue']; onChange: (theme: ThemeName) => void | Promise<void>; saveStatus?: SettingsSaveStatus } = $props();
  const previews = THEME_ORDER.map(id => ({ id, label: THEME_LABELS[id], style: themePreviewStyle(id) }));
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
  <div class="gd-studio-grid" use:themeTileMotion>
    {#each previews as theme (theme.id)}
      <button type="button" class="gd-studio-tile" aria-pressed={value === theme.id} aria-disabled={pending} style={theme.style} onclick={() => choisir(theme.id)}>
        <span class="gd-studio-preview" aria-hidden="true">
          <span class="gd-studio-mini-header"><span class="gd-studio-dot"></span><span class="gd-studio-mini-title">GameDraw</span><span class="gd-studio-mini-tab"></span><span class="gd-studio-mini-window"><i></i><i></i></span></span>
          <span class="gd-studio-mini-body"><span class="gd-studio-mini-side"><i></i><i></i><i></i></span><span class="gd-studio-mini-panel"><span class="gd-studio-mini-hero"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="5"/><path d="M8 8h.01M16 8h.01M12 12h.01M8 16h.01M16 16h.01" stroke-width="3"/></svg><b>{tr(langue,'Tirage','Draw')}</b></span><small>{tr(langue,'Bibliothèque','Library')}</small><span class="gd-studio-mini-action">{tr(langue,'Jouer','Play')}</span></span></span>
          <span class="gd-studio-preview-sheen" data-theme-sheen></span>
        </span>
        <span class="gd-studio-swatches" aria-hidden="true"><i></i><i></i><i></i><i></i></span>
        <span class="gd-studio-tile-label"><span>{theme.label}</span>{#if value === theme.id}<span class="gd-studio-check" aria-hidden="true">✓</span>{/if}</span>
      </button>
    {/each}
  </div>
  {#if pending}<p role="status" class="gd-studio-description gd-studio-feedback">{tr(langue,'Enregistrement du thème…','Saving theme…')}</p>{/if}
  {#if error}<p role="alert" class="gd-studio-description gd-studio-feedback">{tr(langue,'Enregistrement non confirmé. Clique à nouveau pour réessayer.','Save not confirmed. Click again to retry.')}</p>{/if}
</section>
