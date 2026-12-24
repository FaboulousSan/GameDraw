<script lang="ts">
  import { onDestroy } from "svelte";
  import { motionEntrance } from "./ui-motion";
  import { badgeCardMotion, drawResultMotion } from "./theme-motion.mjs";
  import { badgeProgress, formatStatsDate, openBadgeDialog, badgeDateIndex, activityPeriod, filterBadges, type BadgeFilter } from "./stats-presentation";
  import { Star, RotateCw, Dices, Clock, Trophy, Lock, LayoutGrid, EyeOff, Eye, X, CalendarDays, Activity, Heart } from "@lucide/svelte";
  import type { AppConfig, Badges, GameLibrary, Historique, Platform } from "./types";
  import { calculerStats, formaterMinutes, construireHeatmap, construireTimeline } from "./stats";
  import { calculerStatsPourBadges, badgesDebloquables, nouveauxBadges, highestCollectionBadge, BADGE_DEFINITIONS, COULEURS_PALIER, LABELS_PALIER, type CategorieBadge, type BadgeDefinition } from "./badges";
  import { api, persistenceStatus } from "./api";
  import { effectiveMaterial } from "./materials";
  import { tr, labelStatut } from "./i18n";

  let {
    platformId,
    platforms,
    visiblePlatforms,
    library,
    historique,
    badges,
    config,
    onPlatformChange,
    onBadgesChange,
    onConfigChange,
  }: {
    platformId: string | null;
    platforms: Platform[];
    visiblePlatforms: Platform[];
    library: GameLibrary | null;
    historique: Historique;
    badges: Badges;
    config: AppConfig;
    onPlatformChange: (id: string) => Promise<void>;
    onBadgesChange: (b: Badges) => Promise<void>;
    onConfigChange: (cfg: AppConfig) => Promise<void>;
  } = $props();

  const stats = $derived(calculerStats(library, historique, platformId ?? ""));
  const nomPlateforme = $derived(platforms.find((p) => p.id === platformId)?.nom ?? "");
  const heatmap = $derived(construireHeatmap(historique, 182));
  const timeline = $derived(construireTimeline(historique, library, 25));
  const unlocked = $derived(new Set(badges.debloquees.map(b => b.id)));
  const bestCollection = $derived(highestCollectionBadge(unlocked));
  const badgeDates = $derived(badgeDateIndex(badges.debloquees));
  const modernMaterial = $derived(effectiveMaterial(config.material, config.materialOverrides, "achievements") !== "classic");
  const hidden = $derived(new Set(config.badgesDesactives));
  const progress = $derived(badgeProgress(BADGE_DEFINITIONS, unlocked));
  const periods = [28, 91, 182] as const;
  let activityDays = $state<number>(182);
  const activity = $derived(activityPeriod(heatmap, activityDays));
  let afficherMasques = $state(false);
  let badgeQuery = $state("");
  let badgeFilter = $state<BadgeFilter>("all");
  const badgeFilters: BadgeFilter[] = ["all", "unlocked", "locked"];
  const visibleBadges = $derived(filterBadges(BADGE_DEFINITIONS, unlocked, hidden, afficherMasques, badgeFilter, badgeQuery));
  const hiddenCount = $derived(badgeProgress(BADGE_DEFINITIONS, hidden).count);
  let platformPending = $state<string | null>(null);
  let platformError = $state(false);
  let platformEpoch = 0;
  async function selectPlatform(id: string) {
    const request = ++platformEpoch;
    platformPending = id;
    platformError = false;
    try { await onPlatformChange(id); }
    catch (e) {
      if (!disposed && request === platformEpoch) platformError = true;
      void api.logError(String(e)).catch(() => {});
    } finally {
      if (!disposed && request === platformEpoch) platformPending = null;
    }
  }

  function formaterDateCourte(iso: string): string {
    return formatStatsDate(iso, config.langue);
  }
  function libelleStatut(id: string): string {
    const statut = config.statuts.find((s) => s.id === id);
    return statut ? labelStatut(config.langue, statut.id, statut.label, statut.integre) : id;
  }

  let sousVue = $state<"stats" | "succes">("stats");
  let chargementSucces = $state(false);
  let erreurSucces = $state(false);
  let disposed = false;
  onDestroy(() => { disposed = true; });
  let badgeAgrandi = $state<BadgeDefinition | null>(null);

  const LABELS_CATEGORIE: Record<CategorieBadge, string> = {
    tirage: "Tirages",
    progression: "Progression",
    collection: "Collection",
    special: "Spécial",
  };

  // Recalculé à chaque ouverture de l'onglet Succès : c'est le seul moment
  // où on charge TOUTES les plateformes (pas seulement celle active) pour
  // que les succès "collection"/"explorateur"/"nomade" soient justes — le
  // reste de l'app n'a jamais besoin de plus d'une bibliothèque en mémoire
  // à la fois.
  async function ouvrirSucces() {
    if (chargementSucces || disposed) return;
    sousVue = "succes";
    chargementSucces = true;
    erreurSucces = false;
    try {
      // Sequential native reads: do not enqueue the whole collection on every click.
      const toutes: GameLibrary[] = [];
      for (const p of [...platforms]) {
        toutes.push(await api.loadGames(p.id));
        if (disposed || sousVue !== "succes") return;
      }
      const nbStatutsPerso = config.statuts.filter((s) => !s.integre).length;
      const sansAntiRepetition = !config.eviterRepetitions && historique.entrees.length > 0;
      const statsBadges = calculerStatsPourBadges(historique, toutes, nbStatutsPerso, sansAntiRepetition, {
        nbBadgesDebloques: progress.count,
        nbThemesEssayes: config.themesEssayes.length,
        aUtiliseTirageMultiple: config.aUtiliseTirageMultiple,
        aUtiliseRouletteRusse: config.aUtiliseRouletteRusse,
        aUtiliseFiltres: config.aUtiliseFiltres,
      });
      const debloquables = badgesDebloquables(statsBadges);
      const nouveaux = nouveauxBadges(debloquables, badges.debloquees.map((b) => b.id));
      // A failed save leaves the in-memory badges visible; retry that same
      // snapshot on an explicit return to this tab, even without new badges.
      if (nouveaux.length > 0 || persistenceStatus().failedSaves.includes("badges")) {
        const maintenant = new Date().toISOString();
        await onBadgesChange({
          ...badges,
          debloquees: [...badges.debloquees, ...nouveaux.map((id) => ({ id, dateDebloquee: maintenant }))],
        });
      }
    } catch (e) {
      if (!disposed) erreurSucces = true;
      void api.logError(`Succès: ${String(e)}`).catch(() => {});
    } finally {
      if (!disposed) chargementSucces = false;
    }
  }

  function estDebloque(id: string): boolean {
    return unlocked.has(id);
  }
  function dateDebloque(id: string): string | null {
    return badgeDates.get(id) ?? null;
  }
  function formaterDate(iso: string): string {
    return formatStatsDate(iso, config.langue, true);
  }
  function estMasque(id: string): boolean {
    return hidden.has(id);
  }
  let maskError = $state(false);
  let maskEpoch = 0;
  async function saveMask(cfg: AppConfig) {
    const request = ++maskEpoch;
    maskError = false;
    try { await onConfigChange(cfg); }
    catch (e) {
      if (!disposed && request === maskEpoch) maskError = true;
      void api.logError(String(e)).catch(() => {});
    }
  }
  function basculerMasque(id: string) {
    const masque = estMasque(id);
    void saveMask({
      ...config,
      badgesDesactives: masque ? config.badgesDesactives.filter((x) => x !== id) : [...config.badgesDesactives, id],
    });
  }

</script>

<section class="statistiques" class:material-modern={modernMaterial}>
  <div class="onglets-sous-vue">
    <button class="sous-onglet" class:active={sousVue === "stats"} aria-pressed={sousVue === "stats"} onclick={() => (sousVue = "stats")}>
      <LayoutGrid size={15} strokeWidth={2.2} />
      {tr(config.langue, "Statistiques", "Statistics")}
    </button>
    <button class="sous-onglet" class:active={sousVue === "succes"} aria-pressed={sousVue === "succes"} disabled={chargementSucces} onclick={ouvrirSucces}>
      <Trophy size={15} strokeWidth={2.2} />
      {tr(config.langue, "Succès", "Achievements")} ({progress.count}/{progress.total})
    </button>
  </div>

  {#if sousVue === "stats"}
    <div class="chips-plateforme">
      {#each visiblePlatforms as p}
        <button class="chip-plateforme" class:active={p.id === platformId} aria-pressed={p.id === platformId} aria-busy={platformPending === p.id} onclick={() => selectPlatform(p.id)}>
          {p.nom}
        </button>
      {/each}
    </div>

    {#if platformPending}<p class="stats-feedback" role="status">{tr(config.langue, "Chargement de la plateforme…", "Loading platform…")}</p>{/if}
    {#if platformError}<p class="erreur-succes" role="alert">{tr(config.langue, "Impossible de charger la plateforme. Réessaie.", "Could not load platform. Please try again.")}</p>{/if}
    {#if !library || library.jeux.length === 0}
      <div class="vide">
        <p>{config.langue === "en" ? `No games in ${nomPlateforme} yet — past draws and global activity are still visible.` : `Aucun jeu dans ${nomPlateforme} pour l’instant — les tirages passés et l’activité globale restent visibles.`}</p>
      </div>
    {/if}
      <div class="grille-cartes" use:motionEntrance={180}>
        <div class="carte-stat">
          <div class="carte-entete">
            <Star size={18} strokeWidth={2.2} color="var(--accent)" />
            <p class="carte-titre">{tr(config.langue, "Taux de notation", "Rating coverage")}</p>
            <span class="metric-percent" class:metric-complete={stats.tauxNotationPct === 100}>{stats.tauxNotationPct}%</span>
          </div>
          <div class="barre-progression" role="progressbar" aria-label={tr(config.langue, "Taux de notation", "Rating coverage")} aria-valuemin={0} aria-valuemax={100} aria-valuenow={stats.tauxNotationPct} aria-valuetext={`${stats.jeuxNotes} / ${stats.totalJeux} · ${stats.tauxNotationPct}%`}>
            <div class="barre-remplie" class:succes={stats.tauxNotationPct === 100} style="width: {stats.totalJeux ? stats.jeuxNotes / stats.totalJeux * 100 : 0}%"></div>
          </div>
          <p class="carte-valeur">{config.langue === "en" ? `${stats.jeuxNotes} / ${stats.totalJeux} games rated (${stats.tauxNotationPct}%)` : `${stats.jeuxNotes} / ${stats.totalJeux} jeux notés (${stats.tauxNotationPct}%)`}</p>
          <p class="metric-remaining">{tr(config.langue, "À noter", "Left to rate")} : {stats.totalJeux - stats.jeuxNotes}</p>
        </div>

        <div class="carte-stat">
          <div class="carte-entete">
            <RotateCw size={18} strokeWidth={2.2} color="var(--success)" />
            <p class="carte-titre">{tr(config.langue, "Cycle en cours", "Current cycle")}</p>
            <span class="metric-percent" class:metric-complete={stats.dejaFaitsPct === 100}>{stats.dejaFaitsPct}%</span>
          </div>
          <div class="barre-progression" role="progressbar" aria-label={tr(config.langue, "Cycle en cours", "Current cycle")} aria-valuemin={0} aria-valuemax={100} aria-valuenow={stats.dejaFaitsPct} aria-valuetext={`${stats.dejaFaits} / ${stats.totalJeux} · ${stats.dejaFaitsPct}%`}>
            <div class="barre-remplie succes" style="width: {stats.totalJeux ? stats.dejaFaits / stats.totalJeux * 100 : 0}%"></div>
          </div>
          <p class="carte-valeur">{config.langue === "en" ? `${stats.dejaFaits} / ${stats.totalJeux} games already drawn this cycle (${stats.dejaFaitsPct}%)` : `${stats.dejaFaits} / ${stats.totalJeux} jeux déjà tirés ce cycle (${stats.dejaFaitsPct}%)`}</p>
          <p class="metric-remaining">{tr(config.langue, "Restants dans le cycle", "Left in cycle")} : {stats.totalJeux - stats.dejaFaits}</p>
        </div>

        <div class="carte-stat carte-compacte">
          <div class="carte-entete">
            <Dices size={18} strokeWidth={2.2} color="var(--warning)" />
            <p class="carte-titre">{tr(config.langue, "Tirages", "Draws")}</p>
          </div>
          <p class="grand-nombre">{stats.nombreTirages}</p>
          <p class="carte-sous-titre">{config.langue === "en" ? `${stats.nombreTirages} total draw${stats.nombreTirages > 1 ? "s" : ""} on ${nomPlateforme}` : `${stats.nombreTirages} tirage${stats.nombreTirages > 1 ? "s" : ""} au total sur ${nomPlateforme}`}</p>
        </div>

        <div class="carte-stat carte-compacte">
          <div class="carte-entete">
            <Clock size={18} strokeWidth={2.2} color="var(--danger)" />
            <p class="carte-titre">{tr(config.langue, "Temps d’objectif cumulé", "Cumulative goal time")}</p>
          </div>
          <p class="grand-nombre">{formaterMinutes(stats.minutesCumulees)}</p>
          <p class="carte-sous-titre">{tr(config.langue, "somme des objectifs de session passés (approximatif)", "sum of past session goals (approximate)")}</p>
        </div>
      </div>

      <div class="stat-activity-grid" class:has-timeline={timeline.length > 0}>
      <!-- Heatmap : tous supports confondus (l'historique n'est pas filtré
           par plateforme) — la régularité de tirage est une habitude
           personnelle, pas une donnée par plateforme. -->
      <div class="carte-stat">
        <div class="carte-entete">
          <CalendarDays size={18} strokeWidth={2.2} color="var(--accent)" />
          <p class="carte-titre">{tr(config.langue, "Activité globale", "Global activity")}</p>
        </div>
        <div class="stats-filter-row" role="group" aria-label={tr(config.langue, "Période d’activité", "Activity period")}>
          {#each periods as days}
            <button type="button" class="sous-onglet" class:active={activityDays === days} aria-pressed={activityDays === days} onclick={() => activityDays = days}>{days} {tr(config.langue, "jours", "days")}</button>
          {/each}
        </div>
        <p class="stats-feedback" role="status">{activity.days[0]?.date} — {activity.days.at(-1)?.date} · {tr(config.langue, "Toutes plateformes", "All platforms")}</p>
        <div class="activity-metrics">
          <div><strong>{activity.draws}</strong><span>{tr(config.langue, "Tirages", "Draws")}</span></div>
          <div><strong>{activity.active}/{activity.days.length}</strong><span>{tr(config.langue, "Jours actifs", "Active days")}</span></div>
          <div><strong>{activity.peak}</strong><span>{tr(config.langue, "Record / jour", "Peak / day")}</span></div>
        </div>
        <div class="heatmap" class:period-short={activityDays === 28} class:period-medium={activityDays === 91} role="img" aria-label={config.langue === "en" ? `${activity.draws} draws on ${activity.active} active days, peak ${activity.peak} per day` : `${activity.draws} tirages sur ${activity.active} jours actifs, maximum ${activity.peak} par jour`}>
          {#each activity.days as jour (jour.date)}
            <div
              class="case-heatmap"
              data-niveau={jour.niveau}
              title={`${jour.date} — ${jour.compte} ${tr(config.langue, jour.compte === 1 ? "tirage" : "tirages", jour.compte === 1 ? "draw" : "draws")}`}
            ></div>
          {/each}
        </div>
        <div class="legende-heatmap" aria-hidden="true">
          <span>{tr(config.langue, "Moins", "Less")}</span>
          {#each [0, 1, 2, 3, 4] as n}
            <div class="case-heatmap" data-niveau={n}></div>
          {/each}
          <span>{tr(config.langue, "Plus", "More")}</span>
        </div>
      </div>

      <!-- Frise des derniers tirages, enrichie du statut actuel. -->
      {#if timeline.length > 0}
        <div class="carte-stat">
          <div class="carte-entete">
            <Activity size={18} strokeWidth={2.2} color="var(--success)" />
            <p class="carte-titre">{tr(config.langue, "Derniers tirages · toutes plateformes", "Recent draws · all platforms")}</p>
          </div>
          <div class="timeline">
            {#each timeline as e, i (e.date + i)}
              <div class="ligne-timeline">
                <div class="point-timeline" class:termine={e.statut === "Termine"} class:encours={e.statut === "EnCours"}></div>
                <div class="contenu-timeline">
                  <p class="nom-timeline">
                    {e.nom}
                    {#if e.coupDeCoeur}<Heart size={11} strokeWidth={2.4} color="var(--danger)" />{/if}
                  </p>
                  <p class="meta-timeline">
                    {formaterDateCourte(e.date)}
                    {#if e.statut}· {libelleStatut(e.statut)}{/if}
                    {#if e.note > 0}· {e.note}/5{/if}
                  </p>
                </div>
              </div>
            {/each}
          </div>
        </div>
      {/if}
      </div>
  {:else}
    <div class="succes-contenu" use:badgeCardMotion>
      <div class="badge-overview" class:metric-complete={progress.percent === 100} use:motionEntrance={180}>
        <svg class="badge-progress-ring" viewBox="0 0 84 84" role="progressbar" aria-label={tr(config.langue, "Progression des succès", "Achievement progress")} aria-valuemin={0} aria-valuemax={100} aria-valuenow={progress.percent} aria-valuetext={`${progress.count} / ${progress.total} · ${progress.percent}%`}>
          <circle class="badge-ring-track" cx="42" cy="42" r="35" fill="none" stroke-width="6" />
          <circle class="badge-ring-value" cx="42" cy="42" r="35" fill="none" stroke-width="6" pathLength="100" stroke-dasharray={`${progress.total ? progress.count / progress.total * 100 : 0} 100`} stroke-linecap={progress.percent === 100 ? "round" : "butt"} transform="rotate(-90 42 42)" />
          <text x="42" y="46" text-anchor="middle">{progress.percent}%</text>
        </svg>
        <div class="badge-overview-copy"><p class="carte-titre">{tr(config.langue, "Progression des succès", "Achievement progress")}</p><p class="badge-overview-number">{progress.count} / {progress.total}</p><p class="carte-sous-titre">{tr(config.langue, "Succès débloqués, masqués inclus", "Achievements unlocked, including hidden")}</p><p class="metric-remaining">{tr(config.langue, "Succès restants", "Achievements remaining")} : {progress.total - progress.count}</p></div>
      </div>
      {#if bestCollection?.palier}<p class="stats-feedback">{tr(config.langue, "Meilleur palier de collection débloqué", "Highest collection tier unlocked")} : <strong>{LABELS_PALIER[bestCollection.palier]}</strong></p>{/if}
      {#if maskError}<div class="erreur-succes" role="alert">{tr(config.langue, "Enregistrement du masquage non confirmé.", "Visibility settings were not saved.")} <button type="button" class="sous-onglet" onclick={() => saveMask(config)}>{tr(config.langue, "Réessayer", "Retry")}</button></div>{/if}
      {#if chargementSucces}
        <p class="chargement-succes" role="status">{tr(config.langue, "Calcul des succès en cours…", "Calculating achievements…")}</p>
      {/if}
      {#if erreurSucces}
        <p class="erreur-succes" role="alert">{tr(config.langue, "Calcul ou sauvegarde des succès impossible. Clique de nouveau sur Succès pour réessayer.", "Could not calculate or save achievements. Select Achievements again to retry.")}</p>
      {/if}
      <div class="badge-filter-panel">
        <label class="badge-search-label">{tr(config.langue, "Rechercher un succès", "Search achievements")}
          <input class="badge-search" type="search" bind:value={badgeQuery} placeholder={tr(config.langue, "Nom, description, catégorie…", "Name, description, category…")} />
        </label>
        <div class="stats-filter-row" role="group" aria-label={tr(config.langue, "État des succès", "Achievement status")}>
          {#each badgeFilters as filter}
            <button type="button" class="sous-onglet" class:active={badgeFilter === filter} aria-pressed={badgeFilter === filter} onclick={() => badgeFilter = filter}>{filter === "all" ? tr(config.langue, "Tous", "All") : filter === "unlocked" ? tr(config.langue, "Débloqués", "Unlocked") : tr(config.langue, "Verrouillés", "Locked")}</button>
          {/each}
        </div>
        <p class="stats-feedback" role="status">{visibleBadges.length} / {progress.total} {tr(config.langue, "succès affichés", "achievements shown")}</p>
      </div>
      <label class="ligne-masques">
        <input type="checkbox" bind:checked={afficherMasques} />
        {tr(config.langue, "Afficher les succès masqués", "Show hidden achievements")} ({hiddenCount})
      </label>
      {#if visibleBadges.length === 0}
        <div class="badge-filter-panel" role="status">
          <p>{tr(config.langue, "Aucun succès ne correspond aux filtres.", "No achievements match your filters.")}</p>
          <button type="button" class="sous-onglet" onclick={() => { badgeQuery = ""; badgeFilter = "all"; afficherMasques = true; }}>{tr(config.langue, "Afficher tous les succès", "Show all achievements")}</button>
        </div>
      {/if}
      {#each ["tirage", "progression", "collection", "special"] as cat}
        {@const categoryProgress = badgeProgress(BADGE_DEFINITIONS.filter(b => b.categorie === cat), unlocked)}
        {@const defsCategorie = visibleBadges.filter(b => b.categorie === cat)}
        {#if defsCategorie.length > 0}
          <div class="groupe-succes">
            <p class="titre-groupe">{config.langue === "en" ? ({ tirage: "Draws", progression: "Progression", collection: "Collection", special: "Special" } as Record<CategorieBadge, string>)[cat as CategorieBadge] : LABELS_CATEGORIE[cat as CategorieBadge]} <span class="group-count">{categoryProgress.count}/{categoryProgress.total}</span></p>
            <div class="grille-badges">
              {#each defsCategorie as def (def.id)}
                {@const debloque = estDebloque(def.id)}
                {@const masque = estMasque(def.id)}
                {@const couleur = def.palier ? COULEURS_PALIER[def.palier] : "var(--accent)"}
                <div
                  class="carte-badge"
                  class:verrouille={!debloque}
                  class:masque

                >
                  <span class="badge-sheen" data-badge-sheen aria-hidden="true"></span>
                  <button type="button" class="btn-oeil" onclick={() => basculerMasque(def.id)} aria-label={masque ? tr(config.langue, "Réafficher", "Show again") : tr(config.langue, "Masquer", "Hide")} title={masque ? tr(config.langue, "Réafficher", "Show again") : tr(config.langue, "Masquer", "Hide")}>
                    {#if masque}<EyeOff size={12} strokeWidth={2.2} />{:else}<Eye size={12} strokeWidth={2.2} />{/if}
                  </button>
                  <button type="button" class="badge-open" onclick={() => (badgeAgrandi = def)}>
                  <span
                    class="icone-badge"
                    class:verrouille={!debloque}
                    style={debloque ? `color: ${couleur};` : ""}
                  >
                    <svg class="badge-medal" viewBox="0 0 54 54" fill="none" aria-hidden="true"><path class="badge-facets" d="M27 2 44 10 52 27 44 44 27 52 10 44 2 27 10 10Z M27 2 27 10 M44 10 39 15 M52 27 44 27 M44 44 39 39 M27 52 27 44 M10 44 15 39 M2 27 10 27 M10 10 15 15" stroke="currentColor" stroke-width="1.2" opacity=".8"/><circle cx="27" cy="27" r="25" stroke="currentColor" stroke-dasharray="2 4" opacity=".55"/><circle cx="27" cy="27" r="21" stroke="currentColor" opacity=".35"/></svg>
                    {#if debloque}<Trophy size={22} strokeWidth={2} />{:else}<Lock size={18} strokeWidth={2} />{/if}
                  </span>
                  {#if def.palier}
                    <span class="puce-palier" style="background: color-mix(in srgb, {couleur} 25%, transparent); color: var(--studio-text, var(--text)); border: 1px solid {couleur};">
                      {LABELS_PALIER[def.palier]}
                    </span>
                  {/if}
                  <span class="label-badge">{def.label}</span>
                  <span class="description-badge">{def.description}</span>
                  {#if debloque}
                    {@const date = dateDebloque(def.id)}
                    {#if date}<span class="date-badge">{tr(config.langue, "Débloqué le", "Unlocked on")} {formaterDate(date)}</span>{/if}
                  {:else}<span class="date-badge locked-label">{tr(config.langue, "Verrouillé", "Locked")}</span>{/if}
                  </button>
                </div>
              {/each}
            </div>
          </div>
        {/if}
      {/each}
    </div>
  {/if}
</section>

{#if badgeAgrandi}
  {@const couleur = badgeAgrandi.palier ? COULEURS_PALIER[badgeAgrandi.palier] : "var(--accent)"}
  {@const debloque = estDebloque(badgeAgrandi.id)}
  <dialog class="carte-agrandie" use:openBadgeDialog={() => (badgeAgrandi = null)} class:material-modern={modernMaterial} aria-labelledby="badge-title" aria-describedby="badge-description" oncancel={(e) => { e.preventDefault(); badgeAgrandi = null; }}>
      <button class="fermer-agrandi" onclick={() => (badgeAgrandi = null)} aria-label={tr(config.langue, "Fermer", "Close")}><X size={18} strokeWidth={2.2} /></button>
      <div
        class="icone-agrandie"
        class:verrouille={!debloque}
        style={debloque ? `color: ${couleur};` : ""}
      >
        <svg class="badge-medal" viewBox="0 0 90 90" fill="none" aria-hidden="true" use:drawResultMotion={debloque}><path class="badge-facets" d="M45 3 73 17 87 45 73 73 45 87 17 73 3 45 17 17Z M45 3 45 13 M73 17 66 24 M87 45 77 45 M73 73 66 66 M45 87 45 77 M17 73 24 66 M3 45 13 45 M17 17 24 24" stroke="currentColor" stroke-width="1.5" opacity=".8"/><circle cx="45" cy="45" r="42" stroke="currentColor" stroke-dasharray="3 5" opacity=".4"/><circle data-result-ring cx="45" cy="45" r="37" stroke="currentColor" stroke-width="2" pathLength="1" stroke-dasharray="1" transform="rotate(-90 45 45)" opacity=".65"/></svg>
        {#if debloque}<Trophy size={44} strokeWidth={1.8} />{:else}<Lock size={36} strokeWidth={1.8} />{/if}
      </div>
      {#if badgeAgrandi.palier}
        <span class="puce-palier" style="background: color-mix(in srgb, {couleur} 25%, transparent); color: var(--studio-text, var(--text)); border: 1px solid {couleur};">
          {LABELS_PALIER[badgeAgrandi.palier]}
        </span>
      {/if}
      <p id="badge-title" class="label-agrandi">{badgeAgrandi.label}</p>
      <p id="badge-description" class="description-agrandie">{badgeAgrandi.description}</p>
      {#if debloque}
        {@const date = dateDebloque(badgeAgrandi.id)}
        {#if date}<p class="date-badge">{tr(config.langue, "Débloqué le", "Unlocked on")} {formaterDate(date)}</p>{/if}
      {:else}
        <p class="date-badge">{tr(config.langue, "Pas encore débloqué.", "Not unlocked yet.")}</p>
      {/if}
  </dialog>
{/if}

<style>
  .statistiques {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
  }

  .onglets-sous-vue {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }
  .sous-onglet {
    display: flex;
    align-items: center;
    gap: 6px;
    background: var(--input);
    color: var(--studio-muted, var(--muted));
    border: 1px solid var(--border);
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 0.85rem;
    padding: 6px 14px;
    border-radius: var(--radius-sm);
    cursor: pointer;
    transition: color 0.15s ease, border-color 0.15s ease, background-color 0.15s ease;
  }
  .sous-onglet.active {
    background: var(--studio-top, var(--card));
    box-shadow: inset 0 -2px var(--studio-outline, var(--accent));
    color: var(--studio-text, var(--text));
    border-color: var(--accent);
  }

  .chips-plateforme {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
  .chip-plateforme {
    background: var(--input);
    color: var(--studio-muted, var(--muted));
    border: 1px solid var(--border);
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 0.85rem;
    padding: 6px 14px;
    border-radius: var(--radius-sm);
    cursor: pointer;
    transition: transform 0.2s var(--spring), background-color 0.2s ease, color 0.2s ease;
  }
  .chip-plateforme.active {
    background: var(--accent);
    color: var(--on-accent);
    border-color: var(--accent);
    box-shadow: inset 0 1px #ffffff38, 0 3px 12px color-mix(in srgb, var(--accent) 20%, transparent);
  }

  .vide {
    padding: var(--space-4);
    text-align: center;
    color: var(--studio-muted, var(--muted));
    font-size: 0.9rem;
    border-radius: var(--radius);
    border: 1px solid color-mix(in srgb, var(--border) 70%, transparent);
    background: linear-gradient(155deg, var(--studio-top, var(--card)), var(--studio-bottom, var(--card)));
    box-shadow: inset 0 1px #ffffff12, 0 5px 16px var(--studio-shadow, #00000029);
  }

  .grille-cartes {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(230px, 100%), 1fr));
    gap: var(--space-3);
  }

  .carte-stat {
    padding: var(--space-3);
    min-width: 0;
    overflow-wrap: anywhere;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    border-radius: var(--radius);
    border: 1px solid color-mix(in srgb, var(--border) 70%, transparent);
    background: linear-gradient(155deg, var(--studio-top, var(--card)), var(--studio-bottom, var(--card)));
    box-shadow: inset 0 1px #ffffff12, 0 5px 16px var(--studio-shadow, #00000029);
  }

  .carte-entete {
    min-width:0;
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .carte-titre {
    min-width:0; overflow-wrap:anywhere;
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 0.9rem;
    color: var(--studio-text, var(--text));
    margin: 0;
  }

  .barre-progression {
    height: 12px;
    border:1px solid var(--border);
    background: var(--input);
    border-radius: 4px;
    overflow: hidden;
  }
  .barre-remplie {
    height: 100%;
    background: linear-gradient(90deg, var(--accent), color-mix(in srgb, var(--accent) 60%, var(--success)));
    border-radius: 4px;
    box-shadow: inset 0 1px #ffffff38;
    transition: width 0.35s var(--spring);
  }
  .barre-remplie.succes {
    background: linear-gradient(90deg, var(--success), color-mix(in srgb, var(--success) 60%, var(--accent)));
  }

  .carte-valeur {
    color: var(--studio-muted, var(--muted));
    font-size: 0.82rem;
    margin: 0;
  }

  .carte-compacte {
    align-items: center;
    text-align: center;
  }
  .grand-nombre {
    font-family: var(--font-display);
    font-weight: 700;
    font-size: 2.2rem;
    color: var(--studio-text, var(--text));
    margin: 4px 0 0;
    line-height: 1;
  }
  .carte-sous-titre {
    color: var(--studio-muted, var(--muted));
    font-size: 0.78rem;
    margin: 0;
  }

  /* Heatmap façon "contributions" — grille en colonnes de 7 (une semaine
     par colonne), remplie de haut en bas puis de gauche à droite. */
  .heatmap {
    display: grid;
    grid-template-rows: repeat(7, 1fr);
    grid-auto-flow: column;
    grid-auto-columns: minmax(0, 1fr);
    grid-template-columns: none;
    max-width: 760px;
    align-self: center;
    padding: 5px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--input);
    gap: clamp(1px, .35vw, 3px);
    width: 100%;
    min-width: 0;
  }
  .case-heatmap {
    aspect-ratio: 1;
    min-width: 0;
    border-radius: 3px;
    background: color-mix(in srgb, var(--input) 85%, transparent);
    border: 1px solid color-mix(in srgb, var(--border) 40%, transparent);
  }
  .case-heatmap[data-niveau="1"] { background: color-mix(in srgb, var(--accent) 25%, var(--input)); }
  .case-heatmap[data-niveau="2"] { background: color-mix(in srgb, var(--accent) 48%, var(--input)); }
  .case-heatmap[data-niveau="3"] { background: color-mix(in srgb, var(--accent) 74%, var(--input)); }
  .case-heatmap[data-niveau="4"] { background: var(--accent); }

  .legende-heatmap {
    display: flex;
    align-items: center;
    gap: 4px;
    justify-content: flex-end;
    color: var(--studio-muted, var(--muted));
    font-size: 0.68rem;
    margin-top: 6px;
  }
  .legende-heatmap .case-heatmap {
    width: 10px;
    height: 10px;
    aspect-ratio: auto;
  }

  /* Frise des derniers tirages. */
  .timeline {
    display: flex;
    flex-direction: column;
    gap: 0;
    max-height: 320px;
    overflow-y: auto;
  }
  .ligne-timeline {
    display: flex;
    gap: 10px;
    padding: 5px 0;
    position: relative;
  }
  /* Trait vertical reliant les points, sauf après le dernier. */
  .ligne-timeline:not(:last-child)::before {
    content: "";
    position: absolute;
    left: 4px;
    top: 16px;
    bottom: -5px;
    width: 1px;
    background: color-mix(in srgb, var(--border) 60%, transparent);
  }
  .point-timeline {
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--muted);
    margin-top: 5px;
    flex-shrink: 0;
    z-index: 1;
  }
  .point-timeline.termine { background: var(--success); }
  .point-timeline.encours { background: var(--accent); }
  .contenu-timeline {
    min-width: 0;
    flex: 1;
    overflow-wrap: anywhere;
  }
  .nom-timeline {
    display: flex;
    align-items: center;
    gap: 5px;
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 0.84rem;
    color: var(--studio-text, var(--text));
    margin: 0;
  }
  .nom-timeline :global(svg) { flex: none; }
  .meta-timeline {
    color: var(--studio-muted, var(--muted));
    font-size: 0.72rem;
    margin: 1px 0 0;
  }

  .succes-contenu {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  .chargement-succes {
    color: var(--studio-muted, var(--muted));
    font-size: 0.85rem;
    text-align: center;
  }
  .titre-groupe {
    display:flex; align-items:center; justify-content:space-between; gap:8px;
    font-family: var(--font-display);
    font-weight: 700;
    font-size: 0.82rem;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--studio-muted, var(--muted));
    margin: 0 0 8px;
  }
  .ligne-masques {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--studio-muted, var(--muted));
    font-size: 0.8rem;
    cursor: pointer;
  }
  .grille-badges {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(160px, 100%), 1fr));
    gap: var(--space-2);
  }
  .carte-badge {
    position: relative;
    padding: 0;
    overflow: hidden;
    min-width: 0;
    overflow-wrap: anywhere;
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: 4px;
    transition: opacity 0.2s ease, transform 0.15s ease;
    border-radius: var(--radius);
    border: 1px solid color-mix(in srgb, var(--border) 70%, transparent);
    background: linear-gradient(155deg, var(--studio-top, var(--card)), var(--studio-bottom, var(--card)));
    box-shadow: inset 0 1px #ffffff12, 0 5px 16px var(--studio-shadow, #00000029);
    font-family: inherit;
    width: 100%;
  }
  .carte-badge.verrouille {
    border-style: dashed;
  }
  .carte-badge.masque {
    background: var(--input);
  }
  .btn-oeil {
    position: absolute;
    top: 6px;
    right: 6px;
    z-index: 2;
    background: var(--input);
    border: none;
    border-radius: 50%;
    width: 30px;
    height: 30px;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--studio-muted, var(--muted));
    cursor: pointer;
    opacity: .8;
    transition: opacity 0.15s ease, color 0.15s ease;
  }
  .carte-badge:hover .btn-oeil, .carte-badge:focus-within .btn-oeil {
    opacity: 1;
  }
  .btn-oeil:hover {
    color: var(--studio-text, var(--text));
  }
  .icone-badge {
    position:relative;
    width: 54px;
    height: 54px;
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    background: color-mix(in srgb, var(--accent) 20%, transparent);
    color: var(--accent);
    margin-bottom: 2px;
  }
  .icone-badge.verrouille {
    background: color-mix(in srgb, var(--muted) 15%, transparent);
    color: var(--studio-muted, var(--muted));
  }
  .puce-palier {
    font-family: var(--font-display);
    font-weight: 700;
    font-size: 0.62rem;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    padding: 2px 8px;
    border-radius: 999px;
  }
  .label-badge {
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 0.82rem;
    color: var(--studio-text, var(--text));
    margin: 0;
  }
  .description-badge {
    color: var(--studio-muted, var(--muted));
    font-size: 0.72rem;
    margin: 0;
  }
  .date-badge {
    color: var(--studio-ink, var(--accent));
    font-size: 0.68rem;
    margin: 2px 0 0;
  }

  .carte-agrandie {
    position: fixed;
    inset: 0;
    margin: auto;
    max-width: none;
    width: min(390px, calc(100vw - 24px));
    max-height: calc(100dvh - 24px);
    overflow: auto;
    overflow-wrap: anywhere;
    padding: var(--space-5) var(--space-4);
    text-align: center;
    gap: 8px;
    border-radius: var(--radius);
    border: 1px solid color-mix(in srgb, var(--border) 70%, transparent);
    background: linear-gradient(155deg, var(--studio-top, var(--card)), var(--studio-bottom, var(--card)));
    box-shadow: 0 20px 50px rgba(0, 0, 0, 0.4);
  }
  .carte-agrandie { color:var(--studio-text,var(--text)); }
  .carte-agrandie[open] { display:flex; flex-direction:column; align-items:center; }
  .carte-agrandie::backdrop { background:rgba(0,0,0,.60); }
  .fermer-agrandi {
    position: absolute;
    top: 10px;
    right: 10px;
    background: transparent;
    border: none;
    color: var(--studio-muted, var(--muted));
    cursor: pointer;
    padding: 4px;
  }
  .fermer-agrandi:hover {
    color: var(--studio-text, var(--text));
  }
  .icone-agrandie {
    position:relative;
    width: 90px;
    height: 90px;
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    background: color-mix(in srgb, var(--accent) 20%, transparent);
    color: var(--accent);
    margin-bottom: 4px;
  }
  .icone-agrandie.verrouille {
    background: color-mix(in srgb, var(--muted) 15%, transparent);
    color: var(--studio-muted, var(--muted));
  }
  .label-agrandi {
    font-family: var(--font-display);
    font-weight: 700;
    font-size: 1.15rem;
    color: var(--studio-text, var(--text));
    margin: 4px 0 0;
  }
  .description-agrandie {
    color: var(--studio-muted, var(--muted));
    font-size: 0.88rem;
    margin: 0;
    line-height: 1.4;
  }
  .sous-onglet, .chip-plateforme { min-width: 0; max-width: 100%; overflow-wrap: anywhere; }
  .sous-onglet:disabled { cursor: wait; opacity: 1; }
  .sous-onglet:focus-visible, .chip-plateforme:focus-visible, .badge-open:focus-visible,
  .btn-oeil:focus-visible, .fermer-agrandi:focus-visible {
    outline: 2px solid var(--studio-outline, var(--accent)); outline-offset: 2px;
  }
  .erreur-succes {
    margin: 0; padding: 10px 12px; border: 1px solid var(--danger); border-radius: var(--radius-sm);
    background: var(--input); color: var(--studio-text, var(--text)); font-size: .82rem; overflow-wrap: anywhere;
  }
  .metric-percent { flex:none; margin-left:auto; font-size:1.35rem; font-weight:700; font-variant-numeric:tabular-nums; color:var(--studio-text,var(--text)); }
  .stats-feedback { margin:0; color:var(--studio-muted,var(--muted)); font-size:.8rem; overflow-wrap:anywhere; }
  .badge-overview { display:flex; align-items:center; gap:clamp(12px,3vw,24px); padding:clamp(14px,3vw,22px); border:1px solid var(--border); border-radius:var(--radius); background:radial-gradient(ellipse at 0% 0%,color-mix(in srgb,var(--accent) 13%,transparent),transparent 70%),linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); box-shadow:inset 0 1px #ffffff18,0 6px 18px var(--studio-shadow,#00000029); }
  .badge-progress-ring { width:84px; height:84px; flex:none; }
  .badge-ring-track { stroke:var(--input); }
  .badge-ring-value { stroke:var(--studio-ink,var(--accent)); transition:stroke-dasharray .35s ease; }
  .badge-progress-ring text { fill:var(--studio-text,var(--text)); font-size:17px; font-weight:700; font-variant-numeric:tabular-nums; }
  .badge-overview-copy { min-width:0; overflow-wrap:anywhere; }
  .badge-overview-number { margin:3px 0; font-size:clamp(1.45rem,3vw,2rem); font-weight:700; color:var(--studio-text,var(--text)); font-variant-numeric:tabular-nums; }
  .group-count { font-variant-numeric:tabular-nums; color:var(--studio-ink,var(--accent)); }
  .badge-open { width:100%; min-width:0; height:100%; display:flex; flex-direction:column; align-items:center; text-align:center; gap:5px; background:none; color:inherit; border:0; padding:16px 10px 14px; cursor:pointer; font:inherit; overflow-wrap:anywhere; }
  .badge-open:focus-visible { outline-offset:-3px; border-radius:var(--radius); }
  .badge-sheen { position:absolute; inset:0 0 auto; height:2px; opacity:0; background:linear-gradient(90deg,transparent,var(--studio-outline,var(--accent)),transparent); pointer-events:none; }
  .badge-medal { position:absolute; inset:0; width:100%; height:100%; pointer-events:none; }
  .locked-label { color:var(--studio-muted,var(--muted)); }
  .btn-oeil:focus-visible { opacity:1; }
  @media (forced-colors: active) { .badge-ring-value { stroke:Highlight; } .badge-ring-track { stroke:GrayText; } .badge-medal { color:CanvasText; } .badge-sheen { display:none; } }
  @media (prefers-reduced-motion: reduce) { .badge-ring-value { transition:none; }
    .sous-onglet, .chip-plateforme, .barre-remplie, .carte-badge, .btn-oeil { transition: none; }
    .chip-plateforme:hover, .carte-badge:hover { transform: none; }
  }

  /* T8J — Crystal Metrics & Medals. Static local optics; no new animation loop. */
  .onglets-sous-vue, .chips-plateforme {
    padding: 5px; border: 1px solid var(--border); border-radius: var(--radius);
    background: linear-gradient(155deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card)));
    box-shadow: inset 0 1px color-mix(in srgb,var(--text) 9%,transparent);
  }
  .sous-onglet, .chip-plateforme { min-height: 36px; }
  .sous-onglet.active {
    background: linear-gradient(160deg,var(--studio-top,var(--card)),var(--input));
    box-shadow: inset 0 1px color-mix(in srgb,var(--text) 12%,transparent), inset 0 -3px var(--studio-outline,var(--accent));
  }
  .sous-onglet:disabled { border-style:dashed; color:var(--studio-muted,var(--muted)); }
  /* Four fixed metrics: balanced two-column composition, one when narrow. */
  .grille-cartes { grid-template-columns: repeat(auto-fit,minmax(min(100%,max(230px,calc((100% - var(--space-3)) / 2))),1fr)); }
  @media (min-width: 1500px) {
    .grille-cartes { grid-template-columns: repeat(4, minmax(0, 1fr)); }
  }
  .carte-stat, .badge-overview {
    border-color: color-mix(in srgb,var(--accent) 15%,var(--border));
    background: linear-gradient(155deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card)));
    box-shadow: inset 0 1px color-mix(in srgb,var(--text) 12%,transparent), inset 0 -1px color-mix(in srgb,var(--text) 5%,transparent), 0 3px 8px var(--studio-shadow,#0002);
  }
  .carte-entete { flex-wrap:wrap; }
  .carte-entete > :global(svg) {
    box-sizing:content-box; flex:none; padding:6px; border-radius:10px;
    border:1px solid var(--border); color:var(--studio-ink,var(--accent));
    background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--input));
    box-shadow:inset 0 1px color-mix(in srgb,var(--text) 12%,transparent);
  }
  .carte-titre { flex:1 1 90px; }
  .metric-remaining { margin:0; color:var(--studio-muted,var(--muted)); font-size:.8rem; font-variant-numeric:tabular-nums; overflow-wrap:anywhere; }
  .metric-percent.metric-complete { color:var(--success); }
  .badge-overview.metric-complete .badge-ring-value { stroke:var(--success); }
  .metric-percent { font-family:var(--font-display); font-size:clamp(1.3rem,2.1vw,1.65rem); }
  .barre-progression { height:14px; border-radius:999px; box-shadow:inset 0 2px 3px var(--studio-shadow,#0002); }
  .barre-remplie { border-radius:inherit; background:linear-gradient(180deg,color-mix(in srgb,var(--accent) 88%,var(--glossy-tint,white)),var(--accent) 55%,color-mix(in srgb,var(--accent) 82%,var(--darkbg))); box-shadow:inset 0 1px #ffffff38; transition:width 180ms var(--ui-ease); }
  .barre-remplie.succes { background:linear-gradient(180deg,color-mix(in srgb,var(--success) 88%,var(--glossy-tint,white)),var(--success) 55%,color-mix(in srgb,var(--success) 82%,var(--darkbg))); }
  .grand-nombre { font-variant-numeric:tabular-nums; letter-spacing:-.025em; font-size:clamp(2rem,4vw,2.65rem); }
  .carte-compacte .carte-entete { justify-content:center; }
  .carte-compacte .carte-titre { flex:0 1 auto; }
  .ligne-timeline { gap:12px; padding:7px 3px; }
  .ligne-timeline:not(:last-child)::before { left:7px; top:19px; bottom:-7px; }
  .point-timeline { border:2px solid var(--studio-top,var(--card)); box-shadow:0 0 0 1px var(--studio-outline,var(--accent)); }
  .badge-overview { background:radial-gradient(ellipse at 0% 0%,color-mix(in srgb,var(--accent) 9%,transparent),transparent 65%),linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); }
  .badge-progress-ring { padding:4px; border-radius:50%; border:1px solid var(--border); background:var(--input); }
  .badge-ring-value { transition:stroke-dasharray 180ms var(--ui-ease); }
  .titre-groupe { padding:6px 0; border-bottom:1px solid var(--border); }
  .group-count { padding:3px 8px; border:1px solid var(--border); border-radius:999px; background:var(--input); }
  .carte-badge { border-color:var(--border); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 10%,transparent),0 2px 5px var(--studio-shadow,#0002); transition:transform 150ms var(--ui-ease),border-color 150ms ease; }
  .carte-badge.masque { background:var(--input); }
  .carte-badge.verrouille { border-style:dashed; }
  .badge-open { padding:26px 10px 14px; }
  .icone-badge, .icone-agrandie {
    background:radial-gradient(circle at 34% 23%,color-mix(in srgb,currentColor 24%,var(--studio-top,var(--card))),var(--input) 78%);
    box-shadow:inset 0 1px color-mix(in srgb,var(--text) 20%,transparent),inset 0 -2px color-mix(in srgb,var(--text) 8%,transparent),0 2px 5px var(--studio-shadow,#0002);
    border:1px solid color-mix(in srgb,currentColor 55%,var(--border));
  }
  .icone-badge.verrouille, .icone-agrandie.verrouille { background:var(--input); border-style:dashed; box-shadow:none; }
  .icone-badge > :global(svg:not(.badge-medal)), .icone-agrandie > :global(svg:not(.badge-medal)) { color:var(--studio-text,var(--text)); }
  .icone-badge.verrouille > :global(svg:not(.badge-medal)), .icone-agrandie.verrouille > :global(svg:not(.badge-medal)) { color:var(--studio-muted,var(--muted)); }
  .icone-badge .badge-medal { transition:transform 240ms var(--ui-ease); }
  .btn-oeil { border:1px solid var(--border); opacity:1; }
  .fermer-agrandi { display:grid; place-items:center; width:36px; height:36px; border:1px solid var(--border); border-radius:10px; background:var(--input); }
  .carte-agrandie { border-color:color-mix(in srgb,var(--accent) 20%,var(--border)); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 15%,transparent),0 20px 50px #0005; }
  .carte-badge:focus-within { border-color:var(--studio-outline,var(--accent)); }
  @media (hover:hover) and (pointer:fine) and (prefers-reduced-motion:no-preference) and (forced-colors:none) {
    .chip-plateforme:hover { transform:translateY(-1px); }
    .carte-badge:hover { transform:translateY(-1px); border-color:var(--studio-outline,var(--accent)); }
    .badge-open:hover .icone-badge:not(.verrouille) .badge-medal { transform:rotate(18deg); }
  }
  @media (prefers-reduced-motion:reduce), (forced-colors:active) {
    .chip-plateforme,.carte-badge,.icone-badge .badge-medal,.badge-ring-value,.barre-remplie { transition:none; transform:none; }
    .chip-plateforme:hover,.carte-badge:hover,.badge-open:hover .icone-badge .badge-medal { transform:none; }
  }
  @media (forced-colors:active) {
    .onglets-sous-vue,.chips-plateforme,.carte-stat,.badge-overview,.carte-badge,.carte-agrandie,.heatmap,.badge-progress-ring,.icone-badge,.icone-agrandie,.btn-oeil,.fermer-agrandi,.group-count { border-color:CanvasText; background:Canvas; color:CanvasText; box-shadow:none; }
    .sous-onglet.active,.chip-plateforme.active { border:2px solid Highlight; background:Canvas; color:CanvasText; box-shadow:none; }
    .sous-onglet:disabled { color:GrayText; }
    .metric-percent.metric-complete { color:CanvasText; }
    .badge-overview.metric-complete .badge-ring-value { stroke:Highlight; }
    .barre-progression { border-color:CanvasText; background:Canvas; box-shadow:none; }
    .barre-remplie,.barre-remplie.succes { background:Highlight; forced-color-adjust:none; box-shadow:none; }
    .case-heatmap { background:Canvas; border-color:CanvasText; forced-color-adjust:none; }
    .case-heatmap[data-niveau="1"] { border:1px dotted Highlight; background:Canvas; }
    .case-heatmap[data-niveau="2"] { border:2px solid Highlight; background:Canvas; }
    .case-heatmap[data-niveau="3"] { background:Highlight; border-color:Canvas; }
    .case-heatmap[data-niveau="4"] { background:Highlight; border-color:Highlight; }
    .point-timeline { box-shadow:none; border-color:CanvasText; }
    .sous-onglet:focus-visible,.chip-plateforme:focus-visible,.badge-open:focus-visible,.btn-oeil:focus-visible,.fermer-agrandi:focus-visible { outline-color:Highlight; }
  }

  /* A09 — independent static materials and bounded activity geometry. */
  .stat-activity-grid { display:grid; grid-template-columns:minmax(0,1fr); gap:var(--space-3); min-width:0; }
  @media (min-width:1250px) { .stat-activity-grid.has-timeline { grid-template-columns:minmax(0,1.25fr) minmax(0,1fr); align-items:start; } }
  .carte-stat,.carte-badge,.badge-overview,.carte-agrandie,.onglets-sous-vue,.chips-plateforme {
    min-width:0;
  }
  .badge-facets { display:none; }
  @media (forced-colors:none) {
    /* Only non-Classic surfaces override the original cascade. */
    .material-modern .carte-stat,.material-modern .carte-badge:not(.masque),.material-modern .badge-overview,.material-modern.carte-agrandie,.material-modern .onglets-sous-vue,.material-modern .chips-plateforme {
      background:var(--gd-material-panel, var(--card)); box-shadow:var(--gd-material-depth,none);
    }
    .material-modern .badge-facets { display:block; }
    .material-modern .icone-badge:not(.verrouille),.material-modern .icone-agrandie:not(.verrouille) {
      background:linear-gradient(145deg,color-mix(in srgb,currentColor 28%,var(--studio-top,var(--card))),var(--input) 48%,color-mix(in srgb,currentColor 14%,var(--card)) 49%,var(--input));
    }
  }
  .carte-agrandie { box-sizing:border-box; }
  .carte-agrandie > * { flex-shrink:0; max-width:100%; }
  .badge-open > * { max-width:100%; }
  @media (max-width:380px) { .badge-overview { flex-wrap:wrap; } .badge-overview-copy { flex:1 1 125px; } }
  /* Q23 — static presentation, no polling or additional animation. */
  .stats-filter-row { display:flex; flex-wrap:wrap; gap:6px; min-width:0; }
  .stats-filter-row .sous-onglet { min-height:36px; }
  .activity-metrics { display:grid; grid-template-columns:repeat(3,minmax(0,1fr)); gap:6px; }
  .activity-metrics > div { display:grid; gap:4px; padding:8px; border:1px solid var(--border); background:var(--input); border-radius:var(--radius-sm); min-width:0; }
  .activity-metrics strong { color:var(--studio-text,var(--text)); font-size:clamp(.95rem,2vw,1.35rem); font-variant-numeric:tabular-nums; overflow-wrap:anywhere; }
  .activity-metrics span { color:var(--studio-muted,var(--muted)); font-size:.75rem; overflow-wrap:anywhere; }
  .heatmap.period-short { max-width:160px; align-self:flex-start; }
  .heatmap.period-medium { max-width:390px; align-self:flex-start; }
  .badge-filter-panel { display:flex; flex-direction:column; gap:8px; padding:12px; border:1px solid var(--border); border-radius:var(--radius-md,10px); background:var(--card); min-width:0; }
  .badge-search-label { display:grid; gap:6px; color:var(--studio-text,var(--text)); font-size:.84rem; }
  .badge-search { width:100%; min-width:0; min-height:40px; box-sizing:border-box; background:var(--input); color:var(--text); border:1px solid var(--border); border-radius:var(--radius-sm); padding:8px 12px; font:inherit; }
  .badge-search:focus-visible,.stats-filter-row .sous-onglet:focus-visible { outline:2px solid var(--accent); outline-offset:2px; }
  @media (forced-colors:active) { .badge-search:focus-visible,.stats-filter-row .sous-onglet:focus-visible { outline-color:Highlight; } .activity-metrics > div,.badge-filter-panel,.badge-search { background:Canvas; color:CanvasText; border-color:CanvasText; } }
</style>
