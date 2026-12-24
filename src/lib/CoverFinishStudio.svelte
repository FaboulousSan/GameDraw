<script lang="ts">
  import { onMount } from 'svelte';
  import { tr } from './i18n';
  import { normalizeCoverFinish, saveCoverFinish, type CoverFinish } from './cover-finish';
  import { normalizeGlassIntensity, saveGlassIntensity, type GlassIntensity } from './cover-glass-intensity';
  import { readGlassHover, saveGlassHover } from './cover-glass-hover';
  import type { AppConfig } from './types';
  let { langue, eco = false }: { langue: AppConfig['langue']; eco?: boolean } = $props();
  let selected = $state<CoverFinish>('normal');
  let unsaved = $state(false);
  let reactive = $state(true);
  let hoverUnsaved = $state(false);
  let intensity = $state<GlassIntensity>('balanced');
  let intensityUnsaved = $state(false);
  const levels: GlassIntensity[] = ['subtle', 'balanced', 'crystal'];
  function chooseIntensity(value: GlassIntensity) {
    const result = saveGlassIntensity(document.documentElement, () => window.localStorage, value);
    intensity = result.intensity; intensityUnsaved = !result.persisted;
  }
  onMount(() => { intensity = normalizeGlassIntensity(document.documentElement.dataset.gdCoverGlassIntensity); selected = normalizeCoverFinish(document.documentElement.dataset.gdCoverFinish); reactive = document.documentElement.dataset.gdCoverGlassHover === undefined ? readGlassHover(() => window.localStorage) : document.documentElement.dataset.gdCoverGlassHover !== "off"; });
  function toggleHover(enabled: boolean) { reactive = enabled; hoverUnsaved = !saveGlassHover(document.documentElement, () => window.localStorage, enabled); }
  function choose(finish: CoverFinish) {
    const result = saveCoverFinish(document.documentElement, () => window.localStorage, finish);
    selected = result.finish;
    unsaved = !result.persisted;
  }
</script>
<section class="cover-finish-studio" aria-label={tr(langue,'Finition des jaquettes','Cover finish')}>
  <div class="finish-header"><h3>{tr(langue,'Finition des jaquettes','Cover finish')}</h3><span>{tr(langue,'Aperçu immédiat','Live preview')}</span></div>
  <p>{tr(langue,'Un verre glacé devant la jaquette, sans modifier l’image originale ni le thème.','Icy glass in front of the cover, without changing the original artwork or theme.')}</p>
  <div class="finish-choices" role="group" aria-label={tr(langue,'Choisir la finition','Choose finish')}>
    {#each ['normal', 'ice'] as finish}
      <button type="button" aria-pressed={selected === finish} onclick={() => choose(normalizeCoverFinish(finish))}>
        <span class="gd-cover-finish-sample" data-finish={finish} aria-hidden="true">
          <svg viewBox="0 0 120 160" xmlns="http://www.w3.org/2000/svg" focusable="false">
            <rect width="120" height="160" fill="#182c48"/><circle cx="81" cy="42" r="24" fill="#e2ad76"/><path d="M0 104 42 38 84 103 104 72 120 106V160H0Z" fill="#4c7795"/><path d="M0 127 45 67 72 108 95 94 120 123V160H0Z" fill="#263c54"/><path d="M0 140 38 119 83 145 120 126V160H0Z" fill="#0e2332"/><text x="60" y="25" text-anchor="middle" fill="#fff" font-size="10" letter-spacing="2">NORTH</text><text x="60" y="150" text-anchor="middle" fill="#e6edf2" font-size="7" letter-spacing="2">GAME DRAW</text>
          </svg>
        </span>
        <strong>{finish === 'ice' ? 'Crystal Ice' : tr(langue,'Normal','Normal')}</strong>
        <small>{finish === 'ice' ? tr(langue,'Reflets de glace','Ice reflections') : tr(langue,'Image naturelle','Natural artwork')}</small>
        {#if selected === finish}<span class="selected-label">{tr(langue,'Actif','Active')}</span>{/if}
      </button>
    {/each}
  </div>
  <div class="intensity-control">
    <strong>{tr(langue,'Intensité du verre','Glass intensity')}</strong>
    <div class="intensity-choices" role="group" aria-label={tr(langue,'Intensité du verre','Glass intensity')}>
      {#each levels as level}
        <button type="button" aria-pressed={intensity === level} onclick={() => chooseIntensity(level)}>{level === 'subtle' ? tr(langue,'Subtile','Subtle') : level === 'balanced' ? tr(langue,'Équilibrée','Balanced') : tr(langue,'Cristalline','Crystal')}</button>
      {/each}
    </div>
    <small>{tr(langue,'Modifie la lumière sur le verre uniquement. Essaye sur l’aperçu Crystal Ice.','Changes the light on the glass only. Try the Crystal Ice preview.')}</small>
    {#if intensityUnsaved}<p role="status">{tr(langue,'Intensité : choix valable uniquement pour cette session.','Intensity: choice applies to this session only.')}</p>{/if}
  </div>
  <label class="hover-choice"><input type="checkbox" checked={reactive} onchange={(e) => toggleHover(e.currentTarget.checked)} /><span><strong>{tr(langue,'Reflet interactif','Interactive reflection')}</strong><small>{tr(langue,'Le reflet suit la souris sur le verre. Désactivé si les animations sont réduites.','The reflection follows the mouse on the glass. Disabled when reduced motion is requested.')}</small></span></label>
  {#if eco}<p role="status">{tr(langue,'Mode Éco : le reflet interactif est suspendu, le verre statique reste visible. Ton choix est conservé.','Eco mode: interactive reflection is paused, static glass remains visible. Your choice is retained.')}</p>{/if}
  {#if hoverUnsaved}<p role="status">{tr(langue,'Reflet : choix valable uniquement pour cette session.','Reflection: choice applies to this session only.')}</p>{/if}
  <p>{tr(langue,'Le réglage est local à cette installation. Les aperçus des fournisseurs restent neutres.','This setting is local to this installation. Provider previews remain neutral.')}</p>
  {#if unsaved}<p role="status">{tr(langue,'Stockage indisponible : le choix est appliqué pour cette session uniquement.','Storage unavailable: the choice is applied for this session only.')}</p>{/if}
</section>
<style>
  .cover-finish-studio { display:grid; gap:10px; min-width:0; }
  .finish-header { display:flex; align-items:center; justify-content:space-between; gap:8px; flex-wrap:wrap; }
  h3,p { margin:0; } h3 { font-size:1rem; } p,.finish-header span,small { color:var(--studio-muted,var(--muted)); font-size:.8rem; }
  .finish-choices { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); gap:10px; }
  button { position:relative; min-width:0; display:grid; justify-items:center; align-content:start; gap:6px; padding:12px 8px; border:1px solid var(--border); border-radius:12px; background:var(--input); color:var(--text); font:inherit; cursor:pointer; }
  button[aria-pressed="true"] { border-color:var(--accent); box-shadow:inset 0 0 0 1px var(--accent); }
  button:focus-visible { outline:2px solid var(--accent); outline-offset:3px; }
  .gd-cover-finish-sample { position:relative; display:block; width:min(100%,108px); aspect-ratio:3/4; overflow:hidden; isolation:isolate; border-radius:5px; }
  svg { display:block; width:100%; height:100%; }
  .intensity-control { display:grid; gap:7px; }
  .intensity-choices { display:grid; grid-template-columns:repeat(3,minmax(0,1fr)); gap:6px; }
  .intensity-choices button { font-size:.8rem; padding:8px 4px; overflow-wrap:anywhere; }
  .hover-choice { display:flex; align-items:center; gap:10px; padding:10px; border:1px solid var(--border); border-radius:10px; }
  .hover-choice input { flex:none; accent-color:var(--accent); }
  .hover-choice span { display:grid; gap:3px; }
  .selected-label { font-size:.75rem; color:var(--accent); }
  @media (forced-colors:active) { button[aria-pressed="true"] { outline:2px solid Highlight; } .selected-label { color:CanvasText; } }
</style>
