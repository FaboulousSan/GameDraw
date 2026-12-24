<script lang="ts">
  import { onDestroy } from "svelte";
  import { motionEntrance } from "./ui-motion";
  import { createLatestSearch } from "./latest-search.mjs";
  import LibraryPager from "./LibraryPager.svelte";
  import { clampLibraryPage, libraryPage } from "./library-page.mjs";
  import CoverImage from "./CoverImage.svelte";
  import { Search, Loader2, X, ChevronRight, SearchX, TriangleAlert, Layers, RotateCw } from "@lucide/svelte";
  import type { Platform } from "./types";
  import { api } from "./api";
  import { scanGlobalLibraries, type GlobalSearchProgress, type GlobalSearchResult } from "./global-search.mjs";
  import { langueApp, tr } from "./i18n";

  let {
    platforms,
    onOuvrirJeu,
  }: {
    platforms: Platform[];
    onOuvrirJeu: (platformId: string, gameId: string) => void;
  } = $props();

  let recherche = $state("");
  let searchInput = $state<HTMLInputElement>();
  let enCours = $state(false);
  let composing = $state(false);
  let lastSubmitted = "";
  let resultats = $state<GlobalSearchResult[] | null>(null);
  let progress = $state<GlobalSearchProgress | null>(null);
  let erreur = $state<string | null>(null);
  let requestedPage = $state(0);
  let pageAnchor = $state<HTMLDivElement>();
  const pageInfo = $derived(libraryPage(resultats ?? [], requestedPage));
  function goPage(index: number, fromBottom = false) {
    requestedPage = clampLibraryPage((resultats ?? []).length, index);
    if (fromBottom) {
      pageAnchor?.querySelector("select")?.focus({ preventScroll: true });
      pageAnchor?.scrollIntoView({ block: "start", behavior: "auto" });
    }
  }
  const search = createLatestSearch<GlobalSearchResult[]>({
    scan: (q, current) => scanGlobalLibraries(platforms, q, {
      load: id => api.loadGames(id), current,
      progress: value => { progress = value; },
    }),
    publish: value => { resultats = value; },
    fail: error => { erreur = String(error); },
    busy: active => { enCours = active; },
  });
  function submitSearch(query: string) {
    lastSubmitted = query;
    erreur = null;
    progress = null;
    requestedPage = 0;
    resultats = null;
    search.submit(query);
  }
  function beginComposition() {
    if (composing) return;
    composing = true;
    // Invalidate pending and in-flight generations without reading partial IME text.
    submitSearch("");
  }
  function endComposition(event: CompositionEvent) {
    if (!composing) return;
    composing = false;
    const value = (event.currentTarget as HTMLInputElement).value;
    if (value !== lastSubmitted) submitSearch(value);
  }
  function surSaisie(event: Event) {
    if ((event as InputEvent).isComposing) { beginComposition(); return; }
    if (composing) return;
    const value = (event.currentTarget as HTMLInputElement).value;
    // Some browsers emit a final input after compositionend. Do not restart it.
    if (value !== lastSubmitted) submitSearch(value);
  }
  function clearSearch() { composing = false; recherche = ""; submitSearch(""); searchInput?.focus(); }
  function retrySearch() { searchInput?.focus(); submitSearch(recherche); }
  onDestroy(() => search.dispose());
</script>

<section class="recherche-globale" aria-label={tr($langueApp, "Recherche globale", "Global search")}>
  <header class="search-hero">
    <span class="search-emblem gd-emblem" aria-hidden="true"><Search size={25} strokeWidth={1.8} /></span>
    <div class="search-intro">
      <p class="eyebrow">GameDraw · {tr($langueApp, "Bibliothèque", "Library")}</p>
      <h2>{tr($langueApp, "Recherche globale", "Global search")}</h2>
      <p>{tr($langueApp, "Retrouve tes jeux, toutes plateformes actives confondues.", "Find your games across all active platforms.")}</p>
    </div>
  </header>
  <div class="barre-recherche">
    <Search size={18} strokeWidth={2.2} />
    <input
      type="text"
      aria-label={tr($langueApp, "Nom du jeu", "Game name")}
      placeholder={tr($langueApp, "Chercher un jeu…", "Search for a game…")}
      bind:this={searchInput}
      bind:value={recherche}
      oninput={surSaisie}
      oncompositionstart={beginComposition}
      oncompositionend={endComposition}
    />
    {#if enCours}<span class="search-spinner"><Loader2 size={16} strokeWidth={2.2} class="spin" /></span>{/if}
    {#if recherche}<button class="clear-search" type="button" onclick={clearSearch} aria-label={tr($langueApp, "Effacer la recherche", "Clear search")}><X size={17} /></button>{/if}
  </div>

  {#if erreur}
    <div class="search-state error-state" role="alert"><span class="state-emblem"><TriangleAlert size={25} /></span><strong>{tr($langueApp, "Recherche interrompue", "Search interrupted")}</strong><p class="erreur">{erreur}</p><button class="retry-search" type="button" onclick={retrySearch}><RotateCw size={15}/>{tr($langueApp, "Réessayer", "Retry")}</button></div>
  {:else if enCours}
    <div class="search-state">
      <div class="search-live" role="status">
        <span class="state-emblem"><Search size={25}/></span>
        <strong>{tr($langueApp, "Recherche en cours…", "Searching…")}</strong>
        {#if progress && progress.total > 0}
          <div class="search-progress">
            <div class="search-progress-label"><span>{tr($langueApp, "Bibliothèques analysées", "Libraries scanned")}</span><strong>{progress.completed} / {progress.total}</strong></div>
            <progress max={progress.total} value={progress.completed} aria-label={tr($langueApp, "Bibliothèques analysées", "Libraries scanned")}></progress>
            {#if progress.platform !== null}<p class="placeholder-txt">{tr($langueApp, "Lecture :", "Reading:")} {progress.platform}</p>{/if}
          </div>
        {:else}
          <p class="placeholder-txt">{tr($langueApp, "Préparation de la recherche…", "Preparing search…")}</p>
        {/if}
      </div>
      <button class="retry-search" type="button" onclick={clearSearch}><X size={15} aria-hidden="true"/>{tr($langueApp, "Annuler la recherche", "Cancel search")}</button>
    </div>
  {:else if composing}
    <div class="search-state" role="status"><span class="state-emblem"><Search size={25}/></span><strong>{tr($langueApp, "Saisie en cours", "Composing text")}</strong><p class="placeholder-txt">{tr($langueApp, "Valide le texte pour lancer la recherche.", "Confirm the text to start searching.")}</p></div>
  {:else if resultats === null}
    <div class="search-state"><span class="state-emblem"><Search size={25}/></span><strong>{tr($langueApp, "Retrouve ta prochaine aventure", "Find your next adventure")}</strong><p class="placeholder-txt">{tr($langueApp, "Tape au moins un caractère pour chercher dans toutes les plateformes actives.", "Type at least one character to search across all active platforms.")}</p></div>
  {:else if resultats.length === 0}
    <div class="search-state" role="status"><span class="state-emblem"><SearchX size={25}/></span><strong>{tr($langueApp, "Aucun résultat", "No results")}</strong><p class="placeholder-txt">{$langueApp === "en" ? `No game matches “${recherche}”.` : `Aucun jeu ne correspond à « ${recherche} ».`}</p><button type="button" class="gd-empty-action" onclick={clearSearch}><X size={16} aria-hidden="true"/>{tr($langueApp, "Effacer la recherche", "Clear search")}</button></div>
  {:else}
    {#if pageInfo.pages > 1}
      <div bind:this={pageAnchor}><LibraryPager info={pageInfo} langue={$langueApp} onPage={goPage} /></div>
    {/if}
    <div class="search-summary" role="status"><span class="summary-emblem"><Layers size={17}/></span><strong>{resultats.length}</strong><span>{tr($langueApp, "résultat(s)", "result(s)")}</span></div>
    <div class="liste-resultats" use:motionEntrance>
      {#each pageInfo.items as r (JSON.stringify([r.platformId, r.gameId]))}
        <button class="ligne-resultat" onclick={() => onOuvrirJeu(r.platformId, r.gameId)}>
          <div class="cover-mini">
            <CoverImage path={r.cover} alt={r.nom} variant="preview" finish="preference" />
          </div>
          <span class="result-copy"><span class="nom-resultat">{r.nom}</span><span class="etiquette-plateforme">{r.platformNom}</span></span>
          <span class="result-chevron" aria-hidden="true"><ChevronRight size={17} /></span>
        </button>
      {/each}
    </div>
    {#if pageInfo.pages > 1}<LibraryPager info={pageInfo} langue={$langueApp} bottom onPage={(i) => goPage(i, true)} />{/if}
  {/if}
</section>

<style>
  .recherche-globale { display:flex; flex-direction:column; gap:var(--space-3); min-width:0; }
  .search-hero { display:flex; align-items:center; gap:14px; padding:20px; min-width:0; border:1px solid var(--border); border-radius:var(--radius); background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 10%,transparent),0 8px 22px var(--studio-shadow,#0002); }
  .search-emblem { display:grid; place-items:center; flex:0 0 52px; height:52px; border-radius:16px; background:var(--accent); color:var(--on-accent); box-shadow:inset 0 1px #fff3; }
  .search-intro { min-width:0; }
  .search-intro .eyebrow { color:var(--studio-muted,var(--muted)); }
  .search-intro h2 { margin:2px 0; color:var(--studio-text,var(--text)); font-size:1.55rem; line-height:1.1; overflow-wrap:anywhere; }
  .search-intro p:last-child { margin:5px 0 0; font-size:.83rem; color:var(--studio-muted,var(--muted)); overflow-wrap:anywhere; }
  .barre-recherche { display:flex; align-items:center; gap:9px; min-width:0; padding:8px 12px; border:1px solid var(--border); border-radius:var(--radius); background:var(--input); color:var(--studio-muted,var(--muted)); transition:border-color 150ms ease,box-shadow 150ms ease; }
  .barre-recherche:focus-within { border-color:var(--studio-outline,var(--accent)); box-shadow:0 0 0 2px var(--studio-outline,var(--accent)); }
  .barre-recherche input { flex:1; width:0; min-width:0; min-height:32px; background:transparent; border:none; color:var(--studio-text,var(--text)); font:inherit; font-size:.95rem; outline:none; }
  .barre-recherche input::placeholder { color:var(--studio-muted,var(--muted)); opacity:1; }
  .clear-search { display:grid; place-items:center; flex:none; width:32px; height:32px; border-radius:8px; background:var(--card); color:var(--studio-text,var(--text)); }
  .clear-search:hover { background:var(--accent); color:var(--on-accent); }
  .clear-search:focus-visible,.ligne-resultat:focus-visible { outline:2px solid var(--studio-outline,var(--accent)); outline-offset:2px; }
  .search-spinner { display:grid; place-items:center; flex:none; }
  .placeholder-txt,.erreur { text-align:center; font-size:.9rem; color:var(--studio-muted,var(--muted)); overflow-wrap:anywhere; padding:16px 8px; }
  .erreur { color:var(--studio-danger-ink,var(--danger)); }
  .search-summary { font-size:.8rem; font-weight:600; color:var(--studio-muted,var(--muted)); font-variant-numeric:tabular-nums; }
  .liste-resultats { display:grid; gap:8px; min-width:0; }
  .ligne-resultat { display:flex; align-items:center; gap:12px; min-width:0; width:100%; padding:9px 12px; cursor:pointer; text-align:left; border:1px solid var(--border); border-radius:12px; background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 8%,transparent); transition:transform 150ms var(--ui-ease),border-color 150ms ease; }
  .ligne-resultat:hover { transform:translateY(-1px); border-color:var(--studio-outline,var(--accent)); }
  .cover-mini { width:42px; height:56px; border-radius:7px; overflow:hidden; background:var(--input); flex-shrink:0; display:grid; place-items:center; }
  .cover-mini :global(.gamedraw-cover-image) { width:100%; height:100%; object-fit:contain; object-position:center center; }
  .result-copy { flex:1; min-width:0; display:grid; gap:5px; }
  .nom-resultat { font-family:var(--font-body); font-weight:600; font-size:.9rem; color:var(--studio-text,var(--text)); overflow-wrap:anywhere; }
  .etiquette-plateforme { justify-self:start; max-width:100%; background:var(--input); color:var(--studio-ink,var(--text)); border:1px solid var(--border); font-family:var(--font-display); font-weight:600; font-size:.75rem; padding:2px 8px; border-radius:999px; overflow-wrap:anywhere; }
  .result-chevron { display:grid; place-items:center; flex:none; color:var(--studio-muted,var(--muted)); transition:transform 150ms var(--ui-ease); }
  .ligne-resultat:hover .result-chevron { transform:translateX(2px); }
  :global(.spin) { animation:spin .6s linear infinite; }
  @keyframes spin { to { transform:rotate(360deg); } }
  .search-emblem { position:relative; isolation:isolate; border:1px solid color-mix(in srgb,var(--accent) 70%,var(--border)); background:linear-gradient(145deg,color-mix(in srgb,var(--accent) 86%,var(--card)),var(--accent)); }
  .search-state { display:grid; justify-items:center; gap:10px; text-align:center; min-width:0; padding:24px 16px; border:1px solid var(--border); border-radius:var(--radius); background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 10%,transparent); color:var(--studio-text,var(--text)); }
  .state-emblem,.summary-emblem { display:grid; place-items:center; border:1px solid var(--border); background:var(--input); color:var(--studio-text,var(--text)); border-radius:14px; }
  .state-emblem { width:52px; height:52px; outline:1px dashed var(--border); outline-offset:3px; }
  .search-state strong { overflow-wrap:anywhere; }
  .search-state .placeholder-txt,.search-state .erreur { padding:0; margin:0; max-width:100%; }
  .search-live { display:grid; justify-items:center; gap:10px; width:100%; min-width:0; }
  .search-progress { display:grid; gap:8px; width:min(100%, 360px); min-width:0; }
  .search-progress-label { display:flex; flex-wrap:wrap; justify-content:space-between; gap:4px 12px; font-size:.8rem; color:var(--studio-muted,var(--muted)); font-variant-numeric:tabular-nums; }
  .search-progress progress { display:block; width:100%; height:10px; accent-color:var(--accent); }
  .error-state .state-emblem { color:var(--studio-danger-ink,var(--danger)); }
  .retry-search { display:flex; align-items:center; justify-content:center; gap:7px; padding:8px 14px; min-height:38px; border-radius:9px; border:1px solid var(--border); background:var(--input); color:var(--studio-text,var(--text)); cursor:pointer; }
  .retry-search:hover { border-color:var(--accent); }
  .retry-search:focus-visible { outline:2px solid var(--studio-outline,var(--accent)); outline-offset:2px; }
  .search-summary { display:flex; align-items:center; gap:8px; padding:8px 12px; border:1px solid var(--border); border-radius:12px; background:var(--card); }
  .search-summary strong { color:var(--studio-text,var(--text)); font-size:1.15rem; }
  .summary-emblem { width:30px; height:30px; border-radius:9px; }
  .ligne-resultat { position:relative; }
  .ligne-resultat::before { content:""; position:absolute; inset:9px auto 9px 0; width:3px; border-radius:3px; background:var(--accent); opacity:0; pointer-events:none; transition:opacity 150ms ease; }
  .ligne-resultat:hover::before,.ligne-resultat:focus-visible::before { opacity:1; }
  .result-chevron { width:32px; height:32px; border:1px solid var(--border); border-radius:9px; background:var(--input); }
  .ligne-resultat:hover .result-chevron,.ligne-resultat:focus-visible .result-chevron { border-color:var(--accent); }
  @media(max-width:480px) { .search-hero { padding:13px; gap:10px; } .search-emblem { flex-basis:40px; height:40px; border-radius:12px; } .search-intro h2 { font-size:1.25rem; } .ligne-resultat { gap:8px; padding:8px; } }
  @media(prefers-reduced-motion:reduce) { .barre-recherche,.ligne-resultat,.result-chevron { transition:none; transform:none!important; } .search-spinner :global(.spin) { animation:none; } .ligne-resultat::before { transition:none; transform:none!important; } }
  @media(forced-colors:active) { .search-hero,.search-state,.search-summary,.ligne-resultat,.result-chevron,.state-emblem,.summary-emblem,.barre-recherche { border-color:ButtonText; box-shadow:none; } .ligne-resultat::before { display:none; } .ligne-resultat,.result-chevron,.barre-recherche { transition:none; transform:none!important; } .search-spinner :global(.spin) { animation:none; } .retry-search:focus-visible,.ligne-resultat:focus-visible,.clear-search:focus-visible,.barre-recherche:focus-within { outline:2px solid Highlight; outline-offset:2px; } }
</style>
