<script lang="ts">
  import { compileGameTitleSearch } from "./game-title-search.mjs";
  import CollectionOrder from "./CollectionOrder.svelte";
  import LibraryPager from "./LibraryPager.svelte";
  import { clampLibraryPage, libraryPage, indexGameHistory, sortedCollection, type CollectionSort } from "./library-page.mjs";
  import CoverImage from "./CoverImage.svelte";
  import { motionEntrance } from "./ui-motion";
  import { visiblePulse } from "./visible-pulse";
  import { formatStatsDate } from "./stats-presentation";
  import { gameCardMotion } from "./theme-motion.mjs";
  import { Heart, ListChecks, Clock, CalendarDays, Eye, EyeOff, Award, Search, X } from "@lucide/svelte";
  import type { AppConfig, Game, GameLibrary, Historique, Platform } from "./types";
  import { formaterMinutes } from "./stats";
  import { trouverStatut } from "./statuts";
  import { ICONE_NOTATION_COMPOSANTS } from "./icones-notation";
  import { tr, labelStatut } from "./i18n";

  let {
    sortOrder,
    onSortChange,
    platformId,
    platforms,
    library,
    historique,
    config,
    onPlatformChange,
    onOuvrirJeu,
  }: {
    sortOrder: CollectionSort;
    onSortChange: (value: CollectionSort) => void;
    platformId: string | null;
    platforms: Platform[];
    library: GameLibrary | null;
    historique: Historique;
    config: AppConfig;
    onPlatformChange: (id: string) => void;
    onOuvrirJeu: (gameId: string) => void;
  } = $props();

  const IconeNote = $derived(ICONE_NOTATION_COMPOSANTS[config.iconeNotation]);

  // Un backlog, c'est d'abord "ce qu'il reste à faire" — pas une bibliothèque
  // parallèle. Masqué par défaut : Terminé/Abandonné, avec un bouton pour
  // les faire réapparaître. Plus d'onglets de statut ici (déjà dans la
  // Bibliothèque) : c'est ce qui différencie vraiment les deux vues.
  let voirTout = $state(false);
  let noteMin = $state(0);
  let recherche = $state("");
  let searchInput = $state<HTMLInputElement>();
  const query = $derived(recherche.trim());
  const matchesTitle = $derived(compileGameTitleSearch(query));
  function clearSearch() { recherche = ""; searchInput?.focus(); }

  const jeuxTries = $derived(library ? sortedCollection(library.jeux, config.langue, sortOrder) : []);
  const jeuxFiltres = $derived(jeuxTries.filter(
    (j) => (voirTout || (j.statut !== "Termine" && j.statut !== "Abandonne")) && j.note >= noteMin && (!query || matchesTitle(j.nom))
  ));

  let requestedPage = $state(0);
  let pageAnchor = $state<HTMLDivElement>();
  const pageInfo = $derived(libraryPage(jeuxFiltres, requestedPage));
  const historyIndex = $derived(indexGameHistory(historique.entrees));
  $effect(() => { void platformId; void voirTout; void noteMin; void recherche; void sortOrder; requestedPage = 0; });
  $effect(() => { if (requestedPage !== pageInfo.page) requestedPage = pageInfo.page; });
  function goPage(index: number, fromBottom = false) {
    requestedPage = clampLibraryPage((jeuxFiltres).length, index);
    if (fromBottom) {
      pageAnchor?.querySelector("select")?.focus({ preventScroll: true });
      pageAnchor?.scrollIntoView({ block: "start", behavior: "auto" });
    }
  }

  function tags(jeu: Game): string[] {
    return jeu.tags
      .split(",")
      .map((t) => t.trim())
      .filter((t) => t.length > 0);
  }

  function formaterDate(iso: string): string {
    return formatStatsDate(iso, config.langue);
  }
</script>

<section class="backlog">
  <div class="chips-plateforme">
    {#each platforms as p}
      <button class="chip-plateforme" class:active={p.id === platformId} aria-pressed={p.id === platformId} onclick={() => onPlatformChange(p.id)}>
        {p.nom}
      </button>
    {/each}
  </div>

  <div class="filtres glass">
    <div class="backlog-filter-heading"><span class="backlog-filter-icon" aria-hidden="true"><ListChecks size={19} strokeWidth={1.8} /></span><div><strong>{tr(config.langue, "Backlog", "Backlog")}</strong><span>{tr(config.langue, "Jeux correspondant aux filtres", "Games matching filters")}</span></div><span class="backlog-count">{jeuxFiltres.length}</span></div>
    <div class="backlog-search"><Search size={16} aria-hidden="true"/><input type="search" aria-label={tr(config.langue, "Rechercher dans le backlog", "Search backlog")} placeholder={tr(config.langue, "Rechercher un jeu…", "Search for a game…")} bind:this={searchInput} bind:value={recherche}/>{#if recherche}<button class="backlog-clear" type="button" aria-label={tr(config.langue, "Effacer la recherche", "Clear search")} onclick={clearSearch}><X size={16} aria-hidden="true"/></button>{/if}</div>
    <button class="btn-voir-tout" aria-pressed={voirTout} onclick={() => (voirTout = !voirTout)}>
      {#if voirTout}<Eye size={15} strokeWidth={2.2} />{:else}<EyeOff size={15} strokeWidth={2.2} />{/if}
      {voirTout ? tr(config.langue, "Tout affiché", "Showing all") : tr(config.langue, "Terminé/Abandonné masqués", "Completed/Abandoned hidden")}
    </button>
    <div class="filtre-note" role="group" aria-label={tr(config.langue, "Note minimale", "Minimum rating")}>
      <span class="eyebrow">{tr(config.langue, "Note min.", "Min. rating")}</span>
      {#each [0, 1, 2, 3, 4, 5] as n}
        <button class="etoile-filtre" onclick={() => (noteMin = n)} aria-label={tr(config.langue, `Note minimale ${n}`, `Minimum rating ${n}`)} aria-pressed={noteMin === n}>
          <IconeNote size={15} strokeWidth={2} fill={n <= noteMin && n > 0 ? "var(--accent)" : "none"} color={n === 0 ? "var(--muted)" : "var(--accent)"} />
        </button>
      {/each}
    </div>
  </div>

  {#if jeuxFiltres.length === 0}
    <div class="glass gd-empty-state">
      <span class="gd-empty-emblem" aria-hidden="true"><ListChecks size={28} strokeWidth={1.8} /></span>
      <p class="gd-empty-title" role="status">{!library || library.jeux.length === 0 ? tr(config.langue, "Backlog vide", "Empty backlog") : tr(config.langue, "Aucun résultat", "No results")}</p>
      <p class="gd-empty-copy">
        {#if !library || library.jeux.length === 0}
          {tr(config.langue, "Ajoute des jeux à ta bibliothèque pour les retrouver ici.", "Add games to your library to see them here.")}
        {:else if recherche.trim() || noteMin > 0}
          {tr(config.langue, "Aucun jeu ne correspond à la recherche et aux filtres.", "No game matches the search and filters.")}
        {:else if !voirTout}
          {tr(config.langue, "Les jeux terminés et abandonnés sont masqués.", "Completed and abandoned games are hidden.")}
        {:else}
          {tr(config.langue, "Aucun jeu ne correspond à ces filtres.", "No games match these filters.")}
        {/if}
      </p>
      {#if library && library.jeux.length > 0}
        {#if recherche || noteMin || voirTout}<button type="button" class="gd-empty-action" onclick={() => { recherche = ""; noteMin = 0; voirTout = false; }}>{tr(config.langue, "Réinitialiser les filtres", "Reset filters")}</button>{:else}<button type="button" class="gd-empty-action" onclick={() => voirTout = true}><Eye size={16} aria-hidden="true"/>{tr(config.langue, "Afficher tous les jeux", "Show all games")}</button>{/if}
      {/if}
    </div>
  {:else}
    <CollectionOrder langue={config.langue} value={sortOrder} total={jeuxFiltres.length} onChange={onSortChange} />
    {#if pageInfo.pages > 1}
      <div bind:this={pageAnchor}><LibraryPager info={pageInfo} langue={config.langue} onPage={goPage} /></div>
    {/if}
    <div class="grille-backlog" use:motionEntrance={config.fxPerformanceProfile === "eco" ? 0 : 200} use:gameCardMotion={config.fxPerformanceProfile !== "eco"} use:visiblePulse={config.ledAnimation === "pulse" && config.fxPerformanceProfile !== "eco"}>
      {#each pageInfo.items as jeu (jeu.id)}
        {@const history = historyIndex.get(jeu.id)}
        {@const tempsCumule = history?.minutes ?? 0}
        {@const dernierTirage = history?.latest ?? null}
        {@const jeuTags = tags(jeu)}
        {@const defisComplets = jeu.defis.filter((d) => d.complete).length}
        {@const statutJeu = trouverStatut(config.statuts, jeu.statut)}
        <button class="carte-backlog gd-game-card" onclick={() => onOuvrirJeu(jeu.id)}>
          <span class="gd-card-edge" aria-hidden="true"><span data-card-sheen></span></span>
          <div class="cover-backlog">
            <CoverImage path={jeu.cover} alt={jeu.nom} finish="preference" />
            <span
              class="badge-statut"
              style="background: {statutJeu.couleur}; --couleur-halo: {statutJeu.couleur};"
              class:pulse={jeu.statut === "EnCours" && config.ledAnimation === "pulse"}
            ></span>
            {#if jeu.envieDeFaire || jeu.coupDeCoeur || jeu.complete100}
              <div class="badges-coeur gd-card-markers">
                {#if jeu.coupDeCoeur}<span class="gd-card-marker favorite" role="img" aria-label={tr(config.langue, "Coup de cœur", "Favorite")} title={tr(config.langue, "Coup de cœur", "Favorite")}><Heart size={13} strokeWidth={2} fill="currentColor" color="currentColor" aria-hidden="true" /></span>{/if}
                {#if jeu.envieDeFaire}<span class="gd-card-marker wanted" role="img" aria-label={tr(config.langue, "Envie de faire", "Want to play")} title={tr(config.langue, "Envie de faire", "Want to play")}><Heart size={13} strokeWidth={2} fill="none" color="currentColor" aria-hidden="true" /></span>{/if}
                {#if jeu.complete100}<span class="gd-card-marker complete" role="img" aria-label={tr(config.langue, "100 %", "100% complete")} title={tr(config.langue, "100 %", "100% complete")}><Award size={13} strokeWidth={2} fill="none" color="currentColor" aria-hidden="true" /></span>{/if}
              </div>
            {/if}
          </div>
          <p class="nom-backlog" title={jeu.nom}>{jeu.nom}</p>
          <div class="gd-card-meta">
              <p class="statut-backlog"><span style="background: {statutJeu.couleur}"></span>{labelStatut(config.langue, statutJeu.id, statutJeu.label, statutJeu.integre)}</p>
          {#if jeu.note > 0}
            <p class="note-backlog">
              <IconeNote size={12} strokeWidth={2} fill="var(--accent)" color="var(--accent)" />
              {jeu.note}/5
            </p>
          {/if}
            </div>
          {#if jeuTags.length > 0}
            <div class="puces-tags">
              {#each jeuTags.slice(0, 3) as tag}
                <span class="puce-tag">{tag}</span>
              {/each}
              {#if jeuTags.length > 3}<span class="puce-tag" title={jeuTags.slice(3).join(", ")}>+{jeuTags.length - 3}</span>{/if}
            </div>
          {/if}
          {#if jeu.defis.length > 0 || dernierTirage || tempsCumule > 0 || jeu.heuresJouees}
            <div class="meta-backlog">
              {#if jeu.defis.length > 0}
                <span class="meta-item" class:complet={defisComplets === jeu.defis.length}>
                  <ListChecks size={11} strokeWidth={2} />
                  {defisComplets}/{jeu.defis.length}
                </span>
              {/if}
              {#if jeu.heuresJouees}
                <span class="meta-item"><Clock size={11} strokeWidth={2} />{jeu.heuresJouees}h</span>
              {:else if tempsCumule > 0}
                <span class="meta-item"><Clock size={11} strokeWidth={2} />{formaterMinutes(tempsCumule)}</span>
              {/if}
              {#if dernierTirage}
                <span class="meta-item"><CalendarDays size={11} strokeWidth={2} />{formaterDate(dernierTirage)}</span>
              {/if}
            </div>
          {/if}
        </button>
      {/each}
    </div>
    {#if pageInfo.pages > 1}<LibraryPager info={pageInfo} langue={config.langue} bottom onPage={(i) => goPage(i, true)} />{/if}
  {/if}
</section>

<style>
  .backlog {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .chips-plateforme {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
  .chip-plateforme {
    background: color-mix(in srgb, var(--input) 80%, transparent);
    color: var(--studio-muted,var(--muted));
    border: 1px solid var(--border);
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 0.85rem;
    padding: 6px 14px;
    border-radius: var(--radius-sm);
    cursor: pointer;
    transition: transform 0.2s var(--spring), background-color 0.2s ease, color 0.2s ease;
  }
  .chip-plateforme:hover {
    transform: translateY(-2px);
  }
  .chip-plateforme.active {
    background: var(--accent);
    color: var(--on-accent);
    border-color: var(--accent);
    box-shadow: 0 4px 18px color-mix(in srgb, var(--accent) 45%, transparent);
  }

  .filtres {
    background: var(--gd-material-panel, linear-gradient(155deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))));
    backdrop-filter: none;
    -webkit-backdrop-filter: none;
    padding: var(--space-3);
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
    align-items: center;
    justify-content: space-between;
  }

  .backlog-filter-heading { flex: 1 1 100%; display:flex; align-items:center; gap:9px; min-width:0; border-bottom:1px solid var(--border); padding-bottom:10px; }
  .backlog-filter-icon { display:grid; place-items:center; width:36px; height:36px; flex:none; border:1px solid var(--studio-outline,var(--accent)); border-radius:11px; color:var(--studio-ink,var(--accent)); background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--input)); }
  .backlog-filter-heading > div { flex:1; min-width:0; display:grid; gap:2px; overflow-wrap:anywhere; }
  .backlog-filter-heading strong { color:var(--studio-text,var(--text)); font-size:1rem; }
  .backlog-filter-heading > div > span { color:var(--studio-muted,var(--muted)); font-size:.75rem; }
  .backlog-count { color:var(--studio-ink,var(--accent)); font-size:1rem; font-weight:700; font-variant-numeric:tabular-nums; background:var(--input); border:1px solid var(--border); border-radius:10px; padding:5px 10px; }
  .btn-voir-tout {
    display: flex;
    align-items: center;
    gap: 6px;
    background: color-mix(in srgb, var(--input) 80%, transparent);
    color: var(--studio-muted,var(--muted));
    border: 1px solid var(--border);
    font-family: var(--font-body);
    font-size: 0.8rem;
    padding: 7px 12px;
    min-height:34px;
    max-width:100%;
    border-radius: var(--radius-sm);
    cursor: pointer;
    transition: color 0.15s ease, border-color 0.15s ease;
  }
  .btn-voir-tout:hover {
    color: var(--text);
    border-color: color-mix(in srgb, var(--accent) 50%, var(--border));
  }

  .btn-voir-tout[aria-pressed="true"] { color:var(--studio-ink,var(--accent)); border-color:var(--studio-outline,var(--accent)); }
  .backlog-search { display:flex; align-items:center; gap:8px; flex:1 1 220px; min-width:0; padding:0 10px; border:1px solid var(--border); border-radius:var(--radius-sm); background:var(--input); color:var(--studio-muted,var(--muted)); }
  .backlog-search:focus-within { outline:2px solid var(--accent); outline-offset:2px; }
  .backlog-search input { flex:1; min-width:0; width:100%; min-height:38px; border:0; background:transparent; color:var(--text); font:inherit; outline:none; }
  .backlog-search input::-webkit-search-cancel-button { display:none; }
  .backlog-clear { display:grid; place-items:center; min-width:30px; min-height:30px; border:1px solid var(--border); border-radius:6px; background:var(--card); color:var(--text); cursor:pointer; }
  .backlog-clear:focus-visible { outline:2px solid var(--accent); }
  @media (forced-colors:active) { .backlog-search,.backlog-clear { border-color:ButtonText; } .backlog-search:focus-within,.backlog-clear:focus-visible { outline-color:Highlight; } }
  .filtre-note {
    display: flex;
    flex-wrap:wrap;
    align-items: center;
    gap: 4px;
  }
  .etoile-filtre {
    background: transparent;
    border: 1px solid transparent;
    border-radius:7px;
    cursor: pointer;
    padding: 5px;
    display: flex;
    transition:background-color 160ms ease,border-color 160ms ease;
  }

  .etoile-filtre:hover,.etoile-filtre[aria-pressed="true"] { background:var(--input); border-color:var(--studio-outline,var(--accent)); }
  @media (prefers-reduced-motion:reduce) { .chip-plateforme,.chip-plateforme:hover,.etoile-filtre { transform:none; transition:none; } }
  @media (forced-colors:active) { .badge-statut.pulse::after { display:none; } .chip-plateforme.active,.btn-voir-tout[aria-pressed="true"],.etoile-filtre[aria-pressed="true"] { outline:2px solid Highlight; } }
  .grille-backlog {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 160px), 1fr));
    gap: var(--space-3);
  }

  .carte-backlog {
    min-width: 0;
    position: relative;
    display: flex;
    flex-direction: column;
    padding: 8px;
    text-align: left;
    cursor: pointer;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: var(--gd-material-panel, linear-gradient(155deg, var(--studio-top, var(--card)), var(--studio-bottom, var(--card))));
    box-shadow: var(--gd-material-depth, inset 0 1px 0 color-mix(in srgb, var(--text) 14%, transparent), inset 0 -2px 0 color-mix(in srgb, var(--border) 28%, transparent), 0 2px 4px var(--studio-shadow, transparent), 0 5px 12px var(--studio-shadow, transparent));
    transition: border-color 140ms ease;
  }
  @media (hover: hover) and (pointer: fine) and (prefers-reduced-motion: no-preference) and (forced-colors: none) {
    .carte-backlog:active { border-color: var(--studio-outline, var(--accent)); }
  }
  .carte-backlog:focus-visible {
    border-color: var(--studio-outline, var(--accent));
  }
  @media (hover: hover) and (pointer: fine) {
    .carte-backlog:hover { border-color: var(--studio-outline, var(--accent)); }
  }
  @media (prefers-reduced-motion: reduce), (forced-colors: active) {
    .carte-backlog, .carte-backlog:hover, .carte-backlog:active { transform: none; transition: none; }
  }

  .cover-backlog {
    position: relative;
    width: 100%;
    aspect-ratio: 3 / 4;
    border-radius: 8px;
    overflow: hidden;
    background: var(--input);
    box-shadow: 0 2px 5px var(--studio-shadow, transparent);
    display: flex;
    align-items: center;
    justify-content: center;
    margin-bottom: 6px;
  }
  .cover-backlog :global(.gamedraw-cover-image) {
    width: 100%;
    height: 100%;
    object-fit: contain;
    object-position: center center;
  }


  .badge-statut {
    position: absolute;
    z-index: 2;
    top: 8px;
    left: 8px;
    width: 5px;
    height: 5px;
    border-radius: 50%;
    box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.35);
  }

  .badges-coeur {
    position: absolute;
    z-index: 2;
    padding: 3px;
    border-radius: 8px;
    background: #141c28;
    top: 6px;
    right: 6px;
    display: flex;
    gap: 3px;
    pointer-events: none;
  }
  .badge-statut.pulse::after {
    content: "";
    position: absolute;
    inset: -1px;
    border: 1px solid var(--couleur-halo, var(--accent));
    border-radius: inherit;
    pointer-events: none;
    animation: pulse-statut 1.4s ease-out infinite;
    animation-play-state: paused;
    visibility: hidden;
  }
  .badge-statut.pulse:global([data-pulse-visible])::after { animation-play-state: running; visibility: visible; }
  @keyframes pulse-statut {
    0% { opacity: .8; transform: scale(1); }
    75%, 100% { opacity: 0; transform: scale(1.9); }
  }
  @media (prefers-reduced-motion: reduce) {
    .badge-statut.pulse::after { animation: none; opacity: 0; }
  }

  .nom-backlog {
    width: 100%;
    min-width: 0;
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 0.88rem;
    color: var(--studio-text, var(--text));
    margin: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow-wrap: anywhere;
    line-height: 1.3;
    min-height: 2.6em;
  }
  .statut-backlog { display:flex; align-items:center; gap:5px; margin:4px 0 0; min-width:0; max-width:100%; overflow-wrap:anywhere; font-size:.72rem; color:var(--studio-muted,var(--muted)); }
  .statut-backlog span { flex:none; width:7px; height:7px; border-radius:50%; }
  .note-backlog {
    display: flex;
    align-items: center;
    gap: 3px;
    color: var(--studio-ink, var(--accent));
    font-size: 0.75rem;
    margin: 2px 0 0;
  }

  .puces-tags {
    display: flex;
    flex-wrap: wrap;
    gap: 3px;
    margin-top: 4px;
  }
  .puce-tag {
    max-width: 100%;
    overflow-wrap: anywhere;
    background: color-mix(in srgb, var(--input) 80%, transparent);
    color: var(--studio-muted, var(--muted));
    font-size: 0.68rem;
    padding: 1px 6px;
    border-radius: 999px;
  }

  .meta-backlog {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 4px;
  }
  .meta-item {
    min-width: 0;
    overflow-wrap: anywhere;
    display: flex;
    align-items: center;
    gap: 2px;
    color: var(--studio-muted, var(--muted));
    font-size: 0.68rem;
  }
  .meta-item.complet {
    color: var(--studio-success-ink,var(--success));
  }

  /* A08: align large-screen card density with library, keep bounded pages. */
  @media (min-width:1600px) { .grille-backlog { grid-template-columns:repeat(auto-fill,minmax(min(100%,180px),1fr)); } }
  /* T8K — inset crystal frame and satin metadata, independent of bitmap. */
  .cover-backlog::after { content:""; position:absolute; inset:0; border-radius:inherit; pointer-events:none; box-shadow:inset 0 0 0 1px color-mix(in srgb, var(--studio-outline,var(--accent)) 40%,transparent), inset 0 1px 0 #ffffff26; }
  .statut-backlog { margin:0; width:fit-content; max-width:100%; min-width:0; padding:3px 6px; border:1px solid var(--border); border-radius:7px; background:var(--input); color:var(--studio-text,var(--text)); line-height:1.35; }
  .note-backlog { margin:0; width:fit-content; max-width:100%; padding:2px 6px; border:1px solid var(--border); border-radius:7px; background:var(--studio-top,var(--card)); color:var(--studio-ink,var(--accent)); font-variant-numeric:tabular-nums; }
  .note-backlog :global(svg) { flex:none; color:currentColor; }
  @media (forced-colors: active) {
    .carte-backlog { border-color:ButtonText; box-shadow:none; }
    .cover-backlog::after { box-shadow:none; border:1px solid ButtonText; }
    .statut-backlog, .note-backlog { border-color:ButtonText; color:ButtonText; }
  }
  .puce-tag { border:1px solid var(--border); background:var(--input); }
  .meta-backlog { width:100%; padding-top:5px; border-top:1px solid var(--border); }
  .meta-item.complet { color:var(--studio-text,var(--text)); font-weight:700; }
  .meta-item :global(svg) { flex:none; }
  @media (forced-colors: active) { .puce-tag,.meta-backlog { border-color:ButtonText; } }
</style>
