<script lang="ts">
  import CoverImage from './CoverImage.svelte';
  import SteamCoverPreview from './SteamCoverPreview.svelte';
  import { tr } from './i18n';
  import { comparisonChoices, reconcilePreviews, choosePreview, pinnedSelection, type PreviewChoice, type PreviewSelection } from './artwork-preview-comparison';
  let { current, candidates, pinned = null, onPin, langue, disabled = false }: { current: string | null; candidates: PreviewChoice[]; pinned?: PreviewChoice | null; onPin: (choice: PreviewChoice | null) => void; langue: 'fr' | 'en'; disabled?: boolean } = $props();
  // svelte-ignore state_referenced_locally
  let expanded = $state(pinned !== null);
  let requested = $state<PreviewSelection | null>(null);
  const choices = $derived(comparisonChoices(current, tr(langue,'Jaquette actuelle','Current cover'), candidates, pinned));
  const selection = $derived(reconcilePreviews(choices, requested ?? pinnedSelection(choices, candidates, pinned)));
  const left = $derived(choices.find(c => c.id === selection.left));
  const right = $derived(choices.find(c => c.id === selection.right));
  function select(side: 'left' | 'right', id: string) { requested = choosePreview(choices, selection, side, id); }
  function swap() { requested = {left:selection.right,right:selection.left}; }
</script>

{#snippet pane(choice: PreviewChoice | undefined, side: 'left' | 'right')}
  <div class="art-compare-pane">
    <label>
      <span>{side === 'left' ? tr(langue,'Image A','Image A') : tr(langue,'Image B','Image B')}</span>
      <select value={selection[side] ?? ''} onchange={(e) => select(side,e.currentTarget.value)} {disabled}>
        {#each choices as item (item.id)}<option value={item.id}>{item.provider === "current" ? item.label : `${item.provider === "steamgriddb" ? "SteamGridDB" : item.provider === "igdb" ? "IGDB" : "Steam"} · ${item.label}`}</option>{/each}
      </select>
    </label>
    {#if choice}
      <div class="art-compare-image">
        {#key `${choice.id}:${choice.path ?? ''}`}
          {#if choice.provider === 'steam' && choice.appId !== undefined}
            <SteamCoverPreview appId={choice.appId} preferred={choice.path} alt={choice.label} {langue}/>
          {:else}
            <CoverImage path={choice.path} alt={choice.label} variant="card" ambient={false}/>
          {/if}
        {/key}
      </div>
      <small>{choice.provider === 'current' ? tr(langue,'Actuellement utilisée','Currently used') : choice.provider === 'steamgriddb' ? 'SteamGridDB · '+tr(langue,'miniature','thumbnail') : choice.provider === 'igdb' ? 'IGDB' : 'Steam'}</small>
      {#if choice.provider !== 'current'}
        <button type="button" class="art-compare-pin" aria-pressed={pinned?.id === choice.id} onclick={()=>onPin(pinned?.id === choice.id ? null : choice)} {disabled}>{pinned?.id === choice.id ? tr(langue,'Désépingler','Unpin') : tr(langue,'Épingler pour comparer','Pin for comparison')}</button>
      {/if}
    {/if}
  </div>
{/snippet}

{#if choices.length >= 2}
  <section class="art-compare" aria-label={tr(langue,'Comparer les jaquettes','Compare covers')}>
    <button class="art-compare-toggle" type="button" aria-expanded={expanded} onclick={() => expanded = !expanded} {disabled}>{expanded ? tr(langue,'Masquer la comparaison','Hide comparison') : tr(langue,'Comparer les jaquettes','Compare covers')}</button>
    {#if expanded && left && right}
      <div class="art-compare-grid">
        {@render pane(left,'left')}
        {@render pane(right,'right')}
      </div>
      <div class="art-compare-footer">
        <small>{tr(langue,'Aperçu uniquement · aucune modification. Les boutons Utiliser de la galerie restent nécessaires pour remplacer la jaquette.','Preview only · nothing is changed. Use the gallery’s Use buttons to replace the cover.')}</small>
        <button type="button" onclick={swap} {disabled}>{tr(langue,'Inverser A/B','Swap A/B')}</button>
      </div>
    {/if}
  </section>
{:else if choices.length === 1 && choices[0].provider !== 'current'}
  <div class="art-compare">
    <small>{tr(langue,'Une seule jaquette : épingle-la pour la comparer dans une autre source.','One cover: pin it to compare with another source.')}</small>
    <button type="button" class="art-compare-pin" aria-pressed={pinned?.id === choices[0].id} onclick={()=>onPin(pinned?.id === choices[0].id ? null : choices[0])} {disabled}>{pinned?.id === choices[0].id ? tr(langue,'Désépingler','Unpin') : tr(langue,'Épingler pour comparer','Pin for comparison')}</button>
  </div>
{/if}

<style>
  .art-compare { display:grid; gap:12px; margin:4px 0 16px; padding:12px; border:1px solid var(--border); border-radius:12px; background:var(--input); color:var(--text); }
  .art-compare button,.art-compare select { font:inherit; border:1px solid var(--border); border-radius:8px; background:var(--card); color:var(--text); padding:8px 10px; min-width:0; }
  .art-compare button { cursor:pointer; }
  .art-compare button:disabled,.art-compare select:disabled { opacity:.6; cursor:not-allowed; }
  .art-compare :is(button,select):focus-visible { outline:2px solid var(--accent); outline-offset:2px; }
  .art-compare-pin { justify-self:start; font-size:.8rem!important; }
  .art-compare-pin[aria-pressed="true"] { border-color:var(--accent); }
  .art-compare-toggle { justify-self:start; font-weight:700!important; }
  .art-compare-grid { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); gap:12px; }
  .art-compare-pane { min-width:0; display:grid; gap:8px; align-content:start; }
  .art-compare-pane label { display:grid; gap:5px; font-size:.8rem; color:var(--muted); }
  .art-compare-pane select { width:100%; }
  .art-compare-image { height:clamp(150px,34vh,300px); overflow:hidden; border:1px solid var(--border); border-radius:9px; background:var(--card); }
  .art-compare-footer { display:flex; flex-wrap:wrap; align-items:center; gap:10px; justify-content:space-between; }
  .art-compare-footer small { flex:1 1 200px; }
  small { color:var(--muted); overflow-wrap:anywhere; }
  @media(max-width:480px) { .art-compare-grid { grid-template-columns:1fr; } }
  @media(forced-colors:active) { .art-compare :is(button,select):focus-visible { outline:2px solid Highlight; } }
</style>
