<script lang="ts">
  import { type CollectionSort } from './library-page.mjs';
  import { tr } from './i18n';
  let { langue, value, total, onChange }: { langue: 'fr' | 'en'; value: CollectionSort; total: number; onChange: (value: CollectionSort) => void } = $props();
  const choices: { value: CollectionSort; fr: string; en: string }[] = [
    {value:'az',fr:'Nom · A–Z',en:'Name · A–Z'}, {value:'za',fr:'Nom · Z–A',en:'Name · Z–A'},
    {value:'rating-desc',fr:'Note · meilleure d’abord',en:'Rating · highest first'}, {value:'rating-asc',fr:'Note · plus faible d’abord',en:'Rating · lowest first'},
    {value:'favorites',fr:'Coups de cœur en premier',en:'Favorites first'}, {value:'wishlist',fr:'Envies de jouer en premier',en:'Want to play first'}
  ];
</script>
<div class="gd-collection-order">
  <label class="collection-sort"><span>{tr(langue,'Trier par','Sort by')}</span>
    <select class="gd-native-select" {value} onchange={e => onChange(e.currentTarget.value as CollectionSort)}>
      {#each choices as item (item.value)}<option value={item.value}>{tr(langue,item.fr,item.en)}</option>{/each}
    </select>
  </label>
  <span aria-live="polite">{total} {tr(langue,'jeu(x)','game(s)')}</span>
</div>
<style>
  .collection-sort { display:flex; flex-wrap:wrap; align-items:center; gap:8px; min-width:0; max-width:100%; }
  .collection-sort > span { font-weight:650; }
  .collection-sort select { width:min(100%,260px); max-width:100%; min-width:0; }
</style>
