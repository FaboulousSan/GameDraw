<script lang="ts">
  import { onDestroy } from "svelte";
  import { dataModal } from "./data-modal.mjs";
  import { hasTagInput } from "./tag-input.mjs";
  import LibraryPager from "./LibraryPager.svelte";
  import { libraryPage } from "./library-page.mjs";
  import CoverImage from "./CoverImage.svelte";
  import { motionEntrance } from "./ui-motion";
  import { gameCardMotion } from "./theme-motion.mjs";
  import { Plus, Search, LibraryBig, Gamepad2, Upload, Download, SquareCheck, Square, Trash2, X, Heart, Award, Star, Trophy, RotateCcw, Copy, CheckCircle2, Layers3, Tags } from "@lucide/svelte";
  import { ICONE_NOTATION_COMPOSANTS } from "./icones-notation";
  import { save, open } from "@tauri-apps/plugin-dialog";
  import type { AppConfig, Game, GameLibrary, Platform, StatutJeu } from "./types";
  import {
    ajouterJeu,
    modifierJeu,
    modifierPlusieursJeux,
    ajouterTagsPlusieursJeux,
    dupliquerJeu,
    supprimerJeu,
    ajouterPlusieursJeux,
    supprimerPlusieursJeux,
    filtrerJeux,
    importerLignes,
    type LigneImport,
  } from "./library";
  import { trouverStatut } from "./statuts";
    import { api, withComposite, withArchiveImport, persistenceStatus } from "./api";
  import SteamImportDialog from "./SteamImportDialog.svelte";
  import ImportListeDialog from "./ImportListeDialog.svelte";
  import CatalogueInclusDialog from "./CatalogueInclusDialog.svelte";
  import type { PackInclusId } from "./catalogues-complets";
  import AjouterDepuisRawgDialog from "./AjouterDepuisRawgDialog.svelte";
  import AjouterDepuisSteamDialog from "./AjouterDepuisSteamDialog.svelte";
  import MenuContextuel from "./MenuContextuel.svelte";
  import type { ActionMenu } from "./menu-contextuel";
  import Toast from "./Toast.svelte";
  import { tr, labelStatut } from "./i18n";

  let {
    platformId,
    platforms,
    library,
    config,
    confirmer,
    onLibraryChange,
    onLibraryImported,
    onImportFinished,
    onImporterPacksInclus,
    onConfigChange,
    onPlatformChange,
    onOuvrirJeu,
  }: {
    platformId: string | null;
    platforms: Platform[];
    library: GameLibrary | null;
    config: AppConfig;
    confirmer: (message: string) => Promise<boolean>;
    onLibraryChange: (lib: GameLibrary, durableFirst?: boolean) => void | Promise<void>;
    onLibraryImported: (lib: GameLibrary) => void;
    onImportFinished: () => void;
    onImporterPacksInclus: (id: PackInclusId) => Promise<{ ajoutes: number; ignores: number }>;
    onConfigChange: (cfg: AppConfig) => void;
    onPlatformChange: (id: string) => void;
    onOuvrirJeu: (gameId: string) => void;
  } = $props();

  let recherche = $state("");
  let nouveauNom = $state("");
  let filtreStatut = $state<StatutJeu | "Tous">("Tous");
  let steamOuvert = $state(false);
  let rawgAjoutOuvert = $state(false);
  let steamAjoutOuvert = $state(false);
  let importListeOuvert = $state(false);
  let catalogueInclusOuvert = $state(false);
  let importerOuvert = $state(false);
  let importTarget: string | null = null;
  let catalogueTarget: string | null = null;
  let zipImportBusy = $state(false);
  function fermerMenuImportSurExterieur(e: PointerEvent) {
    if (importerOuvert && !(e.target as Element | null)?.closest?.(".catalogue-wrap--import")) {
      importerOuvert = false;
    }
  }
  let messageImport = $state<string | null>(null);
  let messageImportTimeout: ReturnType<typeof setTimeout> | null = null;
  onDestroy(() => { if (messageImportTimeout) clearTimeout(messageImportTimeout); });
  let modeSelection = $state(false);
  let jeuxSelectionnes = $state<Set<string>>(new Set());
  let tagEdition = $state<{ ids: string[]; nom: string; platformId: string } | null>(null);
  let tagsSaisie = $state("");

  const IconeNote = $derived(ICONE_NOTATION_COMPOSANTS[config.iconeNotation]);

  const jeuxFiltres = $derived(
    library
      ? filtrerJeux(library.jeux, recherche).filter((j) => filtreStatut === "Tous" || j.statut === filtreStatut)
      : []
  );

  let requestedPage = $state(0);
  let pageAnchor = $state<HTMLDivElement>();
  const pageInfo = $derived(libraryPage(jeuxFiltres, requestedPage));
  // Reset only on filter/platform change, not on page navigation or selection.
  $effect(() => { void platformId; void recherche; void filtreStatut; requestedPage = 0; });
  $effect(() => { if (requestedPage !== pageInfo.page) requestedPage = pageInfo.page; });
  $effect(() => { void platformId; jeuxSelectionnes = new Set(); modeSelection = false; menuJeu = null; tagEdition = null; });
  function goPage(index: number, fromBottom = false) {
    requestedPage = libraryPage(jeuxFiltres, index).page;
    if (fromBottom) {
      pageAnchor?.querySelector("select")?.focus({ preventScroll: true });
      pageAnchor?.scrollIntoView({ block: "start", behavior: "auto" });
    }
  }

  function afficherMessageImport(message: string) {
    messageImport = message;
    if (messageImportTimeout) clearTimeout(messageImportTimeout);
    messageImportTimeout = setTimeout(() => (messageImport = null), 5000);
  }

  function ajouter() {
    if (!library || !nouveauNom.trim()) return;
    onLibraryChange(ajouterJeu(library, nouveauNom));
    nouveauNom = "";
  }

  async function ajouterJeuAvecJaquette(nom: string, coverUrl: string | null, steamAppId?: number): Promise<string | null> {
    const cible = catalogueTarget;
    return withComposite(async () => {
      if (!cible || !library || platformId !== cible || library.platformId !== cible) {
        throw new Error("Catalogue platform changed.");
      }
      const bibliothequeAvecJeu = ajouterJeu(library, nom);
      await onLibraryChange(bibliothequeAvecJeu, true);
      if (!coverUrl && !steamAppId) return null;
      const nouveauJeu = bibliothequeAvecJeu.jeux[bibliothequeAvecJeu.jeux.length - 1];
      try {
        const chemin = steamAppId
          ? await api.downloadSteamCover(cible, nouveauJeu.id, steamAppId)
          : await api.downloadCover(cible, nouveauJeu.id, coverUrl!);
        if (!library || platformId !== cible || library.platformId !== cible || !library.jeux.some(j => j.id === nouveauJeu.id)) throw new Error("Game or platform changed.");
        await onLibraryChange(modifierJeu(library, nouveauJeu.id, { cover: chemin }), true);
        return null;
      } catch {
        // The game is already committed. A cover failure must never invite a second add.
        return tr(config.langue, "Jeu enregistré ; jaquette non confirmée. Tu peux la vérifier dans sa fiche.", "Game saved; cover not confirmed. Check it in the game details.");
      }
    });
  }

  function basculerModeSelection() {
    modeSelection = !modeSelection;
    jeuxSelectionnes = new Set();
  }

  // --- Menu contextuel (clic droit sur une carte de jeu) -------------------
  let menuJeu = $state<{ x: number; y: number; titre: string; actions: ActionMenu[] } | null>(null);

  function appliquerAuGroupe(ids: string[], patch: Partial<Game>) {
    if (!library || ids.length === 0) return;
    onLibraryChange(modifierPlusieursJeux(library, ids, patch));
    afficherMessageImport(config.langue === "en" ? `${ids.length} game(s) updated.` : `${ids.length} jeu(x) mis à jour.`);
  }

  function ouvrirMenuJeu(e: MouseEvent, jeu: Game) {
    e.preventDefault();
    e.stopPropagation();
    if (!library) return;
    const lib = library;
    const origin = e.currentTarget instanceof HTMLButtonElement ? e.currentTarget : null;
    // Sur un jeu déjà sélectionné, le clic droit agit sur toute la sélection.
    // Sur un autre jeu, il ne modifie jamais involontairement la sélection existante.
    const availableIds = new Set(lib.jeux.map(j => j.id));
    const ids = modeSelection && jeuxSelectionnes.size > 1 && jeuxSelectionnes.has(jeu.id)
      ? [...jeuxSelectionnes].filter((id) => availableIds.has(id)) : [jeu.id];
    const groupe = ids.length > 1;
    const idSet = new Set(ids);
    const elements = lib.jeux.filter((j) => idSet.has(j.id));
    const unSeul = (predicate: (j: Game) => boolean) => elements.every(predicate);
    const actions: ActionMenu[] = [];
    if (!groupe) {
      actions.push(
        { label: tr(config.langue, "Ouvrir la fiche / Modifier", "Open / Edit details"), icone: Award, action: () => onOuvrirJeu(jeu.id) },
        { label: tr(config.langue, "Dupliquer la fiche", "Duplicate game"), icone: Copy, action: () => {
          if (!library) return;
          onLibraryChange(dupliquerJeu(library, jeu.id));
          afficherMessageImport(tr(config.langue, "Fiche dupliquée : le backlog grandit encore !", "Game duplicated: your backlog grows again!"));
        } },
      );
    }
    // Seuls les statuts réellement configurés sont proposés, sans statut fictif.
    for (const [i, statut] of config.statuts.filter((s) => s.visible).entries()) {
      actions.push({
        label: labelStatut(config.langue, statut.id, statut.label, statut.integre),
        groupe: i === 0 ? tr(config.langue, "Changer le statut", "Set status") : undefined,
        actif: unSeul((j) => j.statut === statut.id),
        icone: CheckCircle2,
        action: () => appliquerAuGroupe(ids, { statut: statut.id }),
      });
    }
    const bascules: { cle: "coupDeCoeur" | "envieDeFaire" | "complete100" | "dejaFait"; vrai: string; faux: string; icone: ActionMenu["icone"] }[] = [
      { cle: "coupDeCoeur", vrai: tr(config.langue, "Retirer des favoris", "Remove favorites"), faux: tr(config.langue, "Ajouter aux favoris", "Add to favorites"), icone: Heart },
      { cle: "envieDeFaire", vrai: tr(config.langue, "Retirer « envie de faire »", "Remove want to play"), faux: tr(config.langue, "Marquer « envie de faire »", "Mark want to play"), icone: Star },
      { cle: "complete100", vrai: tr(config.langue, "Retirer le 100 %", "Remove 100%"), faux: tr(config.langue, "Marquer à 100 %", "Mark 100%"), icone: Trophy },
      { cle: "dejaFait", vrai: tr(config.langue, "Réintégrer au tirage", "Include in draw pool"), faux: tr(config.langue, "Exclure du cycle de tirage", "Exclude from draw cycle"), icone: RotateCcw },
    ];
    for (const [i, option] of bascules.entries()) {
      const tousActifs = unSeul((j) => Boolean(j[option.cle]));
      actions.push({
        label: tousActifs ? option.vrai : option.faux,
        groupe: i === 0 ? tr(config.langue, "Actions rapides", "Quick actions") : undefined,
        icone: option.icone,
        actif: tousActifs,
        action: () => appliquerAuGroupe(ids, { [option.cle]: !tousActifs } as Partial<Game>),
      });
    }
    actions.push({
      label: tr(config.langue, "Ajouter des tags…", "Add tags…"),
      icone: Tags,
      groupe: tr(config.langue, "Organisation", "Organization"),
      action: () => {
        if (platformId !== lib.platformId || library?.platformId !== lib.platformId) return;
        origin?.focus({ preventScroll: true });
        tagsSaisie = "";
        tagEdition = { ids, platformId: lib.platformId, nom: groupe ? tr(config.langue, `${ids.length} jeux`, `${ids.length} games`) : jeu.nom };
      },
    });
    if (!groupe) {
      actions.push({ label: tr(config.langue, "Sélectionner / désélectionner", "Select / deselect"), icone: SquareCheck,
        groupe: tr(config.langue, "Sélection", "Selection"), action: () => {
          if (!modeSelection) modeSelection = true;
          basculerSelection(jeu.id);
        } });
    } else {
      actions.push({ label: tr(config.langue, "Désélectionner tout", "Deselect all"), icone: Square,
        groupe: tr(config.langue, "Sélection", "Selection"), action: toutDeselectionner });
    }
    actions.push({
      label: groupe ? tr(config.langue, `Supprimer les ${ids.length} jeux…`, `Delete ${ids.length} games…`)
        : tr(config.langue, "Supprimer ce jeu…", "Delete this game…"),
      icone: Trash2,
      danger: true,
      separateurAvant: true,
      action: async () => {
        const ok = await confirmer(groupe
          ? tr(config.langue, `Supprimer définitivement ${ids.length} jeux sélectionnés ?`, `Delete ${ids.length} selected games permanently?`)
          : tr(config.langue, `Supprimer « ${jeu.nom} » de la bibliothèque ?`, `Delete “${jeu.nom}” from the library?`));
        if (!ok || !library) return;
        onLibraryChange(supprimerPlusieursJeux(library, ids));
        jeuxSelectionnes = new Set([...jeuxSelectionnes].filter((id) => !ids.includes(id)));
        afficherMessageImport(tr(config.langue, "Jeu(x) supprimé(s).", "Game(s) deleted."));
      },
    });
    menuJeu = { x: e.clientX, y: e.clientY, titre: groupe
      ? tr(config.langue, `${ids.length} jeux sélectionnés`, `${ids.length} selected games`) : jeu.nom,
      actions };
  }

  function basculerSelection(gameId: string) {
    const s = new Set(jeuxSelectionnes);
    if (s.has(gameId)) s.delete(gameId);
    else s.add(gameId);
    jeuxSelectionnes = s;
  }

  function annulerTags() {
    tagEdition = null;
    tagsSaisie = "";
  }

  function validerTags() {
    if (!tagEdition || !library || !hasTagInput(tagsSaisie)) return;
    if (platformId !== tagEdition.platformId || library.platformId !== tagEdition.platformId) { annulerTags(); return; }
    const ids = tagEdition.ids.filter(id => library?.jeux.some(j => j.id === id));
    const nombre = ids.length;
    if (!nombre) { annulerTags(); return; }
    const next = ajouterTagsPlusieursJeux(library, ids, tagsSaisie);
    // Consume this dialog before dispatch so repeated submission cannot write twice.
    annulerTags();
    onLibraryChange(next);
    afficherMessageImport(tr(config.langue, `Tags ajoutés sur ${nombre} jeu(x).`, `Tags added to ${nombre} game(s).`));
  }

  function toutSelectionner() {
    jeuxSelectionnes = new Set(jeuxFiltres.map((j) => j.id));
  }

  function toutDeselectionner() {
    jeuxSelectionnes = new Set();
  }

  async function supprimerSelection() {
    if (!library || jeuxSelectionnes.size === 0) return;
    const n = jeuxSelectionnes.size;
    const confirme = await confirmer(config.langue === "en" ? `Delete ${n} selected game${n > 1 ? "s" : ""} from the library?` : `Supprimer ${n} jeu${n > 1 ? "x" : ""} sélectionné${n > 1 ? "s" : ""} de la bibliothèque ?`);
    if (!confirme) return;
    onLibraryChange(supprimerPlusieursJeux(library, [...jeuxSelectionnes]));
    jeuxSelectionnes = new Set();
    modeSelection = false;
    afficherMessageImport(config.langue === "en" ? `${n} game${n > 1 ? "s" : ""} deleted.` : `${n} jeu${n > 1 ? "x" : ""} supprimé${n > 1 ? "s" : ""}.`);
  }


  async function importerDepuisSteam(noms: string[]) {
    await withComposite(async () => {
      if (!library || library.platformId !== platformId || platformId !== importTarget) throw new Error(tr(config.langue, "La plateforme d’import a changé ou est indisponible.", "The import platform changed or is unavailable."));
      const { library: nouvelle, ignores } = ajouterPlusieursJeux(library, noms);
      await onLibraryChange(nouvelle, true);
      afficherMessageImport(config.langue === "en" ? `Steam: ${noms.length - ignores} game(s) imported${ignores > 0 ? `, ${ignores} duplicate(s) ignored` : ""}.` : `Steam : ${noms.length - ignores} jeu(x) importé(s)${ignores > 0 ? `, ${ignores} déjà présent(s) ignoré(s)` : ""}.`);
    });
  }

  async function importerLignesListe(lignes: LigneImport[]) {
    await withComposite(async () => {
      if (!library || library.platformId !== platformId || platformId !== importTarget) throw new Error(tr(config.langue, "La plateforme d’import a changé ou est indisponible.", "The import platform changed or is unavailable."));
      const { library: nouvelle, ignores } = importerLignes(library, lignes);
      await onLibraryChange(nouvelle, true);
      afficherMessageImport(config.langue === "en" ? `${lignes.length - ignores} game(s) imported${ignores > 0 ? `, ${ignores} ignored (duplicate or empty)` : ""}.` : `${lignes.length - ignores} jeu(x) importé(s)${ignores > 0 ? `, ${ignores} ignoré(s) (doublon ou vide)` : ""}.`);
    });
  }

  async function exporterBibliotheque() {
    if (!platformId) return;
    const cible = platformId;
    try {
      const nomPlateforme = (platforms.find((p) => p.id === cible)?.nom ?? cible).replace(/[<>:"/\\|?*\x00-\x1f]/g, "_").slice(0, 80);
      const stamp = new Date().toISOString().replace(/[:.]/g, "-");
      const dest = await save({
        defaultPath: `GameDraw-${nomPlateforme}-${stamp}.zip`,
        filters: [{ name: "Archive GameDraw", extensions: ["zip"] }],
      });
      if (!dest) return;
      await api.exportLibraryZip(cible, dest);
      afficherMessageImport(tr(config.langue, "Bibliothèque exportée.", "Library exported."));
    } catch (e) {
      afficherMessageImport(`${tr(config.langue, "Erreur d’export", "Export error")} : ${String(e)}`);
    }
  }

  async function importerZip() {
    if (!platformId || !library || zipImportBusy) return;
    const cible = platformId;
    zipImportBusy = true;
    try {
      await withArchiveImport(async () => {
        const source = await open({ multiple: false, filters: [{ name: "Archive GameDraw", extensions: ["zip"] }] });
        if (!source || Array.isArray(source)) return;
        if (!library || platformId !== cible || library.platformId !== cible) throw new Error("La plateforme a changé pendant l’import.");
        const { added: ajoutes, ignored: ignores } = await api.importLibraryZip(cible, source, nouvelle => {
          if (platformId !== cible || nouvelle.platformId !== cible) throw new Error("La plateforme a changé pendant l’import.");
          onLibraryImported(nouvelle);
        });
        if (ajoutes > 0) onImportFinished();
        afficherMessageImport(
          config.langue === "en" ? `Archive imported: ${ajoutes} game(s)${ignores > 0 ? `, ${ignores} duplicate(s) ignored` : ""}.` : `Archive importée : ${ajoutes} jeu(x)${ignores > 0 ? `, ${ignores} déjà présent(s) ignoré(s)` : ""}.`
        );
      });
    } catch (e) {
      const recovery = persistenceStatus().sealed ? tr(config.langue, " — Ferme et redémarre GameDraw avant toute modification.", " — Close and restart GameDraw before editing.") : "";
      afficherMessageImport(`${tr(config.langue, "Erreur d’import", "Import error")} : ${String(e)}${recovery}`);
    } finally {
      zipImportBusy = false;
    }
  }
</script>

<svelte:window onpointerdown={fermerMenuImportSurExterieur} onkeydown={(e) => { if (e.key === "Escape" && importerOuvert) { importerOuvert = false; document.querySelector<HTMLButtonElement>(".btn-importer-unifie")?.focus({preventScroll:true}); } }} />

{#if zipImportBusy}
  <p role="status">{tr(config.langue, "Import de la bibliothèque en cours…", "Importing library…")}</p>
{/if}
<section class="bibliotheque" inert={zipImportBusy} aria-busy={zipImportBusy}>
  <div class="chips-plateforme">
    {#each platforms as p}
      <button class="chip-plateforme" class:active={p.id === platformId} onclick={() => onPlatformChange(p.id)}>
        {p.nom}
      </button>
    {/each}
  </div>

  <div class="barre glass">
    <div class="recherche">
      <Search size={16} strokeWidth={2.2} color="var(--studio-muted,var(--muted))" />
      <input type="text" placeholder={tr(config.langue, "Rechercher un jeu…", "Search for a game…")} bind:value={recherche} />
    </div>
    <div class="ajout">
      <input type="text" placeholder={tr(config.langue, "Nom du jeu", "Game name")} bind:value={nouveauNom} onkeydown={(e) => e.key === "Enter" && ajouter()} />
      <button class="btn-ajout" onclick={ajouter} disabled={!nouveauNom.trim()}>
        <Plus size={16} strokeWidth={2.2} />
        {tr(config.langue, "Ajouter", "Add")}
      </button>
      <button class="btn-catalogue" onclick={() => { catalogueTarget = platformId; rawgAjoutOuvert = true; }}>
        <Search size={16} strokeWidth={2.2} />
        {tr(config.langue, "Depuis RAWG", "From RAWG")}
      </button>
      <button class="btn-catalogue" onclick={() => { catalogueTarget = platformId; steamAjoutOuvert = true; }}>
        <Search size={16} strokeWidth={2.2} />
        {tr(config.langue, "Depuis Steam", "From Steam")}
      </button>
    </div>
    <!-- 1.0.7 : accès unique, jamais d'ajout silencieux via le catalogue. -->
    <div class="catalogue-wrap catalogue-wrap--import">
      <button class="btn-catalogue btn-importer-unifie" aria-expanded={importerOuvert} aria-controls={importerOuvert ? "gd-import-sources" : undefined} onclick={() => (importerOuvert = !importerOuvert)}>
        <Upload size={16} strokeWidth={2.2} />
        {tr(config.langue, "Importer des jeux", "Import games")}
      </button>
      {#if importerOuvert}
        <div id="gd-import-sources" class="menu-catalogue menu-import-unifie" role="group" aria-label={tr(config.langue, "Sources d'import", "Import sources")}>
          <button class="menu-import-important" onclick={() => { catalogueInclusOuvert = true; importerOuvert = false; }}>
            <LibraryBig size={16}/>
            <span><strong>{tr(config.langue, "Listes fournies", "Included game lists")}</strong><small>PC · Switch 1 · Switch 2</small></span>
          </button>
          <button onclick={() => { importTarget = platformId; importListeOuvert = true; importerOuvert = false; }}><Upload size={15}/>{tr(config.langue, "Fichier TXT / CSV", "TXT / CSV file")}</button>
          <button onclick={() => { importTarget = platformId; steamOuvert = true; importerOuvert = false; }}><Gamepad2 size={15}/>{tr(config.langue, "Bibliothèque Steam", "Steam library")}</button>
          <button onclick={() => { void importerZip(); importerOuvert = false; }}><Download size={15}/>{tr(config.langue, "Archive GameDraw (.zip)", "GameDraw archive (.zip)")}</button>
          <p class="menu-import-note">{tr(config.langue, "Aucun ajout sans confirmation · doublons ignorés.", "Confirm before adding · duplicates skipped.")}</p>
        </div>
      {/if}
    </div>
    <button class="btn-catalogue" onclick={exporterBibliotheque}>
      <Download size={16} strokeWidth={2.2} />
      {tr(config.langue, "Exporter", "Export")}
    </button>
    <button class="btn-catalogue" class:active={modeSelection} onclick={basculerModeSelection}>
      <SquareCheck size={16} strokeWidth={2.2} />
      {tr(config.langue, "Sélectionner", "Select")}
    </button>
  </div>

  {#if messageImport}
    <Toast message={messageImport} onClose={() => (messageImport = null)} />
  {/if}

  {#if modeSelection}
    <div class="barre-selection glass">
      <span class="compte-selection">{config.langue === "en" ? `${jeuxSelectionnes.size} / ${jeuxFiltres.length} selected` : `${jeuxSelectionnes.size} / ${jeuxFiltres.length} sélectionné(s)`}</span>
      <div class="actions-selection">
        <button class="btn-selection" onclick={toutSelectionner}>
          <SquareCheck size={14} strokeWidth={2.2} />
          {tr(config.langue, "Tout cocher (toutes les pages)", "Select all (all pages)")}
        </button>
        <button class="btn-selection" onclick={toutDeselectionner}>
          <Square size={14} strokeWidth={2.2} />
          {tr(config.langue, "Tout décocher", "Deselect all")}
        </button>
        <button class="btn-selection" onclick={() => appliquerAuGroupe([...jeuxSelectionnes], { statut: "EnCours" })} disabled={jeuxSelectionnes.size === 0} title={tr(config.langue, "Marquer en cours", "Mark in progress")}>
          <CheckCircle2 size={14} />{tr(config.langue, "En cours", "In progress")}
        </button>
        <button class="btn-selection" onclick={() => appliquerAuGroupe([...jeuxSelectionnes], { dejaFait: true })} disabled={jeuxSelectionnes.size === 0}>
          <Layers3 size={14} />{tr(config.langue, "Exclure du cycle", "Exclude from cycle")}
        </button>
        <button class="btn-selection danger" onclick={supprimerSelection} disabled={jeuxSelectionnes.size === 0}>
          <Trash2 size={14} strokeWidth={2.2} />
          {tr(config.langue, "Supprimer", "Delete")} ({jeuxSelectionnes.size})
        </button>
        <button class="btn-selection" onclick={basculerModeSelection}>
          <X size={14} strokeWidth={2.2} />
          {tr(config.langue, "Annuler", "Cancel")}
        </button>
      </div>
    </div>
  {/if}

  {#if library && library.jeux.length > 0}
    <div class="onglets-statut">
      <button class="onglet-statut" class:active={filtreStatut === "Tous"} onclick={() => (filtreStatut = "Tous")}>
        {tr(config.langue, "Tous", "All")}
      </button>
      {#each config.statuts.filter((s) => s.visible) as s}
        <button class="onglet-statut" class:active={filtreStatut === s.id} onclick={() => (filtreStatut = s.id)}>
          <span class="point-statut" style="background: {s.couleur}"></span>
          {labelStatut(config.langue, s.id, s.label, s.integre)}
        </button>
      {/each}
    </div>
  {/if}

  {#if !library || library.jeux.length === 0}
    <div class="accueil-vide glass">
      <Gamepad2 size={32} strokeWidth={1.8} color="var(--studio-muted,var(--muted))" />
      <p class="titre-vide">{tr(config.langue, "Bibliothèque vide", "Empty library")}</p>
      <p class="sous-titre-vide">
        {tr(config.langue, "Ajoute un jeu ci-dessus ou passe par Importer des jeux → Listes fournies pour choisir une liste avant de confirmer.", "Add a game above or use Import games → Included game lists to choose a list and confirm.")}
      </p>
      <button class="btn-catalogue" onclick={() => (catalogueInclusOuvert = true)}>
        <LibraryBig size={16} />
        {tr(config.langue, "Importer les listes de jeux fournies", "Import included game lists")}
      </button>
    </div>
  {:else if jeuxFiltres.length === 0}
    <p class="aucun-resultat">
      {#if recherche.trim()}
        {config.langue === "en" ? `No game matches “${recherche}”.` : `Aucun jeu ne correspond à « ${recherche} ».`}
      {:else}
        {tr(config.langue, "Aucun jeu avec ce statut pour l’instant.", "No game with this status yet.")}
      {/if}
    </p>
  {:else}
    {#if pageInfo.pages > 1}
      <div bind:this={pageAnchor}><LibraryPager info={pageInfo} langue={config.langue} onPage={goPage} /></div>
    {/if}
    <div class="grille" use:motionEntrance use:gameCardMotion>
      {#each pageInfo.items as jeu (jeu.id)}
        {@const statutJeu = trouverStatut(config.statuts, jeu.statut)}
        <button
          class="carte-jeu gd-game-card"
          class:selectionnee={jeuxSelectionnes.has(jeu.id)}
          aria-pressed={modeSelection ? jeuxSelectionnes.has(jeu.id) : undefined}
          onclick={() => (modeSelection ? basculerSelection(jeu.id) : onOuvrirJeu(jeu.id))}
          oncontextmenu={(e) => ouvrirMenuJeu(e, jeu)}
        >
          <span class="gd-card-edge" aria-hidden="true"><span data-card-sheen></span></span>
          {#if modeSelection}
            <span class="case-selection" class:cochee={jeuxSelectionnes.has(jeu.id)} aria-hidden="true">
              {#if jeuxSelectionnes.has(jeu.id)}<SquareCheck size={16} strokeWidth={2.2} color="currentColor" />{:else}<Square size={16} strokeWidth={2} color="currentColor" />{/if}
            </span>
          {/if}
          <div class="cover-mini">
            <CoverImage path={jeu.cover} alt={jeu.nom} />
            {#if jeu.envieDeFaire || jeu.coupDeCoeur || jeu.complete100}
              <div class="badges-coeur">
                {#if jeu.coupDeCoeur}<Heart size={13} strokeWidth={2} fill="var(--danger)" color="var(--danger)" />{/if}
                {#if jeu.envieDeFaire}<Heart size={13} strokeWidth={2} fill="var(--accent)" color="var(--accent)" />{/if}
                {#if jeu.complete100}<Award size={13} strokeWidth={2} fill="#EAB308" color="#EAB308" />{/if}
              </div>
            {/if}
          </div>
          <div class="infos-mini">
            <p class="nom-mini" title={jeu.nom}>{jeu.nom}</p>
            <p class="statut-mini">
              <span class="point-statut" style="background: {statutJeu.couleur}"></span>
              {labelStatut(config.langue, statutJeu.id, statutJeu.label, statutJeu.integre)}
            </p>
            {#if jeu.note > 0}
              <p class="note-mini">
                <IconeNote size={11} strokeWidth={2} fill="var(--accent)" color="var(--accent)" />
                {jeu.note}
              </p>
            {/if}
          </div>
        </button>
      {/each}
    </div>
    {#if pageInfo.pages > 1}<LibraryPager info={pageInfo} langue={config.langue} onPage={(i) => goPage(i, true)} />{/if}
  {/if}
</section>

{#if steamOuvert}
  <SteamImportDialog
    steamApiKey={config.steamApiKey}
    steamId64={config.steamId64}
    onImport={importerDepuisSteam}
    onClose={() => (steamOuvert = false)}
  />
{/if}

{#if importListeOuvert}
  <ImportListeDialog statutsConnus={config.statuts} onImport={importerLignesListe} onClose={() => (importListeOuvert = false)} />
{/if}

{#if catalogueInclusOuvert}
  <CatalogueInclusDialog {config} onImport={onImporterPacksInclus} onClose={() => (catalogueInclusOuvert = false)} />
{/if}

{#if rawgAjoutOuvert}
  <AjouterDepuisRawgDialog rawgApiKey={config.rawgApiKey} onAjouter={ajouterJeuAvecJaquette} onClose={() => (rawgAjoutOuvert = false)} />
{/if}
{#if menuJeu}
  <MenuContextuel x={menuJeu.x} y={menuJeu.y} titre={menuJeu.titre} actions={menuJeu.actions} onClose={() => (menuJeu = null)} />
{/if}

{#if tagEdition}
  <dialog class="tags-dialog" use:dataModal={annulerTags} aria-labelledby="tags-dialog-title" aria-describedby="tags-dialog-help">
    <form class="tags-form" onsubmit={(e) => { e.preventDefault(); validerTags(); }}>
      <div class="tags-dialog-titre"><span class="tags-emblem" aria-hidden="true"><Tags size={19}/></span><strong id="tags-dialog-title">{tr(config.langue, "Ajouter des tags", "Add tags")}</strong></div>
      <p>{tagEdition.nom}</p>
      <label for="gd-context-tags">{tr(config.langue, "Tags séparés par des virgules", "Comma-separated tags")}</label>
      <input id="gd-context-tags" type="text" bind:value={tagsSaisie} placeholder={tr(config.langue, "Ex. RPG, coop, à découvrir", "E.g. RPG, co-op, to discover")} />
      <small id="tags-dialog-help">{tr(config.langue, "Les tags existants sont conservés ; les doublons sont ignorés.", "Existing tags are kept; duplicates are ignored.")}</small>
      <div class="tags-actions">
        <button type="button" onclick={annulerTags}>{tr(config.langue, "Annuler", "Cancel")}</button>
        <button type="submit" class="tags-confirmer" disabled={!hasTagInput(tagsSaisie)}>{tr(config.langue, "Ajouter", "Add")}</button>
      </div>
    </form>
  </dialog>
{/if}

{#if steamAjoutOuvert}
  <AjouterDepuisSteamDialog onAjouter={ajouterJeuAvecJaquette} onClose={() => (steamAjoutOuvert = false)} />
{/if}

<style>
  .bibliotheque {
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
    color: var(--muted);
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

  .onglets-statut {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .onglet-statut {
    display: flex;
    align-items: center;
    gap: 5px;
    background: transparent;
    color: var(--muted);
    border: 1px solid var(--border);
    font-family: var(--font-body);
    font-size: 0.78rem;
    padding: 4px 10px;
    border-radius: 999px;
    cursor: pointer;
    transition: background-color 0.15s ease, color 0.15s ease, border-color 0.15s ease;
  }
  .onglet-statut:hover {
    border-color: color-mix(in srgb, var(--accent) 50%, var(--border));
  }
  .onglet-statut.active {
    background: color-mix(in srgb, var(--accent) 18%, transparent);
    color: var(--text);
    border-color: var(--accent);
  }

  .barre {
    padding: var(--space-3);
    display: grid;
    grid-template-columns: repeat(6,minmax(0,1fr));
    gap: var(--space-2);
    align-items: center;
    /* Le contexte isolé Crystal conserve le niveau historique de la barre :
       les menus déroulants doivent rester au-dessus des cartes. */
    position: relative;
    z-index: 40;
    overflow: visible;
  }

  .recherche {
    display: flex;
    align-items: center;
    gap: 6px;
    background: color-mix(in srgb, var(--input) 85%, transparent);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 6px 10px;
    grid-column: span 2;
    min-width: 0;
    transition: border-color 0.15s ease, box-shadow 0.15s ease;
  }
  .recherche:focus-within {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 20%, transparent);
  }
  .recherche input {
    min-width:0;
    background: transparent;
    border: none;
    color: var(--text);
    font-family: var(--font-body);
    font-size: 0.85rem;
    width: 100%;
  }

  .ajout {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    grid-column: span 4;
    min-width: 0;
  }
  .ajout input {
    background: color-mix(in srgb, var(--input) 85%, transparent);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 6px 10px;
    color: var(--text);
    font-family: var(--font-body);
    font-size: 0.85rem;
    flex: 1 1 150px;
    min-width: min(150px,100%);
    transition: border-color 0.15s ease, box-shadow 0.15s ease;
  }
  .barre input::placeholder { color:var(--studio-muted,var(--muted)); opacity:1; }
  .ajout input:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 20%, transparent);
  }

  .btn-ajout,
  .btn-catalogue {
    display: flex;
    align-items: center;
    gap: 6px;
    background: var(--accent);
    color: var(--on-accent);
    border: none;
    border-radius: var(--radius-sm);
    padding: 6px 12px;
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 0.85rem;
    cursor: pointer;
    white-space: nowrap;
  }
  .btn-ajout:disabled {
    opacity:1;
    border:1px dashed var(--border);
    color:var(--studio-text,var(--text));
    background:var(--input);
    cursor: not-allowed;
  }
  .btn-catalogue {
    background: color-mix(in srgb, var(--input) 85%, transparent);
    color: var(--text);
    border: 1px solid var(--border);
  }
  .btn-catalogue.active {
    background: var(--accent);
    color: var(--on-accent);
    border-color: var(--accent);
  }

  .catalogue-wrap {
    position: relative;
  }
  /* Le menu d’import unique reste ancré sous son bouton, sans chevaucher les cartes. */
  .catalogue-wrap--import, .barre > .btn-catalogue { grid-column: span 2; justify-self:start; max-width:100%; }
  .catalogue-wrap--import .menu-catalogue {
    left: 0;
    right: auto;
  }
  .menu-catalogue {
    position: absolute;
    top: calc(100% + 6px);
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 6px;
    min-width: 160px;
    max-width: min(260px, calc(100vw - 24px));
    z-index: 80;
    /* Fond opaque plutôt que la classe .glass ici : ce petit menu flotte
       déjà au-dessus d'une barre d'outils elle-même en verre — empiler un
       deuxième flou dessus a déjà causé un artefact de rendu par le passé
       (voir le bug du gel de fenêtre). Un fond simple évite le risque. */
    background: var(--card);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    box-shadow: 0 8px 30px rgba(0, 0, 0, 0.35);
  }
  .menu-import-unifie { width:min(300px, calc(100vw - 30px)); min-width:0; max-width:calc(100vw - 30px); padding:9px; gap:5px; background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 12%,transparent),0 10px 24px var(--studio-shadow); }
  .menu-import-unifie button { display:flex; align-items:center; gap:10px; min-height:40px; transition:background-color 140ms,border-color 140ms; overflow-wrap:anywhere; }
  .menu-import-unifie button:focus-visible { outline:2px solid var(--studio-outline,var(--accent)); outline-offset:-2px; }
  .menu-import-unifie button svg { flex-shrink:0; }
  .menu-import-unifie .menu-import-important { background:color-mix(in srgb,var(--accent) 13%,var(--card)); border:1px solid color-mix(in srgb,var(--accent) 26%,var(--border)); padding:11px; }
  .menu-import-unifie .menu-import-important span { display:grid; gap:3px; }
  .menu-import-unifie .menu-import-important small { font-size:.71rem; color:var(--muted); }
  .menu-import-note { font-size:.69rem; line-height:1.35; color:var(--studio-muted,var(--muted)); margin:3px 7px 2px; }
  .menu-catalogue button {
    background: transparent;
    border: none;
    color: var(--text);
    text-align: left;
    padding: 6px 8px;
    border-radius: 6px;
    font-family: var(--font-body);
    font-size: 0.85rem;
    cursor: pointer;
  }
  .menu-catalogue button:hover {
    background: color-mix(in srgb, var(--accent) 18%, transparent);
  }

  .accueil-vide {
    padding: var(--space-5);
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: 6px;
  }
  .titre-vide {
    font-family: var(--font-display);
    font-weight: 700;
    font-size: 1.1rem;
    color: var(--text);
    margin: var(--space-2) 0 0;
  }
  .sous-titre-vide {
    color: var(--studio-muted,var(--muted));
    font-size: 0.85rem;
    margin: 0;
    max-width: 36ch;
  }

  .aucun-resultat {
    color: var(--muted);
    text-align: center;
    font-size: 0.9rem;
  }


  .grille {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 120px), 1fr));
    gap: var(--space-2);
  }

  .carte-jeu {
    min-width: 0;
    position: relative;
    display: flex;
    flex-direction: column;
    padding: 8px;
    text-align: left;
    cursor: pointer;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: linear-gradient(155deg, var(--studio-top, var(--card)), var(--studio-bottom, var(--card)));
    box-shadow: inset 0 1px 0 color-mix(in srgb, var(--text) 14%, transparent), inset 0 -2px 0 color-mix(in srgb, var(--border) 28%, transparent), 0 2px 4px var(--studio-shadow, transparent), 0 5px 12px var(--studio-shadow, transparent);
    transition: transform 160ms var(--ui-ease), border-color 160ms ease;
  }
  @media (hover: hover) and (pointer: fine) and (prefers-reduced-motion: no-preference) and (forced-colors: none) {
    .carte-jeu:hover { transform: translateY(-2px); }
    .carte-jeu:active { transform: translateY(0); }
  }
  .carte-jeu:focus-visible {
    border-color: var(--studio-outline, var(--accent));
  }
  @media (hover: hover) and (pointer: fine) {
    .carte-jeu:hover { border-color: var(--studio-outline, var(--accent)); }
  }
  @media (prefers-reduced-motion: reduce), (forced-colors: active) {
    .carte-jeu, .carte-jeu:hover, .carte-jeu:active { transform: none; transition: none; }
  }

  .cover-mini {
    position: relative;
    width: 100%;
    aspect-ratio: 3 / 4;
    border-radius: 8px;
    overflow: hidden;
    background: var(--input);
    margin-bottom: 6px;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .cover-mini :global(.gamedraw-cover-image) {
    width: 100%;
    height: 100%;
    object-fit: contain;
    object-position: center center;
  }


  .badges-coeur {
    position: absolute;
    z-index: 2;
    padding: 3px;
    border-radius: 6px;
    background: rgba(15, 17, 24, .82);
    top: 6px;
    right: 6px;
    display: flex;
    gap: 3px;
  }

  .nom-mini {
    width: 100%;
    min-width: 0;
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 0.85rem;
    color: var(--studio-text, var(--text));
    margin: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    overflow-wrap: anywhere;
    line-height: 1.3;
    min-height: 2.6em;
  }
  .infos-mini { min-width: 0; width: 100%; }
  .statut-mini {
    overflow-wrap: anywhere;
    display: flex;
    align-items: center;
    gap: 4px;
    color: var(--studio-muted, var(--muted));
    font-size: 0.72rem;
    margin: 2px 0 0;
  }
  .point-statut {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    border: 1px solid color-mix(in srgb, var(--border) 60%, transparent);
    flex-shrink: 0;
  }
  .note-mini {
    display: flex;
    align-items: center;
    gap: 3px;
    color: var(--studio-ink, var(--accent));
    font-size: 0.72rem;
    margin: 2px 0 0;
  }

  .barre-selection {
    padding: var(--space-2) var(--space-3);
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
  }
  .compte-selection {
    color: var(--studio-muted,var(--muted));
    font-size: 0.85rem;
  }
  .actions-selection {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .btn-selection {
    display: flex;
    align-items: center;
    gap: 5px;
    background: color-mix(in srgb, var(--input) 85%, transparent);
    color: var(--text);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 5px 10px;
    font-family: var(--font-body);
    font-size: 0.8rem;
    cursor: pointer;
  }
  .btn-selection:hover:not(:disabled) {
    border-color: color-mix(in srgb, var(--accent) 50%, var(--border));
  }
  .btn-selection.danger {
    color: var(--danger);
    border-color: color-mix(in srgb, var(--danger) 50%, var(--border));
  }
  .btn-selection.danger:hover:not(:disabled) {
    background: color-mix(in srgb, var(--danger) 12%, transparent);
  }
  .btn-selection:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .carte-jeu.selectionnee {
    border-color: var(--studio-outline,var(--accent));
    box-shadow: inset 0 0 0 1px var(--studio-outline,var(--accent)), 0 0 0 2px color-mix(in srgb, var(--accent) 20%, transparent), 0 5px 12px var(--studio-shadow, transparent);
  }
  .case-selection {
    position: absolute;
    top: 6px;
    left: 6px;
    z-index: 2;
    background: var(--studio-top,var(--card));
    color: var(--studio-text,var(--text));
    border: 1px solid var(--studio-outline,var(--accent));
    border-radius: 8px;
    width: 26px; height: 26px;
    display: grid; place-items:center;
    pointer-events:none;
  }

  /* T8S — native tag modal, no backdrop blur. */
  .tags-dialog::backdrop { background:rgba(8,9,18,.80); }
  .tags-dialog { position:fixed; inset:0; margin:auto; box-sizing:border-box; width:min(420px,calc(100vw - 36px)); max-width:none; max-height:calc(100dvh - 36px); overflow-y:auto; overscroll-behavior:contain; overflow-wrap:anywhere; padding:22px; border-radius:16px; background:linear-gradient(155deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); color:var(--studio-text,var(--text)); border:1px solid var(--studio-outline,var(--border)); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 14%,transparent),0 12px 28px var(--studio-shadow,#0002),0 25px 70px rgba(0,0,0,.45); }
  .tags-form { display:flex; flex-direction:column; gap:12px; min-width:0; }
  .tags-dialog-titre { display:flex; align-items:center; gap:8px; font-family:var(--font-display); font-size:1.1rem; }
  .tags-emblem { display:grid; place-items:center; flex:0 0 34px; height:34px; border-radius:10px; border:1px solid var(--studio-outline,var(--border)); color:var(--studio-ink,var(--accent)); background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 14%,transparent); }
  .tags-dialog p { color:var(--studio-muted,var(--muted)); font-size:.85rem; margin:0; }
  .tags-dialog label { font-size:.82rem; font-weight:600; }
  .tags-dialog input { width:100%; color:var(--studio-text,var(--text)); background:var(--input); border:1px solid var(--border); border-radius:9px; padding:11px; }
  .tags-dialog input::placeholder { color:var(--studio-muted,var(--muted)); opacity:1; }
  .tags-dialog input:focus-visible,.tags-actions button:focus-visible { outline:2px solid var(--studio-outline,var(--accent)); outline-offset:2px; }
  .tags-dialog small { color:var(--studio-muted,var(--muted)); line-height:1.5; }
  .tags-actions { display:flex; flex-wrap:wrap; justify-content:flex-end; gap:9px; }
  .tags-actions button { background:var(--input); border:1px solid var(--border); border-radius:9px; color:var(--studio-text,var(--text)); font-family:var(--font-display); padding:8px 14px; cursor:pointer; }
  .tags-actions .tags-confirmer { background:var(--accent); border-color:var(--accent); color:var(--on-accent); font-weight:800; }
  .tags-actions button:disabled { opacity:1; cursor:not-allowed; border-style:dashed; background:var(--input); color:var(--studio-text,var(--text)); }
  @media (forced-colors:active) {
    .tags-dialog::backdrop { background:Canvas; }
    .tags-dialog { background:Canvas; color:CanvasText; border-color:CanvasText; box-shadow:none; }
    .tags-emblem { background:Canvas; color:CanvasText; border-color:CanvasText; box-shadow:none; }
    .tags-dialog input,.tags-actions button { background:ButtonFace; color:ButtonText; border-color:ButtonText; }
    .tags-actions button:disabled { color:GrayText; border-color:GrayText; }
    .tags-dialog input:focus-visible,.tags-actions button:focus-visible { outline-color:Highlight; }
  }

  /* T8R — allow the existing toolbar controls to wrap in narrow windows. */
  @media (max-width:640px) {
    .recherche,.ajout,.catalogue-wrap--import { grid-column:1/-1; }
    .ajout input { flex:1 1 100%; }
    .accueil-vide .btn-catalogue { white-space:normal; max-width:100%; overflow-wrap:anywhere; }
    .barre > .btn-catalogue { grid-column:span 3; }
    .catalogue-wrap--import { justify-self:stretch; }
    .catalogue-wrap--import .menu-import-unifie { width:min(300px,100%); max-width:100%; }
  }
  /* T8K — inset crystal frame and satin metadata, independent of bitmap. */
  .cover-mini::after { content:""; position:absolute; inset:0; border-radius:inherit; pointer-events:none; box-shadow:inset 0 0 0 1px color-mix(in srgb, var(--studio-outline,var(--accent)) 40%,transparent), inset 0 1px 0 #ffffff26; }
  .statut-mini { width:fit-content; max-width:100%; min-width:0; padding:3px 6px; border:1px solid var(--border); border-radius:7px; background:var(--input); color:var(--studio-text,var(--text)); line-height:1.35; }
  .note-mini { width:fit-content; max-width:100%; padding:2px 6px; border:1px solid var(--border); border-radius:7px; background:var(--studio-top,var(--card)); color:var(--studio-ink,var(--accent)); font-variant-numeric:tabular-nums; }
  .note-mini :global(svg) { flex:none; color:currentColor; }
  @media (forced-colors: active) {
    .carte-jeu { border-color:ButtonText; box-shadow:none; }
    .cover-mini::after { box-shadow:none; border:1px solid ButtonText; }
    .statut-mini, .note-mini { border-color:ButtonText; color:ButtonText; }
  }
  .case-selection.cochee { background:var(--accent); color:var(--on-accent); }
  @media (forced-colors: active) {
    .carte-jeu.selectionnee { border-color:Highlight; box-shadow:none; outline:2px solid Highlight; }
    .carte-jeu.selectionnee:focus-visible { outline:2px solid Highlight; outline-offset:3px; }
    .case-selection { color:ButtonText; background:ButtonFace; border-color:ButtonText; }
    .case-selection.cochee { color:HighlightText; background:Highlight; border-color:Highlight; forced-color-adjust:none; }
  }
</style>
