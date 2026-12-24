<script lang="ts">
  import { modalWindowDrag } from "./native-modal-drag";
  import { createSettingsSaveTracker, type SettingsSaveStatus } from "./settings-save";
  import { parsePlayHours, challengeSummary } from "./game-detail";
  import { drawResultMotion } from "./theme-motion.mjs";
  import { motionDuration, detailControlMotion, saveConfirmationMotion } from "./ui-motion";
  import { accentForeground } from "./themes";
  import { sameCoverSearch, type CoverSearchIdentity } from "./cover-source";
  import CoverImage from "./CoverImage.svelte";
  import SteamCoverPreview from "./SteamCoverPreview.svelte";
  import { steamStoreLink } from "./steam-cover";
  import { isPublicSteamGridPage, steamGridArtworkId, steamGridArtworkIdFromPage, steamGridArtworkLink } from "./steamgriddb-search";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { effectiveMaterial } from "./materials";
  import MenuContextuel from "./MenuContextuel.svelte";
  import type { ActionMenu } from "./menu-contextuel";
  import { Trash2, X, FolderOpen, Search, Loader2, Heart, Plus, ListChecks, SquareCheck, Square, Award, ExternalLink, Pencil, Check, Download, AlertTriangle, Clock } from "@lucide/svelte";
  import { fly } from "svelte/transition";
  import { onMount } from "svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import SteamGridDBPanel from "./SteamGridDBPanel.svelte";
  import { api, withComposite, compositeActive, type RawgGame } from "./api";
  import type { AppConfig, Game, StatutJeu } from "./types";
  import { ICONE_NOTATION_COMPOSANTS, ICONE_NOTATION_LABELS, ICONE_NOTATION_ORDER } from "./icones-notation";
  import { tr, labelStatut } from "./i18n";

  let {
    game,
    platformId,
    config,
    confirmer,
    onSave,
    onDelete,
    onClose,
    onConfigChange,
  }: {
    game: Game;
    platformId: string;
    config: AppConfig;
    confirmer: (message: string) => Promise<boolean>;
    onSave: (patch: Partial<Game>, target: { gameId: string; platformId: string }) => void | Promise<void>;
    onDelete: () => void;
    onClose: () => void;
    onConfigChange: (cfg: AppConfig) => void | Promise<void>;
  } = $props();

  const IconeNote = $derived(ICONE_NOTATION_COMPOSANTS[config.iconeNotation]);

  // Fiche "statique" par défaut (consultation) — les outils de recherche de
  // jaquette (RAWG/Steam/SteamGridDB, choisir un fichier) et les champs
  // texte libres ne s'affichent qu'en mode édition, pour une vue plus
  // légère au quotidien. Statut/note/marqueurs/défis restent interactifs
  // dans les deux modes : ce sont des bascules rapides, pas de l'édition.
  let mode = $state<"consultation" | "edition">("consultation");
  let ficheDialog: HTMLDialogElement;
  let alive = true;
  let gameSaveState = $state<SettingsSaveStatus>("idle");
  let configSaveState = $state<SettingsSaveStatus>("idle");
  const detailMotionEnabled = $derived(config.fxPerformanceProfile !== "eco");
  const detailSaveStatus = $derived<SettingsSaveStatus>(
    gameSaveState === "error" || configSaveState === "error" ? "error" :
    gameSaveState === "saving" || configSaveState === "saving" ? "saving" :
    gameSaveState === "saved" || configSaveState === "saved" ? "saved" : "idle"
  );
  let hoursInvalid = $state(false);
  const progress = $derived(challengeSummary(game.defis));
  const gameWrites = createSettingsSaveTracker(
    ({ patch, target }: { patch: Partial<Game>; target: { gameId: string; platformId: string } }) => onSave(patch, target),
    status => { gameSaveState = status; });
  const configWrites = createSettingsSaveTracker((cfg: AppConfig) => onConfigChange(cfg), status => { configSaveState = status; });
  function persistGame(patch: Partial<Game>, target = { gameId: game.id, platformId }) {
    return gameWrites.save({ patch, target });
  }
  function saveDetails(patch: Partial<Game>) { void persistGame(patch).catch(() => {}); }
  function saveConfig(cfg: AppConfig) { void configWrites.save(cfg).catch(() => {}); }
  function changeHours(input: HTMLInputElement) {
    const parsed = parsePlayHours(input.value, input.validity.badInput);
    hoursInvalid = !parsed.ok;
    if (parsed.ok) saveDetails({ heuresJouees: parsed.value });
  }
  onMount(() => {
    // L'API top-layer échappe à la barre intégrée et au scroll de la fiche.
    ficheDialog.showModal();
    return () => { alive = false; gameWrites.dispose(); configWrites.dispose(); if (ficheDialog?.open) ficheDialog.close(); };
  });

  // svelte-ignore state_referenced_locally -- intentionnel : valeur de
  // départ pratique (nom du jeu), l'utilisateur doit ensuite pouvoir taper
  // sa propre recherche sans qu'elle soit réécrasée si `game` se met à jour.
  let rechercheRawg = $state(game.nom);
  // svelte-ignore state_referenced_locally
  let titreSaisi = $state(game.nom);
  let renameBusy = $state(false);
  let removeArmed = $state<{ gameId: string; platformId: string; cover: string } | null>(null);
  const removalCurrent = $derived(removeArmed !== null && removeArmed.gameId === game.id && removeArmed.platformId === platformId && removeArmed.cover === game.cover);
  function armRemoveCover() {
    if (!alive || mode !== "edition" || telechargementEnCours || sgdbPanelOpen || compositeActive() || !game.cover) return;
    removeArmed = { gameId: game.id, platformId, cover: game.cover };
  }
  let linkedSteam = $derived(steamStoreLink(game.steamAppId));
  let linkedArtwork = $derived(game.cover ? steamGridArtworkLink(game.steamGridArtworkId) : null);
  async function renommerJeu() {
    const nom = titreSaisi.trim();
    if (!nom || nom === game.nom || renameBusy) return;
    renameBusy = true;
    const previousName = game.nom;
    try { await persistGame({ nom }); titreSaisi = nom; if (rechercheRawg === previousName) { rechercheRawg = nom; invalidateCoverResults(); } } catch { /* existing save status */ }
    finally { renameBusy = false; }
  }
  async function retirerJaquette() {
    if (!alive || mode !== "edition" || telechargementEnCours || sgdbPanelOpen || compositeActive()) return;
    const target = removeArmed;
    removeArmed = null;
    if (!target || target.gameId !== game.id || target.platformId !== platformId || target.cover !== game.cover) return;
    telechargementEnCours = true; messageCover = null; erreurRawg = null;
    try { await persistGame({ cover: null }, { gameId: target.gameId, platformId: target.platformId }); }
    catch (e) { erreurRawg = String(e); }
    finally { telechargementEnCours = false; }
  }
  type SourceCover = "rawg" | "steam";

  const SOURCES_INFO: Record<SourceCover, { label: string; aideFr: string; aideEn: string; needsKey: boolean }> = {
    steam: { label: "Steam", aideFr: "Jeux Steam/PC uniquement, aucune clé requise.", aideEn: "Steam/PC games only, no API key required.", needsKey: false },
    rawg: { label: "RAWG", aideFr: "Illustrations RAWG (souvent horizontales), clé API requise.", aideEn: "RAWG artwork (often landscape), API key required.", needsKey: true },
  };

  // Seules les sources activées dans Options > Connexion sont proposées ici.
  const sourcesDisponibles = $derived(
    (Object.keys(SOURCES_INFO) as SourceCover[]).filter((s) => config.sourcesCoverActives[s])
  );

  function aUneCle(s: SourceCover): boolean {
    if (s === "rawg") return !!config.rawgApiKey.trim();
    return true;
  }

  // Steam (sans clé) toujours disponible ; RAWG/SteamGridDB seulement si une
  // clé est renseignée — sert de défaut le plus utile selon ce qui est déjà
  // prêt et activé.
  // svelte-ignore state_referenced_locally -- valeur de départ pratique,
  // l'utilisateur peut ensuite changer de source manuellement sans qu'elle
  // soit réécrasée.
  let sourceCover = $state<SourceCover>(
    sourcesDisponibles.find((s) => aUneCle(s)) ?? sourcesDisponibles[0] ?? "steam"
  );
  let resultatsRawg = $state<RawgGame[] | null>(null);
  let resultIdentity = $state<CoverSearchIdentity | null>(null);
  // An equal query is not necessarily the same request (A → B → A).
  // Keep the in-flight request bounded; invalidate its publication, not its IPC.
  let coverSearchEpoch = 0;
  function invalidateCoverResults() {
    coverSearchEpoch++;
    resultIdentity = null;
    resultatsRawg = null;
    erreurRawg = null;
  }
  function toggleEditMode() {
    if (telechargementEnCours) return;
    invalidateCoverResults();
    removeArmed = null;
    mode = mode === "consultation" ? "edition" : "consultation";
    hoursInvalid = false;
  }
  const searchIdentity = (): CoverSearchIdentity => ({ source: sourceCover, query: rechercheRawg.trim(), gameId: game.id, platformId });
  const resultsCurrent = $derived(sameCoverSearch(resultIdentity, searchIdentity()) && config.sourcesCoverActives[sourceCover]);
  let rawgEnCours = $state(false);
  let telechargementEnCours = $state(false);
  let erreurRawg = $state<string | null>(null);
  let messageCover = $state<string | null>(null);
  let sgdbPanelOpen = $state(false);
  let studioSource = $state<"steam" | "steamgriddb" | "igdb">("steam");
  let coverMenu = $state<{ x: number; y: number; actions: ActionMenu[] } | null>(null);
  let nouveauDefi = $state("");
  let urlCollee = $state("");


  function majStatut(statut: StatutJeu) {
    saveDetails({ statut });
  }
  function majNote(note: number) {
    saveDetails({ note: note === game.note ? 0 : note }); // re-cliquer sur la même étoile efface la note
  }

  function ajouterDefiLocal() {
    const texte = nouveauDefi.trim();
    if (!texte) return;
    saveDetails({ defis: [...game.defis, { id: crypto.randomUUID(), texte, complete: false }] });
    nouveauDefi = "";
  }
  function basculerDefiLocal(defiId: string) {
    saveDetails({ defis: game.defis.map((d) => (d.id === defiId ? { ...d, complete: !d.complete } : d)) });
  }
  function supprimerDefiLocal(defiId: string) {
    saveDetails({ defis: game.defis.filter((d) => d.id !== defiId) });
  }

  async function choisirFichierLocal() {
    if (!alive || telechargementEnCours || sgdbPanelOpen || compositeActive()) return;
    removeArmed = null;
    erreurRawg = null;
    messageCover = null;
    telechargementEnCours = true;
    try {
      await withComposite(async () => {
      const target = { gameId: game.id, platformId };
      const selection = await open({
        multiple: false,
        filters: [{ name: "Images", extensions: ["jpg", "jpeg", "png", "webp", "gif"] }],
      });
      if (!selection || Array.isArray(selection)) return;
      const chemin = await api.saveLocalCover(target.platformId, target.gameId, selection);
      await persistGame({ cover: chemin }, target);
      messageCover = tr(config.langue, "Image enregistrée ! Tu peux maintenant fermer la fiche : elle sera aussi visible dans la Bibliothèque.", "Image saved! You can now close this game detail; it is also available in the library.");
      });
    } catch (e) {
      erreurRawg = `${tr(config.langue, "Impossible d'importer cette image", "Cannot import this image")} : ${String(e)}`;
    } finally {
      telechargementEnCours = false;
    }
  }

  // HF5 : recherche SteamGridDB dans un vrai atelier interne qui reste ouvert
  // même sans clé API. Aucune nouvelle WebView ni fermeture automatique.
  function ouvrirAtelier(source: "steam" | "steamgriddb" | "igdb") {
    if (!alive || telechargementEnCours || sgdbPanelOpen || compositeActive()) return;
    removeArmed = null;
    studioSource = source;
    sgdbPanelOpen = true;
    erreurRawg = null;
    messageCover = null;
  }

  function chercherSteamGridDB() { if (config.sourcesCoverActives.steamgriddb) ouvrirAtelier("steamgriddb"); }
  function chercherJaquette() { ouvrirAtelier(config.sourcesCoverActives.steam ? "steam" : config.sourcesCoverActives.igdb ? "igdb" : "steamgriddb"); }
  function chercherIGDB() {
    if (!config.sourcesCoverActives.igdb || !alive || telechargementEnCours || sgdbPanelOpen || compositeActive()) return;
    ouvrirAtelier("igdb");
  }

  async function imageSteamGridDBAppliquee(path: string, target: { gameId: string; platformId: string }, steamAppId?: number, artworkId?: string) {
    const id = steamGridArtworkId(artworkId);
    await persistGame({ cover: path, ...(steamStoreLink(steamAppId) ? { steamAppId } : {}), ...(id ? { steamGridArtworkId: id } : {}) }, target);
    messageCover = tr(config.langue, "Jaquette enregistrée depuis l’atelier.", "Artwork studio cover saved.");
  }

  // Coller directement l'URL d'une image trouvée sur le web (clic droit sur
  // l'image → « Copier l'adresse de l'image »). Évite l'aller-retour
  // télécharger-puis-resélectionner, qui était le vrai point de friction de
  // la recherche via fenêtre intégrée.
  async function utiliserUrlCollee() {
    const url = urlCollee.trim();
    if (!url || !alive || telechargementEnCours || sgdbPanelOpen || compositeActive()) return;
    if (!/^https?:\/\//i.test(url)) {
      erreurRawg = tr(config.langue, "L’adresse doit commencer par http:// ou https://", "The address must start with http:// or https://");
      return;
    }
    removeArmed = null;
    telechargementEnCours = true;
    erreurRawg = null;
    messageCover = null;
    try {
      await withComposite(async () => {
      const target = { gameId: game.id, platformId };
      const imageUrl = isPublicSteamGridPage(url) ? await api.steamgriddbPublicGridImage(url) : url;
      const chemin = await api.downloadCover(target.platformId, target.gameId, imageUrl);
      const artworkId = steamGridArtworkIdFromPage(url);
      await persistGame({ cover: chemin, ...(artworkId ? { steamGridArtworkId: artworkId } : {}) }, target);
      messageCover = tr(config.langue, "Jaquette téléchargée et enregistrée.", "Cover downloaded and saved.");
      if (urlCollee.trim() === url) urlCollee = "";
      });
    } catch (e) {
      erreurRawg = `${tr(config.langue, "Téléchargement impossible", "Download failed")} : ${e}`;
    } finally {
      telechargementEnCours = false;
    }
  }

  async function rechercherCouverture(sourceForcee?: SourceCover) {
    if (rawgEnCours || telechargementEnCours || !alive || mode !== "edition") return;
    const source = sourceForcee ?? sourceCover;
    const query = rechercheRawg.trim();
    if (!config.sourcesCoverActives[source]) return;
    if (!query || (SOURCES_INFO[source].needsKey && !aUneCle(source))) {
      erreurRawg = !query
        ? tr(config.langue, "Indique le nom d’un jeu à rechercher.", "Enter a game name to search.")
        : tr(config.langue, "Clé API manquante : vérifie Options → Connexion.", "Missing API key: check Settings → Connections.");
      return;
    }
    sourceCover = source;
    const requested = searchIdentity();
    invalidateCoverResults();
    const epoch = coverSearchEpoch;
    const current = () => alive && mode === "edition" && sameCoverSearch(requested, searchIdentity()) && epoch === coverSearchEpoch && config.sourcesCoverActives[source];
    rawgEnCours = true;
    try {
      const found = source === "rawg"
        ? await api.rawgSearch(config.rawgApiKey.trim(), query)
        : await api.steamStoreSearch(query);
      if (current()) { resultIdentity = requested; resultatsRawg = found; }
    } catch (e) {
      if (current()) erreurRawg = String(e);
    } finally {
      if (alive) rawgEnCours = false;
    }
  }

  async function utiliserResultat(resultat: RawgGame) {
    if (!alive || mode !== "edition" || rawgEnCours || telechargementEnCours || sgdbPanelOpen || compositeActive() || !resultsCurrent || !resultIdentity || !resultatsRawg?.includes(resultat)) return;
    const source = resultIdentity.source;
    const target = { gameId: resultIdentity.gameId, platformId: resultIdentity.platformId };
    if (!config.sourcesCoverActives[source] || (!resultat.coverUrl && source !== "steam")) return;
    removeArmed = null;
    telechargementEnCours = true;
    erreurRawg = null;
    messageCover = null;
    try {
      await withComposite(async () => {
      const chemin = source === "steam"
        ? await api.downloadSteamCover(target.platformId, target.gameId, resultat.id)
        : await api.downloadCover(target.platformId, target.gameId, resultat.coverUrl!);
      await persistGame({ cover: chemin, ...(source === "steam" && steamStoreLink(resultat.id) ? { steamAppId: resultat.id } : {}) }, target);
      messageCover = tr(config.langue, "Jaquette téléchargée et enregistrée.", "Cover downloaded and saved.");
      resultatsRawg = null;
      });
    } catch (e) {
      erreurRawg = String(e);
    } finally {
      telechargementEnCours = false;
    }
  }

  async function supprimer() {
    if (!alive || telechargementEnCours || renameBusy || sgdbPanelOpen || compositeActive()) return;
    const confirme = await confirmer(config.langue === "en" ? `Delete “${game.nom}” from the library?` : `Supprimer « ${game.nom} » de la bibliothèque ?`);
    if (confirme && alive && !telechargementEnCours && !renameBusy && !sgdbPanelOpen && !compositeActive()) onDelete();
  }

  function ouvrirMenuJaquette(event: MouseEvent) {
    event.preventDefault();
    event.stopPropagation();
    if (!alive || telechargementEnCours || sgdbPanelOpen || compositeActive()) return;
    const actions: ActionMenu[] = [
      { label: tr(config.langue, "Modifier la fiche", "Edit game details"), icone: Pencil,
        action: () => { if (mode === "consultation") toggleEditMode(); } },
      { label: tr(config.langue, "Choisir une image locale…", "Choose a local image…"), icone: FolderOpen,
        groupe: tr(config.langue, "Jaquette", "Cover"), action: () => { if (mode === "consultation") toggleEditMode(); void choisirFichierLocal(); } },
      { label: tr(config.langue, "Rechercher une jaquette…", "Find artwork…"), icone: Search,
        action: () => { if (mode === "consultation") toggleEditMode(); chercherJaquette(); } },
    ];
    if (game.cover) actions.push({
      label: tr(config.langue, "Retirer la jaquette de cette fiche…", "Remove this game's cover…"),
      icone: Trash2, danger: true, separateurAvant: true, action: () => {
        if (!telechargementEnCours && alive) { if (mode === "consultation") toggleEditMode(); armRemoveCover(); }
      },
    });
    coverMenu = { x: event.clientX, y: event.clientY, actions };
  }

  function requestClose() {
    if (!telechargementEnCours && !renameBusy && !sgdbPanelOpen && !compositeActive()) onClose();
  }
</script>

<!-- Dialogue natif dans la top-layer, pas un div fixe dépendant d'un conteneur défilant. -->
<dialog bind:this={ficheDialog} class="fiche-dialog" aria-label={game.nom}
  oncancel={(e) => { e.preventDefault(); if (coverMenu) coverMenu = null; else requestClose(); }}>
  <div class="fiche glass" class:fiche-editing={mode === "edition"} class:motion-static={!detailMotionEnabled} use:detailControlMotion={detailMotionEnabled}>
    <div class="fiche-toolbar" use:modalWindowDrag>
      <div class="fiche-toolbar-heading">
        <span class="fiche-emblem gd-emblem" aria-hidden="true"><svg viewBox="0 0 32 32" fill="none"><rect x="4" y="4" width="24" height="24" rx="8" stroke="currentColor" opacity=".4"/><path d="M10 12h12l3 8-3 3-5-4h-2l-5 4-3-3zM11 16h6m-3-3v6m6-4h.1m2 3h.1" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg></span>
        <div class="fiche-toolbar-copy"><span class="fiche-toolbar-label">{tr(config.langue, "Fiche du jeu", "Game details")} · {game.nom}</span><span class="fiche-mode">{mode === "edition" ? tr(config.langue, "Édition", "Editing") : tr(config.langue, "Consultation", "Overview")}</span></div>
      </div>
      <div class="fiche-toolbar-buttons">
    <button
      class="crayon" data-detail-motion
      onclick={toggleEditMode}
      disabled={telechargementEnCours}
      aria-pressed={mode === "edition"}
      aria-label={mode === "consultation" ? tr(config.langue, "Modifier", "Edit") : tr(config.langue, "Terminer la modification", "Finish editing")}
      title={mode === "consultation" ? tr(config.langue, "Modifier", "Edit") : tr(config.langue, "Terminer la modification", "Finish editing")}
    >
      {#if mode === "consultation"}<Pencil size={16} strokeWidth={2.2} />{:else}<Check size={16} strokeWidth={2.2} />{/if}
      <span class="fiche-edit-label">{mode === "consultation" ? tr(config.langue, "Modifier", "Edit") : tr(config.langue, "Terminer", "Done")}</span>
    </button>
    <button class="fermer gd-dialog-close" type="button" disabled={telechargementEnCours || renameBusy} onclick={requestClose} aria-label={tr(config.langue, "Fermer la fiche", "Close game details")} title={tr(config.langue, "Fermer (Échap)", "Close (Escape)")}><X size={20} strokeWidth={2.2} /></button>
      </div>
    </div>
    {#if gameSaveState !== "idle" || configSaveState !== "idle"}
    <div class="fiche-save-strip" class:save-error={gameSaveState === "error" || configSaveState === "error"}>
      <span class="fiche-save-symbol" data-state={detailSaveStatus} aria-hidden="true" use:saveConfirmationMotion={detailMotionEnabled ? detailSaveStatus : "idle"}>
        {#if detailSaveStatus === "error"}<AlertTriangle size={16} strokeWidth={2}/>
        {:else if detailSaveStatus === "saving"}<Clock size={16} strokeWidth={2}/>
        {:else if detailSaveStatus === "saved"}<Check size={16} strokeWidth={2.2}/>{/if}
      </span>
      <span class="fiche-save-text" role="status">
        {#if gameSaveState === "error" || configSaveState === "error"}
          {tr(config.langue, "Enregistrement non confirmé", "Save not confirmed")}
        {:else if gameSaveState === "saving" || configSaveState === "saving"}
          {tr(config.langue, "Enregistrement…", "Saving…")}
        {:else if gameSaveState === "saved" || configSaveState === "saved"}
          {tr(config.langue, "Modifications enregistrées", "Changes saved")}
        {/if}
      </span>
      {#if gameSaveState === "error"}<button class="fiche-retry" onclick={() => saveDetails({})}>{tr(config.langue, "Réessayer la fiche", "Retry game save")}</button>{/if}
      {#if configSaveState === "error"}<button class="fiche-retry" onclick={() => saveConfig(config)}>{tr(config.langue, "Réessayer les préférences", "Retry preferences")}</button>{/if}
    </div>
    {/if}
    <div class="fiche-scroll">
    <div class="colonnes">
      <div class="colonne-cover" in:fly={{ x: -8, duration: motionDuration(200), delay: motionDuration(30) }}>
        <!-- Intercepter le clic droit : le menu WebView2 « Inspecter » n’a pas sa place sur une jaquette. -->
        <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
        <div class="cover-cadre" oncontextmenu={ouvrirMenuJaquette} role="group" aria-label={tr(config.langue, "Jaquette : clic droit pour les actions", "Cover: right-click for actions")}>
          <CoverImage path={game.cover} alt={game.nom} variant="detail" ambient={effectiveMaterial(config.material, config.materialOverrides, "detail") === "classic"} finish="preference" />
        </div>
        {#if mode === "edition"}
        <button class="action-cover" onclick={choisirFichierLocal} disabled={telechargementEnCours}>
          <FolderOpen size={15} strokeWidth={2.2} />
          {tr(config.langue, "Choisir un fichier", "Choose a file")}
        </button>
        {#if game.cover}
          {#if removalCurrent}
            <p class="aide-source">{tr(config.langue, "Retirer cette jaquette ? Le jeu est conservé.", "Remove this cover? The game is kept.")}</p>
            <button type="button" class="action-cover" disabled={telechargementEnCours} onclick={retirerJaquette}>{tr(config.langue, "Confirmer le retrait", "Confirm removal")}</button>
            <button type="button" class="action-cover secondaire" onclick={() => removeArmed = null}>{tr(config.langue, "Annuler", "Cancel")}</button>
          {:else}
            <button type="button" class="action-cover secondaire" disabled={telechargementEnCours} onclick={armRemoveCover}><Trash2 size={15}/>{tr(config.langue, "Retirer la jaquette", "Remove cover")}</button>
          {/if}
        {/if}
        <button class="action-cover secondaire" onclick={chercherJaquette} disabled={telechargementEnCours}><Search size={15}/>{tr(config.langue,"Rechercher une jaquette","Find artwork")}</button>
        {#if config.sourcesCoverActives.steamgriddb || config.sourcesCoverActives.igdb}<details class="cover-provider-alternatives"><summary>{tr(config.langue,"Autres sources","Other sources")}</summary>
        {#if config.sourcesCoverActives.steamgriddb}<button class="action-cover secondaire" onclick={chercherSteamGridDB} disabled={telechargementEnCours}>
          <Search size={15} strokeWidth={2.2} />
          {tr(config.langue, "Rechercher sur SteamGridDB", "Search SteamGridDB")}
        </button>{/if}
        {#if config.sourcesCoverActives.igdb}<button type="button" class="action-cover secondaire" disabled={telechargementEnCours} onclick={chercherIGDB}><Search size={15}/>{tr(config.langue,"Rechercher sur IGDB","Search IGDB")}</button>{/if}
        </details>{/if}
        <p class="aide-source">
          {tr(config.langue,
            "Steam recherche directement, sans clé. Les autres fournisseurs et l’import manuel restent disponibles.",
            "Steam searches directly, without a key. Other providers and manual import remain available.")}
        </p>
        {#if erreurRawg}<p class="erreur-rawg" role="alert">{erreurRawg}</p>{/if}
        <div class="coller-url">
          <input
            type="text"
            aria-label={tr(config.langue, "Adresse de la jaquette", "Cover address")}
            placeholder={tr(config.langue, "Coller l’adresse d’une image…", "Paste an image address…")}
            bind:value={urlCollee}
            onkeydown={(e) => { if (e.key === "Enter" && !e.isComposing && e.keyCode !== 229 && !telechargementEnCours && urlCollee.trim()) { e.preventDefault(); void utiliserUrlCollee(); } }}
          />
          <button class="action-cover" onclick={utiliserUrlCollee} disabled={!urlCollee.trim() || telechargementEnCours}>
            {#if telechargementEnCours}<Loader2 size={15} strokeWidth={2.2} class="spin" />{:else}<Download size={15} strokeWidth={2.2} />{/if}
            {tr(config.langue, "Appliquer", "Apply")}
          </button>
        </div>

        {#if sourcesDisponibles.length === 0}
          <p class="renvoi-options">
            {tr(config.langue, "Toutes les sources de jaquette sont désactivées — réactive-en au moins une dans Options → Connexion.", "All cover sources are disabled — enable at least one in Options → Connections.")}
          </p>
        {:else}
          <div class="choix-source">
            {#each sourcesDisponibles as s}
              <button class="source-btn" class:active={sourceCover === s} disabled={rawgEnCours || telechargementEnCours} onclick={() => { sourceCover = s; invalidateCoverResults(); }}>
                {SOURCES_INFO[s].label}
              </button>
            {/each}
          </div>
          <p class="aide-source">{config.langue === "en" ? SOURCES_INFO[sourceCover].aideEn : SOURCES_INFO[sourceCover].aideFr}</p>

          {#if SOURCES_INFO[sourceCover].needsKey && !aUneCle(sourceCover)}
            <p class="renvoi-options">
              {tr(config.langue, `Renseigne la clé API ${SOURCES_INFO[sourceCover].label} dans Options → Connexion, ou choisis une autre source ci-dessus (aucune clé requise pour Steam).`, `Enter the ${SOURCES_INFO[sourceCover].label} API key in Options → Connections, or choose another source above (Steam requires no key).`)}
            </p>
          {:else}
            <div class="recherche-rawg">
              <input type="text" aria-label={tr(config.langue, "Nom à rechercher", "Name to search")} placeholder={tr(config.langue, "Nom à rechercher", "Name to search")} bind:value={rechercheRawg} oninput={invalidateCoverResults} onkeydown={(e) => e.key === "Enter" && !e.isComposing && rechercherCouverture()} />
              <button class="action-cover" onclick={() => rechercherCouverture()} disabled={rawgEnCours || telechargementEnCours}>
                {#if rawgEnCours}<Loader2 size={15} strokeWidth={2.2} class="spin" />{:else}<Search size={15} strokeWidth={2.2} />{/if}
                {tr(config.langue, "Rechercher", "Search")}
              </button>
            {#if resultatsRawg && resultsCurrent}
              <div class="resultats-rawg">
                {#each resultatsRawg as r (r.id)}
                  <button class="resultat" onclick={() => utiliserResultat(r)} disabled={(!r.coverUrl && sourceCover !== "steam") || telechargementEnCours}>
                    {#if sourceCover === "steam"}<span class="steam-result-preview">{#key `${r.id}:${r.coverUrl ?? ""}`}<SteamCoverPreview appId={r.id} preferred={r.coverUrl} alt={r.nom} langue={config.langue}/>{/key}</span>{:else if r.coverUrl}<CoverImage path={r.coverUrl} alt={r.nom} variant="preview" />{/if}
                    <span>{r.nom}</span>
                  </button>
                {/each}
                {#if resultatsRawg.length === 0}
                  <p class="placeholder-txt">{tr(config.langue, "Aucun résultat.", "No results.")}</p>
                {/if}
              </div>
            {/if}
          </div>
        {/if}
        {/if}
        {#if messageCover}
          <div class="cover-import-confirmation" role="status">
            <p class="message-cover">{messageCover}</p>
            <button type="button" class="action-cover" onclick={requestClose}><Check size={15}/>{tr(config.langue, "Terminer et fermer la fiche", "Done — close game details")}</button>
          </div>
        {/if}

        {/if}
      </div>

      <div class="colonne-info" in:fly={{ x: 8, duration: motionDuration(200), delay: motionDuration(45) }}>
        <h2>{game.nom}</h2>
        {#if mode === "edition"}
          <label class="eyebrow" for="gd-game-name">{tr(config.langue, "Nom du jeu", "Game title")}</label>
          <div class="coller-url rename-row"><input id="gd-game-name" type="text" bind:value={titreSaisi} disabled={renameBusy} onkeydown={(e) => { if (e.key === "Enter" && !e.isComposing) { e.preventDefault(); void renommerJeu(); } }} />
            <button type="button" class="action-cover" onclick={renommerJeu} disabled={renameBusy || !titreSaisi.trim() || titreSaisi.trim() === game.nom}><Check size={15}/>{tr(config.langue, "Renommer", "Rename")}</button></div>
        {/if}
        {#if linkedSteam || linkedArtwork}
          <div class="game-source-links">
            {#if linkedSteam}<button type="button" class="action-cover secondaire" onclick={() => { if (linkedSteam) void openUrl(linkedSteam).catch(e => { erreurRawg = String(e); }); }}><ExternalLink size={15}/>{tr(config.langue, "Page Steam du jeu", "Game's Steam page")}</button>{/if}
            {#if linkedArtwork}<button type="button" class="action-cover secondaire" onclick={() => { if (linkedArtwork) void openUrl(linkedArtwork).catch(e => { erreurRawg = String(e); }); }}><ExternalLink size={15}/>{tr(config.langue, "Jaquette SteamGridDB", "SteamGridDB artwork")}</button>{/if}
          </div>
        {/if}

        <p class="eyebrow">{tr(config.langue, "Statut", "Status")}</p>
        <div class="badges">
          {#each config.statuts.filter((s) => s.visible || s.id === game.statut) as s}
            <button
              class="badge" data-detail-motion
              class:active={game.statut === s.id}
              style={game.statut === s.id ? `background: ${s.couleur}; border-color: ${s.couleur}; color: ${/^#[0-9a-f]{6}$/i.test(s.couleur) ? accentForeground(s.couleur) : "var(--on-accent)"};` : ""}
              onclick={() => majStatut(s.id)}
              aria-pressed={game.statut === s.id}
            >
              {labelStatut(config.langue, s.id, s.label, s.integre)}
            </button>
          {/each}
        </div>

        <div class="ligne-note-eyebrow">
          <p class="eyebrow">{tr(config.langue, "Note", "Rating")}</p>
          <div class="choix-icone">
            {#each ICONE_NOTATION_ORDER as ic}
              {@const Comp = ICONE_NOTATION_COMPOSANTS[ic]}
              <button
                class="swatch-icone" data-detail-motion
                class:actif={config.iconeNotation === ic}
                onclick={() => saveConfig({ ...config, iconeNotation: ic })}
                aria-pressed={config.iconeNotation === ic}
                title={ICONE_NOTATION_LABELS[ic]}
                aria-label="Icône {ICONE_NOTATION_LABELS[ic]}"
              >
                <Comp size={13} strokeWidth={2.2} />
              </button>
            {/each}
          </div>
        </div>
        <div class="etoiles" role="group" aria-label={tr(config.langue, "Note du jeu", "Game rating")}>
          {#each [1, 2, 3, 4, 5] as n}
            <button class="etoile" data-detail-motion="rating" aria-pressed={game.note === n} onclick={() => majNote(n)} aria-label={tr(config.langue, `Note ${n} sur 5`, `Rating ${n} out of 5`)}>
              <IconeNote size={20} strokeWidth={2} fill={n <= game.note ? "var(--accent)" : "none"} color="var(--accent)" />
            </button>
          {/each}
          <span class="note-value" aria-hidden="true">{game.note}/5</span>
        </div>

        <div class="marqueurs-coeur">
          <button
            class="marqueur-coeur" data-detail-motion="heart"
            class:actif={game.envieDeFaire}
            aria-pressed={game.envieDeFaire}
            onclick={() => saveDetails({ envieDeFaire: !game.envieDeFaire })}
          >
            <Heart size={16} strokeWidth={2.2} fill={game.envieDeFaire ? "var(--accent)" : "none"} color="var(--accent)" />
            {tr(config.langue, "Envie de faire", "Want to play")}
          </button>
          <button
            class="marqueur-coeur coup-de-coeur" data-detail-motion="heart"
            class:actif={game.coupDeCoeur}
            aria-pressed={game.coupDeCoeur}
            onclick={() => saveDetails({ coupDeCoeur: !game.coupDeCoeur })}
          >
            <Heart size={16} strokeWidth={2.2} fill={game.coupDeCoeur ? "var(--danger)" : "none"} color="var(--danger)" />
            {tr(config.langue, "Coup de cœur", "Favorite")}
          </button>
          <button
            class="marqueur-coeur complete-100" data-detail-motion="award"
            class:actif={game.complete100}
            aria-pressed={game.complete100}
            onclick={() => saveDetails({ complete100: !game.complete100 })}
          >
            <Award size={16} strokeWidth={2.2} fill={game.complete100 ? "#EAB308" : "none"} color="#EAB308" />
            100%
          </button>
        </div>

        <p class="eyebrow eyebrow-icone">
          <ListChecks size={13} strokeWidth={2.2} />
          {tr(config.langue, "Défis", "Challenges")} {#if progress.total > 0}({progress.done}/{progress.total}){/if}
        </p>
        {#if progress.total > 0}
          <div class="fiche-progress" class:all-done={progress.remaining === 0} role="progressbar" aria-label={tr(config.langue, "Progression des défis", "Challenge progress")} aria-valuemin={0} aria-valuemax={progress.total} aria-valuenow={progress.done} aria-valuetext={`${progress.done} / ${progress.total} · ${progress.percent}%`}>
            <svg viewBox="0 0 44 44" aria-hidden="true" use:drawResultMotion={progress.ratio === 1}><circle cx="22" cy="22" r="17" fill="none" stroke="var(--border)" stroke-width="4"/><circle data-result-ring cx="22" cy="22" r="17" pathLength="1" stroke-dasharray={`${progress.ratio} ${1 - progress.ratio}` } stroke="currentColor" fill="none" stroke-width="4" stroke-linecap="round" transform="rotate(-90 22 22)" opacity={progress.done ? 1 : 0}/></svg>
            <div class="fiche-progress-copy"><strong>{progress.done} / {progress.total}</strong><span>{tr(config.langue, "Défis terminés", "Challenges completed")}</span><span>{progress.remaining === 0 ? tr(config.langue, "Tous les défis terminés", "All challenges completed") : `${tr(config.langue, "Restants", "Remaining")} : ${progress.remaining}`}</span></div>
            <strong class="fiche-progress-percent">{progress.percent}%</strong>
          </div>
          <div class="liste-defis">
            {#each game.defis as defi (defi.id)}
              <div class="ligne-defi">
                <button class="case-defi" data-detail-motion onclick={() => basculerDefiLocal(defi.id)} aria-label={tr(config.langue, "Basculer le défi", "Toggle challenge") + ": " + defi.texte} aria-pressed={defi.complete}>
                  {#if defi.complete}<SquareCheck size={16} strokeWidth={2.2} color="var(--success)" />{:else}<Square size={16} strokeWidth={2} color="var(--muted)" />{/if}
                </button>
                <span class="texte-defi" class:fait={defi.complete}>{defi.texte}</span>
                <button class="retirer-defi" onclick={() => supprimerDefiLocal(defi.id)} aria-label={tr(config.langue, "Supprimer le défi", "Delete challenge") + ": " + defi.texte}>
                  <X size={13} strokeWidth={2.2} />
                </button>
              </div>
            {/each}
          </div>
        {/if}
        <div class="ajout-defi">
          <input
            type="text"
            aria-label={tr(config.langue, "Nouveau défi", "New challenge")}
            placeholder={tr(config.langue, "Nouveau défi (ex. Terminer en difficile)", "New challenge (e.g. Finish on hard)")}
            bind:value={nouveauDefi}
            onkeydown={(e) => e.key === "Enter" && !e.isComposing && e.keyCode !== 229 && ajouterDefiLocal()}
          />
          <button class="btn-ajout-defi" onclick={ajouterDefiLocal} disabled={!nouveauDefi.trim()} aria-label={tr(config.langue, "Ajouter le défi", "Add challenge")}>
            <Plus size={16} strokeWidth={2.2} />
          </button>
        </div>

        {#if mode === "edition"}
          <label class="champ">
            <span class="eyebrow">{tr(config.langue, "Temps de jeu (heures, saisi manuellement)", "Play time (hours, entered manually)")}</span>
            <input
              type="number"
              min="0"
              step="any"
              aria-invalid={hoursInvalid}
              oninput={(e) => { hoursInvalid = !parsePlayHours(e.currentTarget.value, e.currentTarget.validity.badInput).ok; }}
              value={game.heuresJouees ?? ""}
              onchange={(e) => changeHours(e.currentTarget)}
            />
            {#if hoursInvalid}<span class="fiche-field-error" role="alert">{tr(config.langue, "Indique un nombre positif ou zéro.", "Enter a non-negative number.")}</span>{/if}
          </label>

          <label class="champ">
            <span class="eyebrow">{tr(config.langue, "Tags (séparés par virgule)", "Tags (comma-separated)")}</span>
            <input type="text" value={game.tags} onchange={(e) => saveDetails({ tags: e.currentTarget.value })} />
          </label>

          <label class="champ">
            <span class="eyebrow">{tr(config.langue, "Description", "Description")}</span>
            <textarea rows="2" value={game.description} onchange={(e) => saveDetails({ description: e.currentTarget.value })}></textarea>
          </label>

          <label class="champ">
            <span class="eyebrow">{tr(config.langue, "Commentaire personnel", "Personal comment")}</span>
            <textarea rows="2" value={game.commentaire} onchange={(e) => saveDetails({ commentaire: e.currentTarget.value })}></textarea>
          </label>

          {#if game.statut === "Termine" || game.statut === "Abandonne"}
            <label class="champ">
              <span class="eyebrow">{tr(config.langue, "Type de fin", "Completion type")}</span>
              <select class="gd-native-select" value={game.typeFin} onchange={(e) => saveDetails({ typeFin: e.currentTarget.value })}>
                <option value="">—</option>
                <option value="100%">100%</option>
                <option value="Histoire principale">{tr(config.langue, "Histoire principale", "Main story")}</option>
                <option value="Abandonné en cours">{tr(config.langue, "Abandonné en cours", "Abandoned")}</option>
                <option value="Autre">{tr(config.langue, "Autre", "Other")}</option>
              </select>
            </label>
          {/if}

          <button class="supprimer" disabled={telechargementEnCours || renameBusy} onclick={supprimer}>
            <Trash2 size={15} strokeWidth={2.2} />
            {tr(config.langue, "Supprimer le jeu", "Delete game")}
          </button>
        {:else}
          {#if game.heuresJouees != null}
            <div class="champ">
              <span class="eyebrow">{tr(config.langue, "Temps de jeu", "Play time")}</span>
              <p class="valeur-lecture">{game.heuresJouees} h</p>
            </div>
          {/if}
          {#if game.tags.trim()}
            <div class="champ">
              <span class="eyebrow">Tags</span>
              <p class="valeur-lecture">{game.tags}</p>
            </div>
          {/if}
          {#if game.description.trim()}
            <div class="champ">
              <span class="eyebrow">{tr(config.langue, "Description", "Description")}</span>
              <p class="valeur-lecture">{game.description}</p>
            </div>
          {/if}
          {#if game.commentaire.trim()}
            <div class="champ">
              <span class="eyebrow">{tr(config.langue, "Commentaire personnel", "Personal comment")}</span>
              <p class="valeur-lecture">{game.commentaire}</p>
            </div>
          {/if}
          {#if game.typeFin.trim()}
            <div class="champ">
              <span class="eyebrow">{tr(config.langue, "Type de fin", "Completion type")}</span>
              <p class="valeur-lecture">{game.typeFin}</p>
            </div>
          {/if}
        {/if}
      </div>
    </div>
    </div>
  </div>
  {#if coverMenu && !sgdbPanelOpen}
    <MenuContextuel x={coverMenu.x} y={coverMenu.y} actions={coverMenu.actions}
      titre={tr(config.langue, "Actions sur la jaquette", "Cover actions")}
      onClose={() => (coverMenu = null)} />
  {/if}
</dialog>
  {#if sgdbPanelOpen}
    <SteamGridDBPanel
      initialQuery={rechercheRawg.trim() || game.nom}
      initialSource={studioSource}
      {config}
      {platformId}
      gameId={game.id}
      currentCover={game.cover ?? null}
      onClose={() => (sgdbPanelOpen = false)}
      onApplied={imageSteamGridDBAppliquee}
    />
  {/if}
<style>
  .game-source-links { display:flex; flex-wrap:wrap; gap:8px; min-width:0; }
  .game-source-links .action-cover { width:auto; max-width:100%; min-width:0; }
  .fiche-dialog {
    position: fixed; inset: 0; margin: auto; padding: 0; border: 0;
    width: min(960px, calc(100vw - 18px)); max-width: none;
    height: min(760px, calc(100dvh - 18px)); max-height: none;
    background: transparent; color: var(--text); overflow: hidden;
    border-radius: 18px; box-shadow: 0 25px 95px rgba(0,0,0,.55);
  }
  .fiche-dialog::backdrop { background:rgba(0,0,0,.67);  }
  .fiche { display:flex; flex-direction:column; height:100%; width:100%; max-width:none;
    max-height:none; overflow:hidden; padding:0; animation:fiche-glow .24s var(--ui-ease); }
  .fiche-toolbar { flex:none; position:relative; z-index:3; display:flex; align-items:center;
    justify-content:space-between; gap:10px; padding:10px 14px;
    background:var(--gd-material-panel,linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))));
    border-bottom:1px solid var(--border); min-height:51px; }
  .fiche-toolbar-label { min-width:0; overflow:hidden; text-overflow:ellipsis; white-space:nowrap;
    color:var(--text); font-size:.85rem; font-weight:750; }
  .fiche-toolbar-heading { display:flex; align-items:center; gap:9px; min-width:0; }
  .fiche-toolbar-copy { display:grid; min-width:0; gap:2px; }
  .fiche-emblem { display:grid; place-items:center; width:38px; height:38px; flex:none; border-radius:12px; color:var(--studio-ink,var(--accent)); border:1px solid var(--border); background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--input)); }
  .fiche-emblem svg { width:28px; height:28px; }
  .fiche-mode { color:var(--studio-muted,var(--muted)); font-size:.72rem; }
  .fiche-save-strip { display:flex; flex-wrap:wrap; align-items:center; gap:6px; padding:7px 14px; border-bottom:1px solid var(--border); background:var(--card); }
  .fiche-save-strip.save-error { border-bottom-color:var(--danger); background:color-mix(in srgb,var(--danger) 8%,var(--card)); }
  .fiche-save-symbol { display:grid; place-items:center; flex:none; width:24px; height:24px; color:var(--text); }
  .fiche-save-symbol[data-state="error"] { color:var(--danger); }
  .fiche-save-symbol[data-state="saved"] { color:var(--success); }
  .fiche-save-text { color:var(--studio-muted,var(--muted)); font-size:.76rem; flex:1 1 180px; }
  .fiche-retry { min-height:32px; border:1px solid var(--border); border-radius:8px; background:var(--input); color:var(--text); padding:4px 8px; cursor:pointer; font:inherit; font-size:.76rem; }
  .fiche-field-error { color:var(--danger); font-size:.78rem; }
  .fiche-toolbar-buttons { display:flex; flex:none; gap:8px; align-items:center; }
  .fiche-scroll { flex:1; min-height:0; overflow-y:auto; overscroll-behavior:contain;
    padding:var(--space-4); scrollbar-gutter:stable; }
  @keyframes fiche-glow {
    from { opacity: .72; }
    to { opacity: 1; }
  }

  .fermer {
    min-width:36px; min-height:36px; display:grid; place-items:center;
    position: relative;
    background: transparent;
    border: none;
    color: var(--muted);
    cursor: pointer;
    padding: 4px;
    border-radius: 6px;
    z-index: 2;
  }
  .fermer:hover {
    background: color-mix(in srgb, var(--input) 80%, transparent);
  }
  .crayon {
    min-width:36px; min-height:36px; align-items:center; justify-content:center;
    position: relative;
    background: color-mix(in srgb, var(--accent) 15%, transparent);
    border: 1px solid color-mix(in srgb, var(--accent) 40%, transparent);
    color: var(--accent);
    cursor: pointer;
    padding: 4px;
    border-radius: 6px;
    z-index: 2;
    display: flex;
    transition: background-color 0.15s ease;
  }
  .crayon:hover {
    background: color-mix(in srgb, var(--accent) 25%, transparent);
  }
  .valeur-lecture {
    overflow-wrap:anywhere;
    color: var(--text);
    font-size: 0.85rem;
    margin: 0;
    line-height: 1.4;
    white-space: pre-wrap;
  }

  .colonnes {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-4);
    min-width: 0;
  }
  @media (min-width: 640px) {
    .colonnes {
      grid-template-columns: 180px minmax(0, 1fr);
    }
  }

  .colonne-cover {
    min-width: 0;
    overflow-wrap: anywhere;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .cover-cadre {
    /* STAB-C4 : ratio naturel du bitmap, jamais un cadre impose 3:4.
       La couverture conserve sa hauteur intrinseque a largeur disponible. */
    width: 100%;
    height: auto;
    aspect-ratio: auto;
    border-radius: var(--radius-sm);
    overflow: hidden;
    background: var(--input);
    border: 1px solid var(--border);
    box-shadow: 0 8px 20px var(--studio-shadow, rgba(0, 0, 0, 0.35));
    transition: border-color 160ms ease;
  }
  .cover-cadre:hover {
    /* Le relief porte sur le cadre, jamais sur les pixels de la jaquette. */
    border-color: var(--studio-outline, var(--accent));
  }

  .coller-url {
    display: flex;
    gap: 5px;
    margin-top: 6px;
  }
  .coller-url .action-cover { width:auto; flex:none; }
  .rename-row { flex-wrap:wrap; }
  .coller-url.rename-row input { flex:1 1 160px; min-width:0; }
  .coller-url input {
    flex: 1;
    min-width: 0;
  }

  .choix-source {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-top: 6px;
  }
  .aide-source {
    color: var(--muted);
    font-size: 0.72rem;
    margin: 2px 0 0;
  }
  .source-btn {
    flex: 1;
    background: color-mix(in srgb, var(--input) 85%, transparent);
    color: var(--muted);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 5px 8px;
    font-family: var(--font-body);
    font-size: 0.76rem;
    cursor: pointer;
    transition: color 0.15s ease, border-color 0.15s ease, background-color 0.15s ease;
  }
  .source-btn.active {
    background: color-mix(in srgb, var(--accent) 18%, transparent);
    color: var(--text);
    border-color: var(--accent);
  }

  .action-cover {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    background: color-mix(in srgb, var(--input) 85%, transparent);
    color: var(--text);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: var(--space-1) var(--space-2);
    font-family: var(--font-body);
    font-size: 0.8rem;
    cursor: pointer;
    width: 100%;
  }
  .action-cover.secondaire {
    background: transparent;
    color: var(--muted);
  }
  .action-cover:hover {
    background: color-mix(in srgb, var(--accent) 20%, var(--input));
  }
  .source-btn:disabled { opacity: .6; cursor: not-allowed; }
  .action-cover:disabled {
    opacity: 0.6;
    cursor: not-allowed;
  }

  .renvoi-options {
    color: var(--muted);
    font-size: 0.78rem;
    margin: 4px 0 0;
  }
  .recherche-rawg {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-top: 4px;
  }

  input[type="text"],
  input[type="number"],
  textarea,
  select {
    background: color-mix(in srgb, var(--input) 90%, transparent);
    color: var(--text);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 9px 10px;
    min-height: 38px;
    font-family: var(--font-body);
    font-size: 0.85rem;
    width: 100%;
    min-width: 0;
    transition: border-color 160ms ease;
  }
  textarea { resize:vertical; min-height:64px; }
  input:focus, textarea:focus, select:focus { border-color:var(--studio-outline,var(--accent)); }
  input[aria-invalid="true"] { border-color:var(--danger);
  }

  .resultats-rawg {
    display: flex;
    flex-direction: column;
    gap: 4px;
    max-height: 180px;
    overflow-y: auto;
  }
  .resultat {
    display: flex;
    align-items: center;
    gap: 8px;
    background: transparent;
    border: 1px solid var(--border);
    border-radius: 8px;
    padding: 4px;
    cursor: pointer;
    text-align: left;
    color: var(--text);
    font-size: 0.78rem;
  }
  .resultat:hover:not(:disabled) {
    background: color-mix(in srgb, var(--accent) 15%, transparent);
  }
  .steam-result-preview { display:block; width:32px; height:44px; flex:none; }
  .resultat :global(.gamedraw-cover-image) {
    width: 32px;
    height: 44px;
    object-fit: contain;
    border-radius: 4px;
    flex-shrink: 0;
  }
  .placeholder-txt {
    color: var(--muted);
    font-size: 0.8rem;
    margin: 0;
  }

  .message-cover { color: var(--success); font-size: 0.78rem; margin: 0; }
  .cover-import-confirmation { display:grid; gap:8px; padding:10px; border:1px solid color-mix(in srgb,var(--success) 35%,var(--border)); background:color-mix(in srgb,var(--success) 9%,var(--card)); border-radius:11px; }
  .cover-import-confirmation .action-cover { color:var(--text); }
  .erreur-rawg {
    color: var(--danger);
    font-size: 0.78rem;
    margin: 0;
  }

  .colonne-info {
    min-width: 0;
    overflow-wrap: anywhere;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  h2 {
    font-family: var(--font-display);
    font-size: 1.4rem;
    font-weight: 700;
    margin: 0 var(--space-4) 0 0;
    color: var(--text);
  }

  .badges {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .badge {
    background: color-mix(in srgb, var(--input) 85%, transparent);
    color: var(--muted);
    border: 1px solid var(--border);
    border-radius: 999px;
    padding: 4px 10px;
    font-size: 0.78rem;
    font-family: var(--font-display);
    font-weight: 600;
    cursor: pointer;
    transition: transform 0.15s var(--spring), background-color 0.2s ease, box-shadow 0.2s ease;
  }
  .badge { max-width: 100%; overflow-wrap: anywhere; }
  .badge:hover {
    transform: translateY(-1px);
  }
  .badge.active {
    background: var(--accent);
    color: var(--on-accent);
    border-color: var(--accent);
    box-shadow: 0 3px 12px color-mix(in srgb, var(--accent) 45%, transparent);
  }

  .marqueurs-coeur {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .marqueur-coeur {
    display: flex;
    align-items: center;
    gap: 5px;
    background: color-mix(in srgb, var(--input) 85%, transparent);
    color: var(--muted);
    border: 1px solid var(--border);
    border-radius: 999px;
    padding: 5px 12px;
    font-family: var(--font-body);
    font-size: 0.8rem;
    cursor: pointer;
    transition: background-color 0.15s ease, border-color 0.15s ease, color 0.15s ease;
  }
  .marqueur-coeur:hover:not(:disabled) {
    border-color: var(--marker-ink, var(--accent));
    color: var(--text);
  }
  .marqueur-coeur.actif {
    color: var(--text);
    border-color: var(--accent);
  }
  .marqueur-coeur.coup-de-coeur.actif {
    border-color: var(--danger);
  }
  .marqueur-coeur.complete-100.actif {
    border-color: #EAB308;
  }

  .ligne-note-eyebrow {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .choix-icone {
    display: flex;
    gap: 2px;
  }
  .swatch-icone {
    background: transparent;
    border: 1px solid transparent;
    border-radius: 6px;
    color: var(--muted);
    cursor: pointer;
    padding: 3px;
    display: flex;
    transition: color 0.15s ease, border-color 0.15s ease;
  }
  .swatch-icone:hover {
    color: var(--text);
  }
  .swatch-icone.actif {
    color: var(--accent);
    border-color: var(--accent);
  }

  .etoiles {
    display: flex;
    gap: 2px;
  }
  .etoile {
    background: transparent;
    border: none;
    cursor: pointer;
    padding: 2px;
    display: flex;
    transition: background-color 0.15s ease, box-shadow 0.15s ease;
  }
  .etoile[aria-pressed="true"] { background:color-mix(in srgb,var(--accent) 12%,var(--input)); box-shadow:inset 0 0 0 1px var(--accent); }
  .note-value { align-self:center; font-size:.78rem; font-weight:650; color:var(--text); font-variant-numeric:tabular-nums; padding-inline:6px; }
  .etoile:hover:not(:disabled) {
    background: color-mix(in srgb, var(--accent) 10%, var(--input));
  }

  .champ {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .eyebrow-icone {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .fiche-progress { display:flex; flex-wrap:wrap; gap:10px; align-items:center; padding:8px 12px; border:1px solid var(--border); border-radius:12px; background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--input))); }
  .fiche-progress svg { width:44px; height:44px; color:var(--studio-ink,var(--accent)); flex:none; }
  .fiche-progress-copy { display:grid; gap:3px; flex:1 1 100px; min-width:0; overflow-wrap:anywhere; }
  .fiche-progress .fiche-progress-percent { margin-inline-start:auto; font-size:1.28rem; color:var(--studio-ink,var(--accent)); }
  .fiche-progress.all-done .fiche-progress-percent, .fiche-progress.all-done svg { color:var(--studio-success-ink,var(--success)); }
  .fiche-progress strong { font-variant-numeric:tabular-nums; color:var(--text); }
  .fiche-progress span { color:var(--muted); font-size:.76rem; }
  .liste-defis {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .ligne-defi {
    padding:6px; border:1px solid var(--border); border-radius:8px; background:var(--input);
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .case-defi {
    background: transparent;
    border: none;
    cursor: pointer;
    padding: 2px;
    display: flex;
    flex-shrink: 0;
  }
  .texte-defi {
    flex: 1;
    min-width:0;
    overflow-wrap:anywhere;
    font-size: 0.85rem;
    color: var(--text);
  }
  .texte-defi.fait {
    color: var(--muted);
    text-decoration: line-through;
  }
  .retirer-defi {
    background: transparent;
    border: none;
    color: var(--muted);
    cursor: pointer;
    padding: 2px;
    border-radius: 4px;
    flex-shrink: 0;
    opacity: 0.6;
  }
  .retirer-defi:hover {
    opacity: 1;
    color: var(--danger);
  }

  .ajout-defi {
    display: flex;
    gap: 6px;
  }
  .ajout-defi input {
    min-width: 0;
    flex: 1;
  }
  .btn-ajout-defi {
    background: color-mix(in srgb, var(--accent) 20%, var(--input));
    color: var(--accent);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 0 10px;
    cursor: pointer;
    display: flex;
    align-items: center;
  }
  .btn-ajout-defi:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .supprimer {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    background: transparent;
    border: 1px solid color-mix(in srgb, var(--danger) 50%, var(--border));
    color: var(--danger);
    border-radius: var(--radius-sm);
    padding: var(--space-1) var(--space-2);
    font-family: var(--font-body);
    font-size: 0.82rem;
    cursor: pointer;
    margin-top: var(--space-2);
    align-self: flex-start;
  }
  .supprimer:hover {
    background: color-mix(in srgb, var(--danger) 12%, transparent);
  }

  :global(.spin) {
    animation: spin 0.6s linear infinite;
  }
  @keyframes spin {
    to { transform: rotate(360deg); }
  }
  @media (forced-colors: active) {
    .badge[aria-pressed="true"], .marqueur-coeur[aria-pressed="true"], .crayon[aria-pressed="true"] { forced-color-adjust:none; background:Highlight!important; color:HighlightText!important; border-color:Highlight!important; }
    .fiche-progress { border-color:CanvasText; }
    .fiche-progress svg, .fiche-progress.all-done svg, .fiche-progress .fiche-progress-percent, .fiche-progress.all-done .fiche-progress-percent { color:CanvasText; }
  }
  @media (max-width: 620px) {
    .fiche-dialog { width:calc(100vw - 10px); height:calc(100dvh - 10px); border-radius:12px; }
    .fiche-scroll { padding:12px; scrollbar-gutter:auto; }
    .fiche-toolbar { padding:8px 12px; }
  }

  /* A05: keep content and commands reachable in short/snap windows. */
  @media (max-height:480px) {
    .fiche { overflow-y:auto; overscroll-behavior:contain; }
    .fiche-scroll { flex:none; overflow:visible; }
    .fiche-toolbar { flex-wrap:wrap; }
  }
  @media (min-width:1500px) and (min-height:760px) {
    .fiche-dialog { width:min(1200px,calc(100vw - 32px)); height:min(920px,calc(100dvh - 32px)); }
    .colonnes { grid-template-columns:minmax(220px, min(30%, 320px)) minmax(0,1fr); }
  }


  /* Q82 — a stable, readable detail surface; no new animation or filtered layer. */
  .fiche-toolbar-heading { flex:1 1 0; }
  .fiche-toolbar-buttons { flex-shrink:0; gap:6px; }
  .fiche-edit-label { font:600 .8rem var(--font-body); white-space:nowrap; }
  .fiche-toolbar .crayon,.fiche-toolbar .fermer { min-width:40px; min-height:40px; border-radius:10px; }
  .fiche-toolbar .crayon { gap:7px; padding:6px 12px; }
  .fiche-toolbar .crayon[aria-pressed="true"] { background:var(--accent); color:var(--on-accent); border-color:var(--accent); }
  .fiche-scroll { container-type:inline-size; }
  .colonnes { grid-template-columns:minmax(0,1fr); align-items:start; }
  .colonne-cover .cover-cadre { max-width:260px; align-self:center; }
  .colonne-cover .coller-url { display:grid; grid-template-columns:minmax(0,1fr); gap:6px; }
  .colonne-cover .coller-url .action-cover { width:100%; }
  .action-cover,.source-btn,.resultat,.supprimer,.fiche-retry { min-height:40px; line-height:1.35; }
  .action-cover,.source-btn,.resultat,.marqueur-coeur { overflow-wrap:anywhere; min-width:0; }
  .action-cover :global(svg),.marqueur-coeur :global(svg),.crayon :global(svg),.fermer :global(svg) { flex:none; }
  .resultat > span:last-child { min-width:0; overflow-wrap:anywhere; }
  .colonne-info h2 { margin-inline-end:0; line-height:1.2; }
  .ligne-note-eyebrow,.choix-icone,.etoiles { flex-wrap:wrap; gap:4px; }
  .etoile,.swatch-icone,.case-defi,.retirer-defi,.btn-ajout-defi { min-width:36px; min-height:36px; display:grid; place-items:center; border-radius:8px; }
  .badge,.marqueur-coeur { min-height:36px; }
  .fiche :is(button,input,textarea,select):focus-visible { outline:2px solid var(--studio-outline,var(--accent)); outline-offset:2px; }
  .fiche button:disabled { cursor:not-allowed; opacity:.55; }
  @container (min-width:560px) {
    .colonnes { grid-template-columns:minmax(176px, 30%) minmax(0,1fr); }
    .fiche-editing .colonnes { grid-template-columns:minmax(220px, 36%) minmax(0,1fr); }
    .colonne-cover .cover-cadre { max-width:100%; align-self:stretch; }
  }
  @container (min-width:900px) {
    .colonnes { grid-template-columns:minmax(220px, 30%) minmax(0,1fr); }
    .fiche-editing .colonnes { grid-template-columns:minmax(260px, 34%) minmax(0,1fr); }
    .colonne-cover .coller-url { grid-template-columns:minmax(0,1fr) auto; }
    .colonne-cover .coller-url .action-cover { width:auto; }
  }
  .fiche-editing .colonne-cover .cover-cadre { max-width:min(100%, 220px); align-self:center; }
  @media (max-width:480px) {
    .fiche-toolbar .crayon { padding:4px; }
    .fiche-edit-label { display:none; }
    .fiche-toolbar { gap:6px; }
  }
  @media (max-height:480px) {
    .resultats-rawg { max-height:none; overflow:visible; }
  }
  @media (hover:none) or (pointer:coarse) {
    .etoile,.swatch-icone,.case-defi,.retirer-defi,.btn-ajout-defi,.fiche-toolbar .crayon,.fiche-toolbar .fermer { min-width:44px; min-height:44px; }
  }
  /* M10-PREP-P6: stable hit targets, quiet semantic tints; no animated glow. */
  .etoiles { align-items:center; }
  .etoile[aria-pressed="true"] { background:color-mix(in srgb,var(--accent) 16%,var(--input)); }
  .note-value { display:inline-flex; align-items:center; justify-content:center; min-width:42px; min-height:28px; border:1px solid var(--border); border-radius:999px; background:var(--input); }
  .marqueur-coeur { --marker-ink:var(--accent); }
  .marqueur-coeur.coup-de-coeur { --marker-ink:var(--danger); }
  .marqueur-coeur.complete-100 { --marker-ink:#EAB308; }
  .marqueur-coeur.actif { background:color-mix(in srgb,var(--marker-ink) 12%,var(--input)); color:var(--text); }
  /* Keep labels at the same weight to prevent a layout jump on toggle. */
  .marqueur-coeur { font-weight:650; }
  .etoile :global(svg), .marqueur-coeur :global(svg) { transform-box:fill-box; transform-origin:center; }
  .fiche.motion-static, .fiche.motion-static [data-detail-motion] { animation:none; transition:none; transform:none; }
  @media (prefers-reduced-motion:reduce),(forced-colors:active) {
    .fiche [data-detail-motion] { animation:none; transition:none; transform:none; }
    .fiche,.badge,.marqueur-coeur,.etoile,.fiche .crayon { animation:none; transition:none; transform:none; }
  }
  @media (forced-colors:active) {
    .fiche :is(button,input,textarea,select):focus-visible { outline-color:Highlight; }
    .etoile[aria-pressed="true"],.source-btn.active,.swatch-icone.actif,.case-defi[aria-pressed="true"] { outline:2px solid Highlight; outline-offset:-2px; }
    .note-value { background:Canvas; color:CanvasText; border-color:CanvasText; }
    .marqueur-coeur[aria-pressed="true"] :global(svg) { color:HighlightText; stroke:HighlightText; fill:HighlightText; }
  }

</style>
