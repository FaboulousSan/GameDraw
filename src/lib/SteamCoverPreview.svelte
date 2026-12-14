<script lang="ts">
  import { steamPreviewCandidates, isPortraitPreview } from "./steam-cover";
  import { tr } from "./i18n";
  let { appId, preferred, alt, langue }: { appId: number; preferred: string | null; alt: string; langue: "fr" | "en" } = $props();
  const candidates = $derived(steamPreviewCandidates(appId, preferred));
  // Callers key this component by app ID and preferred URL: no stale retry state.
  let index = $state(0);
  let ready = $state(false);
  const src = $derived(candidates[index]);
  function reject(event: Event) {
    const image = event.currentTarget as HTMLImageElement;
    if (!image.isConnected || image.getAttribute("src") !== src) return;
    ready = false;
    index += 1;
  }
  function loaded(event: Event) {
    const image = event.currentTarget as HTMLImageElement;
    if (!image.isConnected || image.getAttribute("src") !== src) return;
    if (!isPortraitPreview(image.naturalWidth, image.naturalHeight)) { reject(event); return; }
    ready = true;
  }
</script>
<span class="steam-preview" class:ready>
  {#if src}
    {#key src}<img {src} {alt} loading="lazy" decoding="async" referrerpolicy="no-referrer" onload={loaded} onerror={reject}/>{/key}
  {:else}
    <span class="steam-preview-empty" role="img" aria-label={tr(langue,"Aperçu portrait indisponible","Portrait preview unavailable")} title={tr(langue,"Aperçu portrait indisponible","Portrait preview unavailable")}>{alt.trim().slice(0,1).toUpperCase() || "G"}</span>
  {/if}
</span>
<style>
  .steam-preview { display:grid; place-items:center; width:100%; height:100%; min-width:0; min-height:0; overflow:hidden; background:var(--input); border-radius:5px; }
  .steam-preview img { width:100%; height:100%; object-fit:contain; min-height:0; min-width:0; opacity:0; }
  .steam-preview.ready img { opacity:1; }
  .steam-preview-empty { color:var(--muted); font-weight:700; font-size:1.1rem; }
</style>
