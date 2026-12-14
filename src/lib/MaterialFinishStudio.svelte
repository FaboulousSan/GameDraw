<script lang="ts">
  import { MATERIALS, MATERIAL_FINISH_DEFAULT, MATERIAL_FINISH_PRESETS, FINISH_KEYS, materialFinishEquals, normalizeMaterialFinish, materialFinishDraft, countMaterialFinishChanges, isDefaultMaterialFinish, materialFinishPreviewStyle, normalizeMaterial, type MaterialFinish, type MaterialName } from "./materials";
  import type { AppConfig } from "./types";
  import { tr } from "./i18n";
  let { config, onChange }: { config: AppConfig; onChange: (cfg: AppConfig) => void } = $props();
  let draft = $state<MaterialFinish | null>(null);
  const saved = $derived(normalizeMaterialFinish(config.materialFinish));
  const current = $derived(draft ?? saved);
  const changedCount = $derived(countMaterialFinishChanges(current, saved));
  const dirty = $derived(changedCount > 0);
  let compareApplied = $state(false);
  let previewChoice = $state<MaterialName | "auto">("auto");
  const global = $derived(normalizeMaterial(config.material));
  const preview = $derived(previewChoice === "auto" ? (global === "classic" ? "crystal" : global) : previewChoice);
  const previewFinish = $derived(dirty && compareApplied ? saved : current);
  const previewStyle = $derived(materialFinishPreviewStyle(previewFinish));
  function editDraft(finish: MaterialFinish) { draft = materialFinishDraft(finish, saved); compareApplied = false; }
  function choosePreset(finish: MaterialFinish) { editDraft(finish); }
  function cancelPreview() { draft = null; compareApplied = false; }
  function restoreField(key: keyof MaterialFinish) {
    editDraft({ ...current, [key]: saved[key] });
  }
  const labels = {
    gloss: ["Reflets statiques", "Static highlights"],
    depth: ["Intensité des ombres", "Shadow intensity"],
    edge: ["Liserés décoratifs", "Decorative edges"],
    halo: ["Halo statique", "Static halo"],
  } as const;
  function apply() {
    if (!dirty) return;
    const finish = normalizeMaterialFinish(current);
    onChange({ ...config, materialFinish: isDefaultMaterialFinish(finish) ? null : finish });
    cancelPreview();
  }
</script>
<section class="gd-finish-studio" aria-label={tr(config.langue,"Finitions des matériaux","Material finishes")}>
  <div class="finish-title"><h4>{tr(config.langue,"Finitions Crystal","Crystal finishes")}</h4><span class="finish-state" data-dirty={dirty} aria-live="polite">{dirty ? tr(config.langue,"Aperçu non appliqué","Unapplied preview") : tr(config.langue,"Réglages actifs","Active settings")}</span></div>
  <p class="finish-change-count">{changedCount}/{FINISH_KEYS.length} {tr(config.langue,"réglages modifiés","modified settings")}</p>
  <p>{tr(config.langue,"Réglages globaux des matériaux non Classic. Les reflets et halos sont statiques ; les animations et les contours de focus restent indépendants.","Global non-Classic material settings. Highlights and halos are static; animations and focus outlines remain independent.")}</p>
  <div class="finish-presets" role="group" aria-label={tr(config.langue,"Profils de finitions (aperçu)","Finish profiles (preview)")}>
    <span class="finish-caption">{tr(config.langue,"Profils rapides · aperçu uniquement","Quick profiles · preview only")}</span>
    <div class="finish-preset-buttons">
      {#each MATERIAL_FINISH_PRESETS as preset (preset.id)}
        <button type="button" aria-pressed={materialFinishEquals(current,preset.finish)} onclick={() => choosePreset(preset.finish)}>{tr(config.langue,preset.fr,preset.en)}</button>
      {/each}
    </div>
  </div>
  <div class="finish-layout">
    <div class="finish-preview-wrap">
      <label class="finish-material-choice"><span>{tr(config.langue,"Matériau de l’aperçu","Preview material")}</span><select class="gd-native-select" bind:value={previewChoice}>
        <option value="auto">{tr(config.langue,"Automatique","Automatic")} · {MATERIALS.find(m => m.id === (global === "classic" ? "crystal" : global))?.label}</option>
        {#each MATERIALS as material (material.id)}{#if material.id !== "classic"}<option value={material.id}>{material.label}</option>{/if}{/each}
      </select></label>
      <button type="button" class="finish-compare" aria-pressed={dirty && compareApplied} disabled={!dirty} onclick={() => { compareApplied = !compareApplied; }}>{tr(config.langue,"Comparer aux réglages actifs","Compare with active settings")}</button>
      <span class="finish-caption">{dirty ? (compareApplied ? tr(config.langue,"Avant · réglages actifs","Before · active settings") : tr(config.langue,"Après · aperçu local","After · local preview")) : tr(config.langue,"Aperçu des réglages actifs","Preview of active settings")} · {MATERIALS.find(m => m.id === preview)?.label}</span>
      <div class="glass finish-preview" data-gd-material-sample={preview} style={previewStyle} aria-hidden="true">
        <svg viewBox="0 0 24 24" width="34" height="34" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"><path d="M3 8 7 3h10l4 5-9 13Z M3 8h18M7 3l5 18 5-18"/></svg>
        <strong>Crystal Evolution</strong><span class="finish-line"></span><span class="finish-line short"></span><span class="finish-preview-progress"><span></span></span><span class="finish-control">{tr(config.langue,"Aperçu","Preview")}</span>
      </div>
      <dl class="finish-readout" aria-label={tr(config.langue,"Valeurs de l’aperçu affiché","Displayed preview values")}>
        {#each FINISH_KEYS as key (key)}
          <div class="finish-readout-item" data-changed={previewFinish[key] !== saved[key]}><dt>{tr(config.langue,labels[key][0],labels[key][1])}</dt><dd>{previewFinish[key]} %</dd></div>
        {/each}
      </dl>
      {#if global === "classic"}<p>{tr(config.langue,"Classic reste inchangé. Seules les surfaces non Classic utilisent les finitions.","Classic stays unchanged. Only non-Classic surfaces use the finishes.")}</p>{/if}
    </div>
    <div class="finish-fields">
      {#each FINISH_KEYS as key (key)}
        <div class="finish-field">
          <label><span>{tr(config.langue,labels[key][0],labels[key][1])}<b class="finish-value">{current[key]} %</b></span><input type="range" min="0" max="100" step="1" value={current[key]} style:--finish-fill={`${current[key]}%`} oninput={e => { editDraft({ ...current, [key]: e.currentTarget.valueAsNumber }); }} /></label>
          <div class="finish-field-detail"><span>{tr(config.langue,"Actif","Active")} : {saved[key]} % {#if current[key] !== saved[key]}<b class="finish-delta">({current[key] > saved[key] ? "+" : ""}{current[key] - saved[key]} pts)</b>{/if}</span><button type="button" class="finish-restore" aria-label={`${tr(config.langue,"Rétablir","Restore")} · ${tr(config.langue,labels[key][0],labels[key][1])}`} disabled={current[key] === saved[key]} onclick={() => restoreField(key)}><svg aria-hidden="true" viewBox="0 0 16 16" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7a5 5 0 1 1 1 4M3 3v4h4"/></svg>{tr(config.langue,"Rétablir","Restore")}</button></div>
        </div>
      {/each}
    </div>
  </div>
  <div class="finish-actions">
    <button type="button" onclick={() => choosePreset(MATERIAL_FINISH_DEFAULT)} disabled={isDefaultMaterialFinish(current)}>{tr(config.langue,"Valeurs d’origine","Original values")}</button>
    <button type="button" onclick={cancelPreview} disabled={!dirty}>{tr(config.langue,"Annuler l’aperçu","Cancel preview")}</button>
    <button type="button" class="finish-apply" onclick={apply} disabled={!dirty}>{tr(config.langue,"Appliquer les finitions","Apply finishes")}</button>
  </div>
</section>
<style>
  .gd-finish-studio { min-width:0; border:1px solid var(--border); border-radius:14px; padding:clamp(10px,2vw,18px); display:grid; gap:12px; background:var(--card); }
  .finish-title,.finish-actions,.finish-field label > span { display:flex; flex-wrap:wrap; align-items:center; justify-content:space-between; gap:8px; min-width:0; }
  h4,p { margin:0; overflow-wrap:anywhere; } h4 { font-size:1rem; } p,.finish-state,.finish-caption { font-size:.8rem; color:var(--studio-muted,var(--muted)); }
  .finish-layout { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,230px),1fr)); gap:16px; }
  .finish-preview-wrap,.finish-fields,.finish-presets,.finish-material-choice { display:grid; align-content:start; gap:10px; min-width:0; }
  .finish-preview { display:grid; gap:10px; padding:16px; min-width:0; color:var(--studio-text,var(--text)); }
  .finish-preview svg { color:var(--studio-ink,var(--accent)); }
  .finish-line { height:5px; background:var(--muted); opacity:.5; border-radius:5px; width:85%; } .finish-line.short { width:55%; }
  .finish-control { padding:8px; text-align:center; border:1px solid var(--border); border-radius:8px; background:var(--input); font-size:.85rem; }
  .finish-field { min-width:0; display:grid; gap:7px; font-size:.85rem; overflow-wrap:anywhere; }
  .finish-field input { width:100%; min-width:0; max-width:100%; accent-color:var(--accent); margin:0; }
  .finish-actions { justify-content:flex-end; } .finish-actions button,.finish-preset-buttons button,.finish-compare { min-width:0; max-width:100%; padding:9px 12px; border-radius:9px; border:1px solid var(--border); background:var(--input); color:var(--studio-text,var(--text)); font:inherit; font-size:.85rem; overflow-wrap:anywhere; }
  .finish-actions .finish-apply { background:var(--accent); color:var(--on-accent); }
  .finish-actions button:disabled,.finish-compare:disabled { opacity:.55; cursor:not-allowed; }
  :is(button,input,select):focus-visible { outline:2px solid var(--studio-outline,var(--accent)); outline-offset:2px; }
  @media(forced-colors:active) { .gd-finish-studio,.finish-preview,.finish-control,.finish-actions button,.finish-preset-buttons button,.finish-compare { border:1px solid ButtonText; background:Canvas; color:CanvasText; box-shadow:none; } .finish-actions button:disabled,.finish-compare:disabled { opacity:1; border:1px dashed GrayText; color:GrayText; } :is(button,input,select):focus-visible { outline-color:Highlight; } }
  /* B12 — native range semantics, static material detail, no animated slider. */
  .finish-state { border:1px solid var(--border); border-radius:999px; padding:4px 9px; }
  .finish-state[data-dirty="true"] { border-color:var(--studio-outline,var(--accent)); color:var(--studio-ink,var(--accent)); }
  .finish-fields { gap:8px; }
  .finish-field { padding:10px 12px; border:1px solid var(--border); border-radius:10px; background:var(--gd-material-panel,var(--card)); }
  .finish-value { font-variant-numeric:tabular-nums; min-width:5ch; text-align:end; color:var(--studio-ink,var(--accent)); }
  .finish-preview-progress { height:9px; border:1px solid var(--border); border-radius:999px; overflow:hidden; background:var(--input); }
  .finish-preview-progress > span { display:block; height:100%; width:62%; border-radius:inherit; background:var(--accent); box-shadow:inset 0 1px color-mix(in srgb,var(--on-accent) 24%,transparent); }
  @media (forced-colors:none) {
    .finish-field input { appearance:none; -webkit-appearance:none; height:28px; background:transparent; cursor:pointer; }
    .finish-field input::-webkit-slider-runnable-track { height:8px; border-radius:999px; background:linear-gradient(to right,var(--accent) 0 var(--finish-fill,0%),var(--input) var(--finish-fill,0%) 100%); border:1px solid var(--border); }
    .finish-field input::-webkit-slider-thumb { appearance:none; -webkit-appearance:none; width:19px; height:19px; margin-top:-6.5px; border-radius:50%; background:var(--card); border:2px solid var(--accent); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 20%,transparent),0 1px 3px #00000030; }
  }
  @media (max-width:380px) { .finish-field { padding:8px; } }
  @media (forced-colors:active) { .finish-field,.finish-state,.finish-preview-progress { border-color:CanvasText; background:Canvas; color:CanvasText; } .finish-value,.finish-state[data-dirty="true"] { color:CanvasText; } .finish-preview-progress > span { background:Highlight; forced-color-adjust:none; box-shadow:none; } }
  /* Q30 — local comparison and profiles, one static preview only. */
  .finish-material-choice { font-size:.8rem; }
  .finish-material-choice select { width:100%; min-width:0; max-width:100%; min-height:40px; font:inherit; }
  .finish-preset-buttons { display:flex; flex-wrap:wrap; gap:8px; }
  .finish-preset-buttons button { flex:1 1 100px; min-height:40px; }
  .finish-compare { min-height:40px; }
  .finish-preset-buttons button[aria-pressed="true"],.finish-compare[aria-pressed="true"] { border-color:var(--studio-outline,var(--accent)); box-shadow:inset 0 0 0 1px var(--studio-outline,var(--accent)); color:var(--studio-ink,var(--accent)); }
  @media(forced-colors:active) { .finish-preset-buttons button[aria-pressed="true"],.finish-compare[aria-pressed="true"] { outline:2px solid Highlight; box-shadow:none; color:CanvasText; } .finish-compare:disabled { opacity:1; color:GrayText; border:1px dashed GrayText; } }
  /* Comfortable native controls, no new animation. */
  .finish-actions button { min-height:40px; }
  .finish-field label { display:grid; gap:7px; min-width:0; }
  .finish-field-detail { display:flex; flex-wrap:wrap; align-items:center; justify-content:space-between; gap:5px 10px; font-size:.75rem; color:var(--studio-muted,var(--muted)); }
  .finish-delta { color:var(--studio-ink,var(--accent)); font-variant-numeric:tabular-nums; white-space:nowrap; }
  .finish-restore { display:inline-flex; align-items:center; gap:4px; min-height:32px; max-width:100%; padding:4px 8px; border:1px solid var(--border); border-radius:7px; background:var(--input); color:var(--studio-text,var(--text)); font:inherit; }
  .finish-restore:disabled { opacity:.55; cursor:not-allowed; }
  @media(forced-colors:active) { .finish-delta { color:CanvasText; } .finish-restore { border-color:ButtonText; color:ButtonText; background:ButtonFace; } .finish-restore:disabled { opacity:1; border:1px dashed GrayText; color:GrayText; } }
  .finish-field input { min-height:32px; }
  .finish-field label > span { gap:4px 12px; }
  @media(max-width:480px) { .finish-actions button { flex:1 1 100%; } }
  /* Q47 — a static readout follows the actual preview, not the editor draft. */
  .finish-change-count { font-variant-numeric:tabular-nums; color:var(--studio-ink,var(--accent)); }
  .finish-readout { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); gap:6px; margin:0; min-width:0; }
  .finish-readout-item { min-width:0; display:grid; align-content:start; gap:4px; padding:8px; border:1px solid var(--border); border-radius:9px; background:var(--input); }
  .finish-readout-item[data-changed="true"] { border-color:var(--studio-outline,var(--accent)); }
  .finish-readout dt { font-size:.72rem; color:var(--studio-muted,var(--muted)); overflow-wrap:anywhere; }
  .finish-readout dd { margin:0; font-size:.95rem; font-weight:650; color:var(--studio-text,var(--text)); font-variant-numeric:tabular-nums; }
  @media(forced-colors:active) { .finish-change-count,.finish-readout dt,.finish-readout dd { color:CanvasText; } .finish-readout-item { border-color:CanvasText; background:Canvas; } .finish-readout-item[data-changed="true"] { border-color:Highlight; } }
</style>
