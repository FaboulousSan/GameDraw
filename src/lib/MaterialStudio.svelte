<script lang="ts">
  import { MATERIALS, MATERIAL_ZONES, MATERIAL_ZONE_GROUPS, normalizeMaterial, normalizeMaterialOverrides, changeMaterialOverride, resetMaterialGroup } from "./materials";
  import MaterialFinishStudio from "./MaterialFinishStudio.svelte";
  import type { AppConfig } from "./types";
  import { tr } from "./i18n";
  let { config, onChange }: { config: AppConfig; onChange: (cfg: AppConfig) => void } = $props();
  const labels = {
    draw: ["Tirage — scène et plateforme", "Draw — stage and platform"],
    library: ["Bibliothèque — cartes, barres et état vide", "Library — cards, toolbars and empty state"],
    backlog: ["Backlog — cartes et filtres", "Backlog — cards and filters"],
    header: ["Barre supérieure et navigation", "Header and navigation"],
    menus: ["Sélecteurs et menus déroulants", "Selectors and dropdown menus"],
    notifications: ["Notifications et mises à jour — panneaux et transferts", "Notifications and updates — panels and transfers"],
    achievements: ["Statistiques et succès — cartes et médailles", "Statistics and achievements — cards and medals"],
    settings: ["Options — cartes et en-tête", "Settings — cards and heading"],
    dialogs: ["Fenêtres — confirmations, imports, tags et atelier", "Dialogs — confirmations, imports, tags and artwork studio"],
    controls: ["Commandes — boutons principaux et interrupteurs", "Controls — primary buttons and switches"],
    detail: ["Fiche de jeu — fenêtre et barre de commandes", "Game details — dialog and toolbar"],
  } as const;
  const materialNotes = {
    classic: ["Original", "Original"], liquid: ["Reflets liquides", "Liquid reflections"], crystal: ["Facettes lumineuses", "Luminous facets"], satin: ["Reflet doux", "Soft sheen"], titanium: ["Métal brossé", "Brushed metal"], obsidian: ["Relief profond", "Deep relief"], frosted: ["Verre givré", "Frosted glass"], "soft-touch": ["Mat discret", "Subtle matte"], velvet: ["Velours mat", "Matte velvet"], pearl: ["Reflets nacrés", "Pearlescent light"], ember: ["Lueur basse", "Low glow"],
  } as const;
  const active = $derived(normalizeMaterial(config.material));
  const overrides = $derived(normalizeMaterialOverrides(config.materialOverrides));
  let resetEpoch = $state(0);
  function resetGroup(groupId: string) {
    const next = resetMaterialGroup(overrides, groupId);
    if (Object.keys(next).length === Object.keys(overrides).length) return;
    onChange({ ...config, materialOverrides: next });
  }
  function reset() { resetEpoch++; onChange({ ...config, material: "classic", materialOverrides: {}, materialFinish: null }); }
</script>

<section class="gd-material-studio" aria-label="Crystal Material Studio">
  <div class="studio-heading">
    <span class="studio-emblem" aria-hidden="true"><svg width="25" height="25" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"><path d="M3 8 7 3h10l4 5-9 13Z M3 8h18M7 3l5 18 5-18"/></svg></span>
    <div><h3>Crystal Material Studio</h3><p>{tr(config.langue, "Choisis le matériau global, puis personnalise les surfaces compatibles. Les aperçus suivent ta palette.", "Choose the global material, then customize supported surfaces. Previews follow your palette.")}</p></div>
  </div>
  <div class="studio-step"><span class="studio-step-index" aria-hidden="true">01</span><h4>{tr(config.langue,"Matériau global","Global material")}</h4><span class="studio-step-value">{MATERIALS.find(m => m.id === active)?.label}</span></div>
  <div class="studio-gallery" role="group" aria-label={tr(config.langue,"Matériau global", "Global material")}>
    {#each MATERIALS as material (material.id)}
      <button type="button" class="studio-tile" aria-pressed={active === material.id} onclick={() => { if (active !== material.id) onChange({ ...config, material: material.id }); }}>
        <span class="glass studio-sample" data-gd-material-sample={material.id} aria-hidden="true"><span class="sample-line"></span><span class="sample-line short"></span><span class="sample-control"></span></span>
        <span class="tile-label">{material.label}{#if active === material.id}<svg aria-hidden="true" width="17" height="17" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2"><path d="m3 8 3 3 7-7"/></svg>{/if}</span>
        <span class="tile-note">{tr(config.langue, materialNotes[material.id][0], materialNotes[material.id][1])}</span>
      </button>
    {/each}
  </div>
  <div class="studio-step"><span class="studio-step-index" aria-hidden="true">02</span><h4>{tr(config.langue, "Personnalisation par zone", "Per-zone customization")}</h4><span class="studio-step-value">{Object.keys(overrides).length}/{MATERIAL_ZONES.length} {tr(config.langue,"personnalisées","customized")}</span></div>
  <p>{tr(config.langue, "Hériter suit le matériau global ; Classic force le rendu historique de cette zone.", "Inherit follows the global material; Classic restores the original material in that zone.")}</p>
  <div class="studio-zones">
    {#each MATERIAL_ZONE_GROUPS as group (group.id)}
      {@const count = group.zones.reduce((total, zone) => total + Number(overrides[zone] !== undefined), 0)}
      <div class="studio-zone-group">
        <div class="studio-group-heading">
          <h5>{tr(config.langue, group.fr, group.en)}</h5>
          <span class="studio-group-count" data-customized={count > 0}>{count}/{group.zones.length} {tr(config.langue,"personnalisées","customized")}</span>
        </div>
        <button type="button" class="studio-group-reset" disabled={count === 0} aria-label={tr(config.langue, `Rétablir l’héritage : ${group.fr}`, `Restore inheritance: ${group.en}`)} onclick={() => resetGroup(group.id)}>
          <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 12a9 9 0 1 1 2.6 6.4M3 4v8h8"/></svg>
          {tr(config.langue,"Rétablir l’héritage","Restore inheritance")}
        </button>
        {#each group.zones as zone (zone)}
      <label class="studio-zone" class:customized={overrides[zone] !== undefined}>
        <span>{tr(config.langue, labels[zone][0], labels[zone][1])}</span>
        {#if zone === "controls"}
          <span class="control-preview" data-gd-control-sample={overrides[zone] ?? active} aria-hidden="true">
            <span class="control-preview-button">{tr(config.langue,"Action","Action")}</span>
            <span class="control-preview-pair"><span class="control-preview-switch" data-on="false"><span>−</span></span><span class="control-preview-switch" data-on="true"><span>✓</span></span></span>
          </span>
        {:else}
          <span class="glass studio-zone-preview" data-gd-material-sample={overrides[zone] ?? active} aria-hidden="true"><span class="sample-line"></span><span class="sample-control"></span></span>
        {/if}
        <select class="gd-native-select" value={overrides[zone] ?? "inherit"} onchange={e => onChange({ ...config, materialOverrides: changeMaterialOverride(overrides, zone, e.currentTarget.value) })}>
          <option value="inherit">{tr(config.langue, `Hériter · ${MATERIALS.find(m => m.id === active)?.label ?? active}`, `Inherit · ${MATERIALS.find(m => m.id === active)?.label ?? active}`)}</option>
          {#each MATERIALS as material (material.id)}<option value={material.id}>{material.label}</option>{/each}
        </select>
      </label>
        {/each}
      </div>
    {/each}
  </div>
  <div class="studio-step"><span class="studio-step-index" aria-hidden="true">03</span><h4>{tr(config.langue,"Finitions et intensité","Finishes and intensity")}</h4></div>
  {#key resetEpoch}<MaterialFinishStudio {config} {onChange} />{/key}
  <button type="button" class="studio-reset" disabled={active === "classic" && Object.keys(overrides).length === 0 && !config.materialFinish} onclick={reset}>{tr(config.langue, "Réinitialiser tous les matériaux (Classic)", "Reset all materials (Classic)")}</button>
</section>

<style>
  .gd-material-studio { min-width:0; display:grid; gap:12px; color:var(--studio-text,var(--text)); }
  .studio-heading { display:flex; align-items:center; gap:12px; min-width:0; }
  .studio-heading > div { min-width:0; }
  .studio-emblem { width:46px; height:46px; flex:none; display:grid; place-items:center; border-radius:12px; border:1px solid var(--studio-outline,var(--border)); background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--input)); color:var(--studio-ink,var(--accent)); }
  h3,h4,p { margin:0; overflow-wrap:anywhere; }
  h3 { font-family:var(--font-display); font-size:1.35rem; }
  h4 { font-size:1rem; }
  p { color:var(--studio-muted,var(--muted)); font-size:.8rem; }
  .studio-gallery { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,150px),1fr)); gap:10px; }
  .studio-tile,.studio-zone { min-width:0; display:grid; gap:9px; padding:10px; border:1px solid var(--border); border-radius:12px; background:var(--card); color:var(--studio-text,var(--text)); text-align:left; font:inherit; }
  .studio-tile { cursor:pointer; }
  .studio-tile[aria-pressed="true"] { border-color:var(--studio-outline,var(--accent)); outline:1px solid var(--studio-outline,var(--accent)); }
  .studio-tile:focus-visible,.studio-reset:focus-visible,select:focus-visible { outline:2px solid var(--studio-outline,var(--accent)); outline-offset:2px; }
  .studio-sample,.studio-zone-preview { display:grid; gap:7px; padding:12px; min-width:0; min-height:82px; align-content:center; }
  .sample-line,.sample-control { display:block; height:5px; background:var(--studio-muted,var(--muted)); border-radius:5px; width:75%; opacity:.65; }
  .sample-line.short { width:52%; opacity:.4; }
  .sample-control { height:17px; width:100%; background:color-mix(in srgb,var(--accent) 25%,var(--card)); border:1px solid var(--studio-outline,var(--border)); opacity:1; }
  .tile-label { display:flex; align-items:center; justify-content:space-between; gap:6px; min-width:0; overflow-wrap:anywhere; font-size:.85rem; }
  @media(forced-colors:none) {
    .studio-sample:not([data-gd-material-sample="classic"]) { border:1px solid var(--studio-outline,var(--border)); box-shadow:var(--gd-material-depth,none); }
    .studio-sample[data-gd-material-sample="titanium"] { background-image:repeating-linear-gradient(0deg,transparent 0 3px,color-mix(in srgb,var(--text) 4%,transparent) 3px 4px),var(--gd-material-panel); }
    .studio-sample[data-gd-material-sample="crystal"] { background-image:linear-gradient(135deg,transparent 46%,color-mix(in srgb,var(--text) 13%,transparent) 47%,transparent 49%),var(--gd-material-panel); }
    .studio-sample[data-gd-material-sample="pearl"] { background-image:linear-gradient(115deg,transparent 22%,color-mix(in srgb,var(--text) 12%,transparent) 32%,transparent 45%,color-mix(in srgb,var(--accent) 10%,transparent) 72%,transparent 84%),var(--gd-material-panel); }
    .studio-sample[data-gd-material-sample="liquid"] { background-image:radial-gradient(ellipse at 18% 0%,color-mix(in srgb,var(--text) 20%,transparent),transparent 58%),var(--gd-material-panel); }
    .studio-sample[data-gd-material-sample="frosted"] { background-image:linear-gradient(170deg,color-mix(in srgb,var(--text) 12%,transparent),transparent 62%),var(--gd-material-panel); }
    .studio-sample[data-gd-material-sample="ember"] { background-image:radial-gradient(ellipse at 50% 120%,color-mix(in srgb,var(--accent) 24%,transparent),transparent 66%),var(--gd-material-panel); }
    .studio-sample[data-gd-material-sample="velvet"] .sample-control { background-image:none; }
  }
  .tile-note { color:var(--studio-muted,var(--muted)); font-size:.72rem; overflow-wrap:anywhere; }
  .studio-tile:hover { border-color:var(--studio-outline,var(--accent)); }
  @media(forced-colors:none) { .studio-sample:not([data-gd-material-sample="classic"]):not([data-gd-material-sample="velvet"]) .sample-control { background-image:var(--gd-card-rim,none); background-size:100% 2px; background-position:top; background-repeat:no-repeat; } }
  .tile-label svg { flex:none; color:var(--studio-ink,var(--accent)); }
  .studio-step { display:flex; flex-wrap:wrap; align-items:center; gap:8px; padding:8px 0 5px; border-bottom:1px solid var(--border); min-width:0; }
  .studio-step-index { font-size:.75rem; font-weight:700; color:var(--studio-ink,var(--accent)); }
  .studio-step-value { margin-inline-start:auto; font-size:.75rem; color:var(--studio-muted,var(--muted)); overflow-wrap:anywhere; }
  .studio-zones { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,300px),1fr)); gap:12px; align-items:start; }
  .studio-zone-group { min-width:0; display:grid; align-content:start; gap:7px; padding:10px; border:1px solid var(--border); border-radius:14px; background:var(--input); }
  .studio-group-heading { display:flex; flex-wrap:wrap; align-items:center; justify-content:space-between; gap:5px 8px; min-width:0; }
  .studio-group-count { font-size:.72rem; color:var(--studio-muted,var(--muted)); overflow-wrap:anywhere; }
  .studio-group-count[data-customized="true"] { color:var(--studio-ink,var(--accent)); font-weight:600; }
  .studio-group-reset { display:flex; align-items:center; justify-content:center; gap:7px; min-width:0; min-height:36px; padding:6px 9px; border:1px solid var(--studio-outline,var(--border)); border-radius:9px; color:var(--studio-text,var(--text)); background:var(--card); font:inherit; font-size:.76rem; overflow-wrap:anywhere; cursor:pointer; }
  .studio-group-reset svg { flex:none; }
  .studio-group-reset:disabled { cursor:default; border-color:var(--border); color:var(--studio-muted,var(--muted)); }
  .studio-group-reset:focus-visible { outline:2px solid var(--studio-outline,var(--accent)); outline-offset:2px; }
  @media(hover:hover) and (pointer:fine) { .studio-group-reset:not(:disabled):hover { border-color:var(--accent); background:var(--input); } }
  .studio-zone-group h5 { margin:0; font-size:.85rem; color:var(--studio-ink,var(--accent)); overflow-wrap:anywhere; }
  .studio-zone { grid-template-columns:minmax(0,1fr) minmax(0,76px); grid-template-areas:"name sample" "select select"; align-items:center; padding:9px; gap:7px; }
  .studio-zone.customized { border-color:var(--accent); }
  .studio-zone > span:first-child { grid-area:name; }
  .studio-zone > :is(.studio-zone-preview,.control-preview) { grid-area:sample; }
  .studio-zone > select { grid-area:select; min-height:40px; }
  .studio-zone:focus-within { border-color:var(--accent); }
  .studio-zone .control-preview { padding:5px; gap:4px; min-height:0; }
  .studio-zone .control-preview-button { font-size:.65rem; padding:3px; overflow-wrap:anywhere; }
  .studio-zone .control-preview-pair { flex-wrap:wrap; gap:3px; }
  .studio-zone .control-preview-switch { max-width:100%; }
  @media(max-width:420px) { .studio-zone { grid-template-columns:minmax(0,1fr) minmax(0,66px); } }

  .studio-zone > span:first-child { font-size:.85rem; font-weight:600; overflow-wrap:anywhere; }
  .studio-zone-preview { min-height:40px; padding:6px; gap:4px; }
  .studio-zone-preview .sample-control { height:11px; }
  select { width:100%; min-width:0; max-width:100%; font:inherit; font-size:.8rem; }
  .studio-reset { justify-self:start; max-width:100%; padding:9px 13px; border:1px solid var(--border); border-radius:9px; background:var(--input); color:var(--studio-text,var(--text)); font:inherit; font-size:.85rem; overflow-wrap:anywhere; }
  @media (forced-colors:active) {
    .studio-zone-group,.studio-tile,.studio-zone,.studio-emblem,.studio-reset,.studio-sample,.studio-zone-preview { border:1px solid CanvasText; background:Canvas; color:CanvasText; box-shadow:none; }
    .studio-tile[aria-pressed="true"] { outline:2px solid Highlight; }
    .studio-group-reset { background:Canvas; color:CanvasText; border-color:CanvasText; }
    .studio-group-reset:disabled { color:GrayText; border:1px dashed GrayText; }
    .studio-group-reset:focus-visible { outline:2px solid Highlight; }
    .studio-group-count[data-customized="true"] { color:CanvasText; }
    .studio-reset:disabled { color:GrayText; border:1px dashed GrayText; opacity:1; }
    .studio-tile:focus-visible,.studio-reset:focus-visible,select:focus-visible { outline:2px solid Highlight; }
  }
</style>
