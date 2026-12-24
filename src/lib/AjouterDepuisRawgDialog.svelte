<script lang="ts">
  import { modalWindowDrag } from "./native-modal-drag";
  import { onDestroy } from "svelte";
  import { importModal } from "./import-modal.mjs";
  import { drawResultMotion } from "./theme-motion.mjs";
  import CoverImage from "./CoverImage.svelte";
  import { X, Search, Loader2, Check } from "@lucide/svelte";
  import { api, type RawgGame } from "./api";
  import { langueApp, tr } from "./i18n";

  let {
    rawgApiKey,
    onAjouter,
    onClose,
  }: {
    rawgApiKey: string;
    onAjouter: (nom: string, coverUrl: string | null) => Promise<string | null>;
    onClose: () => void;
  } = $props();
  let recherche = $state("");
  let resultats = $state<RawgGame[] | null>(null);
  let enCours = $state(false);
  let saving = $state(false);
  let erreur = $state<string | null>(null);
  let succes = $state(false);
  let nonConfirme = $state(false);
  let avertissement = $state<string | null>(null);
  let disposed = false;
  onDestroy(() => { disposed = true; });
  function close() { if (!saving && !disposed) { disposed = true; onClose(); } }
  function clearResults() { if (!enCours && !saving && !succes && !nonConfirme) { resultats = null; erreur = null; } }
  async function rechercher() {
    const query = recherche.trim();
    if (!query || disposed || enCours || saving || succes || nonConfirme || !rawgApiKey.trim()) return;
    enCours = true;
    erreur = null;
    resultats = null;
    try {
      const rows = await api.rawgSearch(rawgApiKey, query);
      if (!disposed) resultats = [...new Map(rows.map(r => [r.id, r])).values()];
    } catch {
      if (!disposed) erreur = tr($langueApp, "Recherche impossible. Vérifie la connexion et les paramètres.", "Search failed. Check your connection and settings.");
    } finally { if (!disposed) enCours = false; }
  }
  async function choisir(r: RawgGame) {
    if (disposed || enCours || saving || succes || nonConfirme || !resultats?.includes(r)) return;
    saving = true;
    erreur = null;
    try {
      const warning = await onAjouter(r.nom, r.coverUrl);
      if (!disposed) { avertissement = warning; succes = true; }
    } catch {
      // A lost IPC reply may hide a committed write. Do not retry blindly.
      if (!disposed) { nonConfirme = true; resultats = null; erreur = tr($langueApp, "Ajout non confirmé. Ferme cette fenêtre, redémarre GameDraw et vérifie la bibliothèque avant de réessayer.", "Add not confirmed. Close this window, restart GameDraw and check the library before retrying."); }
    } finally { if (!disposed) saving = false; }
  }
</script>
<dialog class="gd-import-dialog" use:importModal={close} aria-labelledby="rawg-add-title" aria-busy={saving || enCours}>
  <div class="gd-import-content">
    <header class="gd-import-heading" use:modalWindowDrag>
      <span class="gd-import-emblem"><svg viewBox="0 0 56 56" aria-hidden="true"><circle cx="28" cy="28" r="24" fill="none" stroke="currentColor" stroke-dasharray="2 5"/><path d="M28 4a24 24 0 0 1 24 24" stroke="currentColor" fill="none" stroke-width="2" stroke-linecap="round"/></svg><Search size={23}/></span>
      <div><h2 id="rawg-add-title">{tr($langueApp, "Ajouter depuis RAWG", "Add from RAWG")}</h2><p>{tr($langueApp, "Bibliothèque · recherche de jeux", "Library · game search")}</p></div>
      <button class="gd-import-close gd-dialog-close" onclick={close} disabled={saving} aria-label={tr($langueApp, "Fermer", "Close")}><X size={18}/></button>
    </header>
    {#if succes}
      <div class="gd-import-success search-feedback" role="status">
        <span class="gd-import-emblem gd-import-success-icon"><svg viewBox="0 0 56 56" use:drawResultMotion={true} aria-hidden="true"><circle data-result-ring cx="28" cy="28" r="24" pathLength="1" stroke-dasharray="1" stroke="currentColor" stroke-width="2" fill="none" transform="rotate(-90 28 28)"/></svg><Check size={25}/></span>
        <strong>{tr($langueApp, "Jeu ajouté", "Game added")}</strong>
        {#if avertissement}<p class="aide">{avertissement}</p>{/if}
      </div>
      <button class="btn-chercher gd-glossy-primary" onclick={close}>{tr($langueApp, "Terminer", "Done")}</button>
    {:else}
      {#if !rawgApiKey.trim()}
        <p class="aide">{tr($langueApp, "Renseigne ta clé API RAWG dans Options → Connexion.", "Enter your RAWG API key in Settings → Connections.")}</p>
      {:else}
      <p class="aide">{tr($langueApp, "Recherche RAWG (toutes plateformes). Sélectionne un jeu pour l’ajouter à la bibliothèque active.", "Search RAWG (all platforms). Select a game to add it to the active library.")}</p>
      <div class="recherche">
        <input type="text" aria-label={tr($langueApp, "Nom du jeu", "Game name")} placeholder={tr($langueApp, "Nom du jeu à chercher…", "Game name to search…")} bind:value={recherche} oninput={clearResults} disabled={enCours || saving || nonConfirme} onkeydown={(e) => { if (e.key === "Enter" && !e.isComposing) { e.preventDefault(); void rechercher(); } }}/>
        <button class="btn-chercher gd-glossy-primary" onclick={rechercher} disabled={enCours || saving || nonConfirme || !recherche.trim()} aria-label={tr($langueApp, "Rechercher", "Search")}>
          {#if enCours}<Loader2 size={18} class="search-spin" />{:else}<Search size={18}/>{/if}
        </button>
      </div>
      {#if saving}<p class="aide" role="status">{tr($langueApp, "Enregistrement du jeu et de sa jaquette…", "Saving game and cover…")}</p>{:else if enCours}<p class="aide" role="status">{tr($langueApp, "Recherche en cours…", "Searching…")}</p>{/if}
      {#if erreur}<p class="erreur" role="alert">{erreur}</p>{/if}
      {#if resultats}
        <p class="aide" role="status">{resultats.length} {tr($langueApp, "résultat(s)", "result(s)")}</p>
        <div class="resultats">
          {#each resultats as r (r.id)}
            <button class="resultat" disabled={saving || enCours} onclick={() => choisir(r)}>
              <CoverImage path={r.coverUrl} alt={r.nom} variant="preview" />
              <span>{r.nom}</span>
            </button>
          {/each}
          {#if resultats.length === 0}<p class="aide">{tr($langueApp, "Aucun résultat.", "No results.")}</p>{/if}
        </div>
      {/if}
      {/if}
    {/if}
  </div>
</dialog>

<style>
  .aide,.erreur { color:var(--studio-muted,var(--muted)); font-size:.83rem; margin:0; overflow-wrap:anywhere; }
  .erreur { color:var(--studio-danger-ink,var(--danger)); }
  .recherche { display:flex; gap:8px; min-width:0; }
  .recherche input { flex:1; width:0; min-width:0; min-height:40px; background:var(--input); color:var(--studio-text,var(--text)); border:1px solid var(--border); border-radius:10px; padding:8px 10px; font:inherit; font-size:.88rem; }
  .recherche input::placeholder { color:var(--studio-muted,var(--muted)); opacity:1; }
  .btn-chercher { display:grid; place-items:center; flex:none; padding:8px 14px; border:1px solid var(--border); border-radius:10px; cursor:pointer; font-weight:600; }
  .btn-chercher:disabled,.resultat:disabled { opacity:.55; cursor:not-allowed; }
  .resultats { display:grid; gap:6px; min-width:0; max-height:min(320px,45dvh); overflow:auto; padding:3px; overscroll-behavior:contain; }
  .resultat { display:flex; align-items:center; gap:10px; min-width:0; width:100%; text-align:left; background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--input))); border:1px solid var(--border); border-radius:10px; padding:7px 10px; color:var(--studio-text,var(--text)); font:inherit; font-size:.85rem; cursor:pointer; transition:border-color 150ms ease,background-color 150ms ease; }
  .resultat:hover:not(:disabled) { border-color:var(--studio-outline,var(--accent)); }
  .resultat span { min-width:0; overflow-wrap:anywhere; }
  .resultat :global(.gamedraw-cover-image) { width:32px; height:44px; object-fit: contain; object-position:center center; border-radius:4px; flex-shrink:0; }
  .search-feedback { display:grid; justify-items:center; gap:10px; text-align:center; padding:16px; border:1px solid var(--border); border-radius:12px; background:var(--input); }
  .recherche :global(.search-spin) { animation:catalogue-search-spin .6s linear infinite; }
  @keyframes catalogue-search-spin { to { transform:rotate(360deg); } }
  @media (prefers-reduced-motion:reduce),(forced-colors:active) { .recherche :global(.search-spin) { animation:none; } .resultat { transition:none; } }
  @media (forced-colors:active) { .resultat,.recherche input,.search-feedback { border-color:ButtonText; } }
</style>
