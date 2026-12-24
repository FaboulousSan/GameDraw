<script lang="ts">
  import { modalWindowDrag } from "./native-modal-drag";
  import { importModal } from "./import-modal.mjs";
  import { drawResultMotion } from "./theme-motion.mjs";
  import { BookOpen, CheckCircle2, Download, X } from "@lucide/svelte";
  import { PACKS_INCLUS, nombreDansPack, packsAImporter, type PackInclusId } from "./catalogues-complets";
  import { tr } from "./i18n";
  import type { AppConfig, Platform } from "./types";
  import { availableIncludedPacks, defaultIncludedPack } from "./platform-visibility";

  let { config, platforms, platformId, onClose, onImport, onSwitchToList }: {
    config: AppConfig;
    platforms: Platform[];
    platformId: string | null;
    onClose: () => void;
    onSwitchToList?: () => void;
    onImport: (id: PackInclusId) => Promise<{ ajoutes: number; ignores: number }>;
  } = $props();
  let choisi = $state<PackInclusId | null>(null);
  let enCours = $state(false);
  let erreur = $state<string | null>(null);
  let bilan = $state<{ ajoutes: number; ignores: number } | null>(null);
  const availableIds = $derived(availableIncludedPacks(platforms));
  const disponibles = $derived([
    ...PACKS_INCLUS.map((p) => ({ id: p.id as PackInclusId, titre: p.titre, total: p.lignes.length })),
    { id: "tous" as PackInclusId, titre: "PC + Switch 1 et 2", total: nombreDansPack("tous") },
  ].filter(pack => availableIds.includes(pack.id)));
  const selection = $derived(choisi && availableIds.includes(choisi) ? choisi : defaultIncludedPack(availableIds, platformId));
  const packSelectionne = $derived(selection ? packsAImporter(selection) : []);
  function fermer() { if (!enCours) onClose(); }
  async function importer() {
    if (enCours || bilan || !selection) return;
    enCours = true;
    erreur = null;
    try { bilan = await onImport(selection); }
    catch (e) { erreur = String(e); }
    finally { enCours = false; }
  }
</script>

<dialog class="gd-import-dialog gd-import-catalogue" use:importModal={fermer} aria-labelledby="listes-titre" aria-busy={enCours}>
  <div class="gd-import-content">
    <header class="gd-import-heading" use:modalWindowDrag>
      <span class="gd-import-emblem"><svg viewBox="0 0 56 56" aria-hidden="true"><circle cx="28" cy="28" r="24" fill="none" stroke="currentColor" stroke-dasharray="2 5"/><path d="M28 4a24 24 0 0 1 24 24" stroke="currentColor" fill="none" stroke-width="2" stroke-linecap="round"/></svg><BookOpen size={23}/></span>
      <div>
        <h2 id="listes-titre">{tr(config.langue, "Listes de jeux fournies", "Included game lists")}</h2>
        <p>{tr(config.langue, "Importez directement les listes présentes dans le projet, même depuis l'application installée.", "Import bundled game lists directly, even from the installed app.")}</p>
      </div>
      <button class="gd-import-close gd-dialog-close" onclick={fermer} disabled={enCours} aria-label={tr(config.langue, "Fermer", "Close")}><X size={18}/></button>
    </header>
    {#if bilan}
      <div class="bilan-liste" role="status">
        <span class="gd-import-emblem gd-import-success-icon"><svg viewBox="0 0 56 56" use:drawResultMotion={true} aria-hidden="true"><circle data-result-ring cx="28" cy="28" r="24" pathLength="1" stroke-dasharray="1" stroke="currentColor" stroke-width="2" fill="none" transform="rotate(-90 28 28)"/></svg><CheckCircle2 size={25}/></span>
        <strong>{tr(config.langue, "Import terminé !", "Import complete!")}</strong>
        <span>{bilan.ajoutes} {tr(config.langue, "jeu(x) ajoutés", "games added")} · {bilan.ignores} {tr(config.langue, "déjà présents/ignorés", "already present/skipped")}</span>
        <small>{tr(config.langue, "Tes jeux existants n'ont pas été modifiés. Les nouveaux jeux sont disponibles dans leurs bibliothèques respectives.", "Your existing games were not modified. New games are in their respective libraries.")}</small>
      </div>
    {:else}
      {#if onSwitchToList}<button type="button" class="secondaire-liste" disabled={enCours} onclick={onSwitchToList}>{tr(config.langue, "Importer mon fichier TXT / CSV", "Import my TXT / CSV file")}</button>{/if}
      <div class="choix-liste" role="group" aria-label={tr(config.langue, "Choisir une liste", "Choose a list")}>
        {#each disponibles as pack (pack.id)}
          <button class:actif={selection === pack.id} aria-pressed={selection === pack.id} disabled={enCours} onclick={() => { if (!enCours) choisi = pack.id; }}>
            <span>{pack.titre}</span><strong>{pack.total} {tr(config.langue, "jeux", "games")}</strong>
          </button>
        {/each}
      </div>
      {#if selection}
      <p class="details-liste">{tr(config.langue, "Destination", "Destination")} : {packSelectionne.map((p) => p.plateforme === "pc" ? "PC" : "Switch").join(" + ")}. {#if packSelectionne.some(p => p.plateforme === "switch")}{tr(config.langue, "Les tags Switch 1 / Switch 2 sont conservés.", "Switch 1 / Switch 2 tags are preserved.")}{/if}</p>
      <div class="aperçu-liste">
        <small>{tr(config.langue, "Exemples inclus", "Included examples")}</small>
        {#each packSelectionne.flatMap((p) => p.lignes.slice(0, 3)) as ligne}
          <span>• {ligne.nom}</span>
        {/each}
      </div>
      {:else}<p class="details-liste">{tr(config.langue, "Aucun catalogue fourni pour tes plateformes actives. Tu peux modifier Mes plateformes ou importer ton propre fichier.", "No bundled catalog for your active platforms. Change My platforms or import your own file.")}</p>{/if}
      <p class="notice-liste">{tr(config.langue, "Listes de découverte non exhaustives. Pas de téléchargement, pas de remplacement et aucun ajout automatique sans confirmation.", "Non-exhaustive starter lists. No download, no replacement, and nothing is added without confirmation.")}</p>
      {#if erreur}<p class="erreur-liste" role="alert">{erreur}</p>{/if}
    {/if}
    <footer>
      {#if bilan}
        <button class="principal-liste gd-glossy-primary" onclick={fermer}>{tr(config.langue, "Terminer", "Done")}</button>
      {:else}
        <button class="secondaire-liste" onclick={fermer} disabled={enCours}>{tr(config.langue, "Annuler", "Cancel")}</button>
        <button class="principal-liste gd-glossy-primary" onclick={importer} disabled={enCours || !selection}><Download size={16}/>{enCours ? tr(config.langue, "Import en cours…", "Importing…") : tr(config.langue, `Ajouter ${(selection ? nombreDansPack(selection) : 0)} jeux`, `Add ${(selection ? nombreDansPack(selection) : 0)} games`)}</button>
      {/if}
    </footer>
  </div>
</dialog>

<style>
  .choix-liste { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); gap:8px; }
  .choix-liste button { padding:12px; border:1px solid var(--border); background:var(--input); color:var(--text); border-radius:12px; display:flex; justify-content:space-between; align-items:center; gap:10px; cursor:pointer; text-align:left; font-family:var(--font-body); }
  .choix-liste button:hover:not(:disabled), .choix-liste button.actif { border-color:var(--accent); background:color-mix(in srgb,var(--accent) 12%,var(--card)); }
  .choix-liste button:disabled { cursor:wait; opacity:.65; }
  .choix-liste button span { min-width:0; overflow-wrap:anywhere; }
  .choix-liste button strong { color:var(--studio-ink,var(--accent)); white-space:nowrap; font-size:.78rem; }
  .choix-liste button:last-child { grid-column:1/-1; }
  .details-liste,.notice-liste { color:var(--muted); font-size:.83rem; line-height:1.5; margin:0; }
  .aperçu-liste { display:grid; gap:5px; background:color-mix(in srgb,var(--input) 70%,transparent); padding:12px 14px; border-radius:10px; font-size:.86rem; }
  .aperçu-liste small { color:var(--muted); margin-bottom:2px; }
  .erreur-liste { color:var(--studio-danger-ink,var(--danger)); margin:0; overflow-wrap:anywhere; }
  footer { display:flex; justify-content:flex-end; gap:10px; flex-wrap:wrap; }
  footer button { border-radius:10px; padding:10px 14px; font-family:var(--font-body); cursor:pointer; font-weight:600; }
  .principal-liste { background:var(--accent); border:1px solid var(--accent); color:var(--on-accent); display:flex; gap:8px; align-items:center; }
  .secondaire-liste { padding:10px 14px; border-radius:10px; background:var(--input); color:var(--text); border:1px solid var(--border); }
  footer button:disabled { opacity:.5; cursor:wait; }
  .bilan-liste { display:grid; justify-items:center; gap:8px; text-align:center; padding:20px 12px; color:var(--success); }
  .bilan-liste span { color:var(--text); }
  .bilan-liste small { color:var(--muted); line-height:1.4; }
  @media(max-width:540px) { .choix-liste{ grid-template-columns:1fr; } .choix-liste button:last-child{grid-column:auto;} }
  @media(prefers-reduced-motion:reduce) { * { transition:none !important; } }
</style>
