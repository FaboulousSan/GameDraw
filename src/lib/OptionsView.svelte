<script lang="ts">
  import WindowsStartupCard from "./WindowsStartupCard.svelte";
  import WindowPlacementCard from "./WindowPlacementCard.svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { normalizeChristmas, normalizeGarlandPattern, GARLAND_PATTERNS, GARLAND_PALETTES, GARLAND_SPEEDS, garlandPalette, garlandSpeed, garlandBrightness, garlandBrightnessPatch, garlandOptics, garlandDuration, garlandRecipeReset, type ChristmasSettings } from "./christmas";
  import { onDestroy, untrack, tick } from "svelte";
  import { prefersReducedMotion, motionView, saveConfirmationMotion } from "./ui-motion";
  import { dataModal } from "./data-modal.mjs";
  import { drawResultMotion } from "./theme-motion.mjs";
  import { settingsNavMotion } from "./theme-motion.mjs";
  import { createSettingsSaveTracker } from "./settings-save";
  import { Bell, Dices, Link2, Palette, Play, Trash2, Plus, X, Tags, Eye, EyeOff, Database, Download, Upload, Loader2, Info, Languages, ShieldAlert, CheckCircle2, DoorOpen, ChevronLeft, ChevronRight, Search, LibraryBig, Image } from "@lucide/svelte";
  import { save, open } from "@tauri-apps/plugin-dialog";
  import { jouerSon, SON_LABELS, SON_ORDER } from "./sons";
  import { ONGLETS_MASQUABLES, BLOCS_RECAP, STYLES_CHRONO, type OngletMasquable } from "./types";
  import type { AppConfig, Historique, ObjectifSession, UniteDuree } from "./types";
  import { objectifEnMinutes, formaterObjectif } from "./types";
  import { ANIMATION_FAMILLES, ANIMATION_STYLE_LABELS, drawAnimations, clearAnimationNodes } from "./animations/animations";
  import { FX_PROFILES, fxBudget, normalizeFxProfile, stopParticles } from "./effects/engine";
  import { EFFECT_FAMILLES, REVEAL_EFFECT_LABELS, revealEffects, snowDurationMs, natureDurationMs } from "./effects/effects";
  import { studioSaveLabel, REVEAL_EN, FAMILY_EN, compileStudioSearch, adjacentReveal, DRAW_EN, DRAW_FAMILY_EN, DRAW_GLYPHS, REVEAL_GLYPHS } from "./reveal-studio.mjs";
  import { ajouterStatut, supprimerStatut, basculerVisibiliteStatut, modifierCouleurStatut } from "./statuts";
  import { api, persistenceStatus } from "./api";
  import NotificationPreferences from "./NotificationPreferences.svelte";
  import { tr, labelStatut } from "./i18n";
  import MotionDropdown from "./MotionDropdown.svelte";
  import ThemeStudio from "./ThemeStudio.svelte";
  import CoverFinishStudio from "./CoverFinishStudio.svelte";
  import MaterialStudio from "./MaterialStudio.svelte";
  import PerformanceMonitor from "./PerformanceMonitor.svelte";
  import { MATERIALS, normalizeMaterial } from "./materials";
  import GithubUpdatesView from "./GithubUpdatesView.svelte";
  import { validateBackupInspection, backupInspectionNeedsReview, type BackupInspection } from "./backup-inspection";
  import { trySummarizeCoverHealth, serializeCoverHealth } from "./data-health-summary";
  import type { RecoveryReport, RecoveryProblem } from "./recovery-report";
  import { filterCoverIssues, type CoverIssueFilter } from "./data-health-filter";
  import type { GithubRelease } from "./api";
  import { APP_NAME, APP_VERSION, APP_BUILD, APP_CREATOR, APP_COPYRIGHT, APP_COPYRIGHT_EN } from "./app-meta";

  let {
    config,
    historique,
    confirmer,
    canPrepareUpdate,
    onConfigChange: persistConfigCallback,
    onEffacerHistorique,
    onNotificationPreview,
    openUpdates = 0,
    discoveredUpdate = null,
    desktopIconStatus = "", iconStatus = "", onRetryIcons,
  }: {
    config: AppConfig;
    historique: Historique;
    confirmer: (message: string) => Promise<boolean>;
    canPrepareUpdate: () => boolean;
    onConfigChange: (cfg: AppConfig) => void | Promise<void>;
    onEffacerHistorique: () => void;
    onNotificationPreview: (message: string) => void;
    openUpdates?: number;
    discoveredUpdate?: GithubRelease | null;
    desktopIconStatus?: string; iconStatus?: string; onRetryIcons: () => void;
  } = $props();

  const christmas = $derived(normalizeChristmas(config.christmas));
  const garlandReset = $derived(garlandRecipeReset(christmas));
  const garlandPreviewColors = $derived(garlandPalette(christmas.garlandPalette).colors);
  let garlandDraft = $state<number | null>(null);
  const garlandPercent = $derived(garlandDraft ?? garlandBrightness(christmas.garlandBrightness, christmas.garlandIntensity));
  const garlandPreviewIntensity = $derived(garlandOptics(christmas.garlandIntensity, garlandPercent));
  function commitGarlandBrightness(value: number) {
    garlandDraft = null;
    if (value !== garlandBrightness(christmas.garlandBrightness, christmas.garlandIntensity)) updateChristmas(garlandBrightnessPatch(value));
  }
  function resetGarlandRecipe() {
    garlandDraft = null;
    if (garlandReset) updateChristmas(garlandReset);
  }
  function revealLabel(effect: AppConfig["revealEffect"]) {
    return config.langue === "en" ? REVEAL_EN[effect] : REVEAL_EFFECT_LABELS[effect];
  }
  function familyLabel(index: number) {
    return config.langue === "en" ? FAMILY_EN[index] : EFFECT_FAMILLES[index].titre;
  }
  function updateChristmas(patch: Partial<ChristmasSettings>) {
    onConfigChange({ ...config, christmas: { ...christmas, ...patch } });
  }
  type Categorie = "notifications" | "tirage" | "connexion" | "apparence" | "statuts" | "donnees" | "misesajour" | "apropos";
  // svelte-ignore state_referenced_locally
  let advancedDrawOpen = $state(false);
  const releaseHistoryUrl = "https://github.com/FaboulousSan/GameDraw/releases";
  let releaseLinkFailed = $state(false);
  async function openReleaseHistory() {
    try {
      await openUrl(releaseHistoryUrl);
      releaseLinkFailed = false;
    } catch {
      releaseLinkFailed = true;
    }
  }

  let categorie = $state<Categorie>(untrack(() => openUpdates ? "misesajour" : "tirage"));
  const categories = [
    { id: "tirage", icon: Dices, fr: "Tirage", en: "Draw", descFr: "Animations, sons et objectifs de session.", descEn: "Animations, sounds and session goals." },
    { id: "apparence", icon: Palette, fr: "Apparence", en: "Appearance", descFr: "Thèmes, transitions et personnalisation visuelle.", descEn: "Themes, transitions and visual customization." },
    { id: "statuts", icon: Tags, fr: "Statuts", en: "Statuses", descFr: "Catégories, couleurs et visibilité des statuts.", descEn: "Categories, colors and status visibility." },
    { id: "notifications", icon: Bell, fr: "Notifications", en: "Notifications", descFr: "Canaux GameDraw et Windows, tests et autorisations.", descEn: "GameDraw and Windows channels, tests and permissions." },
    { id: "connexion", icon: Link2, fr: "Connexion", en: "Connections", descFr: "Services externes et sources de jaquettes.", descEn: "External services and cover sources." },
    { id: "donnees", icon: Database, fr: "Données", en: "Data", descFr: "Sauvegarde, restauration et diagnostic des jaquettes.", descEn: "Backup, restore and cover diagnostics." },
    { id: "misesajour", icon: Download, fr: "Mises à jour", en: "Updates", descFr: "Versions disponibles et préférences de téléchargement.", descEn: "Available releases and download preferences." },
    { id: "apropos", icon: Info, fr: "À propos", en: "About", descFr: "Version, langue et informations sur GameDraw.", descEn: "Version, language and GameDraw information." },
  ] as const satisfies readonly { id: Categorie; icon: typeof Dices; fr: string; en: string; descFr: string; descEn: string }[];
  const selectedCategory = $derived(categories.find(item => item.id === categorie) ?? categories[0]);
  // Restore a known config write failure from the renderer-wide queue on re-entry.
  let saveStatus = $state<"idle" | "saving" | "saved" | "error">(persistenceStatus().failedSaves.includes("config") ? "error" : "idle");
  const saveTracker = createSettingsSaveTracker<AppConfig>(cfg => persistConfigCallback(cfg), status => { saveStatus = status; });
  // Ordinary controls handle errors here; child studios retain their own rejection feedback.
  function onConfigChange(cfg: AppConfig) { void saveTracker.save(cfg).catch(() => {}); }
  function saveStudioConfig(cfg: AppConfig) { return saveTracker.save(cfg); }
  function retryConfigSave() {
    if (disposed || saveStatus !== "error") return;
    onConfigChange(config);
  }
  function categoryHeadingMotion(node: HTMLElement, transition: AppConfig["transitionOnglets"]) {
    if (transition === "aucune" || node.ownerDocument.defaultView?.matchMedia("(forced-colors: active)").matches) return;
    return motionView(node, transition === "glissement" ? 1 : 0);
  }
  let disposed = false;
  let dataRequestEpoch = 0;
  let steamGridTestEpoch = 0;
  onDestroy(() => { disposed = true; stopPreview(); saveTracker.dispose(); dataRequestEpoch++; steamGridTestEpoch++; });
  function choisirCategorie(next: Categorie) {
    if (categorie === next) return;
    if (categorie === "donnees") { dataRequestEpoch++; backupCheck = null; backupCheckError = false; }
    if (categorie === "connexion") { rawgKeyVisible = false; steamKeyVisible = false; steamGridKeyVisible = false; }
    if (categorie === "tirage") {
      stopPreview();
      advancedDrawOpen = false;
      stageExpanded = false;
      stageLayoutEpoch++;
      drawDraft = null;
      revealDraft = null;
    }
    categorie = next;
  }
  $effect(() => { if (openUpdates) untrack(() => choisirCategorie("misesajour")); });
  // HF5 : diagnostic SteamGridDB local à l'application, jamais une fenêtre web.
  // svelte-ignore state_referenced_locally -- brouillon de clé modifiable avant sauvegarde (évite des écritures disque à chaque touche).
  let steamGridDraft = $state(config.steamgriddbApiKey);
  let steamGridTesting = $state(false);
  let steamGridTestMessage = $state<string | null>(null);
  let steamGridTestOk = $state(false);
  let steamGridKeyVisible = $state(false);
  let rawgKeyVisible = $state(false);
  let steamKeyVisible = $state(false);
  function invaliderTestSteamGridDB() {
    steamGridTestEpoch++;
    steamGridTestMessage = null;
    steamGridTestOk = false;
  }
  async function testerSteamGridDB() {
    if (disposed || steamGridTesting) return;
    steamGridTestMessage = null;
    steamGridTestOk = false;
    const key = steamGridDraft.trim();
    if (!key) {
      steamGridTestMessage = tr(config.langue, "Aucune clé renseignée. Le mode manuel reste disponible dans la fiche.", "No key entered. Manual mode remains available in game details.");
      return;
    }
    steamGridTesting = true;
    const epoch = steamGridTestEpoch;
    try {
      await api.steamgriddbGames(key, "Portal");
      if (disposed || epoch !== steamGridTestEpoch || key !== steamGridDraft.trim()) return;
      steamGridTestOk = true;
      steamGridTestMessage = tr(config.langue, "Connexion API SteamGridDB opérationnelle.", "SteamGridDB API connection successful.");
    } catch (e) {
      if (disposed || epoch !== steamGridTestEpoch || key !== steamGridDraft.trim()) return;
      // Do not display remote errors that may echo a credential.
      steamGridTestMessage = tr(config.langue, "Connexion non validée. Vérifie la clé et le réseau.", "Connection not verified. Check the key and network.");
    } finally {
      steamGridTesting = false;
    }
  }


  let nouveauStatutLabel = $state("");
  let nouveauStatutCouleur = $state("#89B4FA");
  let diagnosticEnCours = $state(false);
  let backupCheckBusy = $state(false);
  let backupCheck = $state<BackupInspection | null>(null);
  let backupCheckError = $state(false);
  let diagnostic = $state<RecoveryReport | null>(null);
  const healthSummary = $derived(trySummarizeCoverHealth(diagnostic));
  const healthShareText = $derived(healthSummary ? serializeCoverHealth(healthSummary) : "");
  let healthCopyStatus = $state<"idle" | "copied" | "failed">("idle");
  async function copyHealthSummary() {
    const snapshot = diagnostic;
    if (!healthShareText) return;
    healthCopyStatus = "idle";
    try {
      await navigator.clipboard.writeText(healthShareText);
      if (!disposed && diagnostic === snapshot) healthCopyStatus = "copied";
    } catch { if (!disposed && diagnostic === snapshot) healthCopyStatus = "failed"; }
  }
  let diagnosticError = $state("");
  let diagnosticPage = $state(0);
  let diagnosticFilter = $state<CoverIssueFilter>("all");
  let diagnosticQuery = $state("");
  const filteredIssues = $derived(filterCoverIssues(diagnostic?.problems ?? [], diagnosticFilter, diagnosticQuery));
  let diagnosticTime = $state("");
  const diagnosticPageSize = 20;
  async function analyserJaquettes() {
    if (disposed || recoveryRequired || backupCheckBusy || diagnosticEnCours || sauvegardeEnCours || restaurationEnCours || suppressionEnCours || confirmationSuppression || restaurationTerminee || suppressionTerminee) return;
    diagnosticEnCours = true;
    diagnostic = null;
    healthCopyStatus = "idle";
    diagnosticError = "";
    diagnosticPage = 0;
    diagnosticFilter = "all";
    diagnosticQuery = "";
    try {
      diagnostic = await api.inspectLibraryRecovery();
      diagnosticTime = new Date().toLocaleTimeString(config.langue === "fr" ? "fr-FR" : "en-US");
    } catch (e) {
      diagnosticError = String(e);
    } finally { diagnosticEnCours = false; }
  }
  function diagnosticLabel(status: RecoveryProblem["status"]): string {
    switch (status) {
      case "relocated": return tr(config.langue, "Déplacement possible", "Possible relocation");
      case "missing": return tr(config.langue, "Jaquette manquante", "Missing cover");
      case "invalid": return tr(config.langue, "En-tête image invalide", "Invalid image header");
      default: return tr(config.langue, "Référence non résolue", "Unresolved reference");
    }
  }
  let sauvegardeEnCours = $state(false);
  let restaurationEnCours = $state(false);
  let restaurationTerminee = $state(false);
  let messageDonnees = $state<string | null>(null);
  let dataMessageKind = $state<"backup" | "restore" | "delete">("backup");
  let dataMessageError = $state(false);
  let restaurationCommit = $state(false);
  let recoveryRequired = $state(false);
  let closingRecovery = $state(false);
  function cancelDeletion() {
    if (suppressionEnCours || suppressionTerminee || recoveryRequired) return;
    confirmationSuppression = false; saisieSuppression = "";
  }
  // Suppression totale : deux étapes (bouton puis saisie du mot) — une
  // action irréversible ne doit jamais être à un seul clic de distance.
  let confirmationSuppression = $state(false);
  let saisieSuppression = $state("");
  let suppressionEnCours = $state(false);
  let suppressionTerminee = $state(false);
  let erreurFermeture = $state("");

  function formaterObjectifLangue(o: ObjectifSession): string {
    if (config.langue === "fr") return formaterObjectif(o);
    const unite = o.unite === "minutes" ? (o.valeur === 1 ? "minute" : "minutes")
      : o.unite === "heures" ? (o.valeur === 1 ? "hour" : "hours")
      : (o.valeur === 1 ? "day" : "days");
    return `${o.valeur} ${unite}`;
  }

  async function supprimerToutesDonnees() {
    if (!confirmationSuppression || disposed || recoveryRequired || backupCheckBusy || diagnosticEnCours || saisieSuppression.trim().toUpperCase() !== "SUPPRIMER" || suppressionEnCours || sauvegardeEnCours || restaurationEnCours) return;
    diagnostic = null;
    suppressionEnCours = true;
    dataMessageKind = "delete"; dataMessageError = false;
    messageDonnees = null;
    try {
      await api.effacerToutesDonnees();
      messageDonnees = tr(config.langue,
        "Boss final vaincu : la bibliothèque est repartie dans le néant ! Ferme GameDraw maintenant, puis relance-le pour repartir de zéro.",
        "Final boss defeated: your library has vanished into the void! Close GameDraw now, then reopen it for a fresh start.");
      suppressionTerminee = true;
      confirmationSuppression = false;
      saisieSuppression = "";
    } catch (e) {
      dataMessageError = true;
      messageDonnees = `${tr(config.langue, "Échec de la suppression", "Deletion failed")} : ${e}`;
      if (persistenceStatus().sealed) { recoveryRequired = true; confirmationSuppression = false; }
    } finally {
      suppressionEnCours = false;
    }
  }

  async function fermerApresSuppression() {
    if (closingRecovery) return;
    closingRecovery = true;
    erreurFermeture = "";
    try {
      await api.quitAfterRestore();
    } catch (e) {
      erreurFermeture = `${tr(config.langue, "Ferme l’application manuellement", "Close the app manually")}: ${String(e)}`;
    } finally { closingRecovery = false; }
  }
  async function fermerApresRestauration() {
    if (closingRecovery) return;
    closingRecovery = true;
    erreurFermeture = "";
    try {
      await api.quitAfterRestore();
    } catch (e) {
      erreurFermeture = `${tr(config.langue, "Ferme l’application manuellement", "Close the app manually")}: ${String(e)}`;
    } finally { closingRecovery = false; }
  }

  let motDePasseExport = $state("");
  let motDePasseImport = $state("");

  let nouvelObjectif = $state("");
  let nouvelleUnite = $state<UniteDuree>("minutes");
  let studioKind = $state<"draw" | "reveal">("reveal");
  let drawDraft = $state<AppConfig["animationStyle"] | null>(null);
  const candidateDraw = $derived(drawDraft ?? config.animationStyle);
  let drawFamily = $state(-1);
  let drawQuery = $state("");
  const matchDraw = $derived(compileStudioSearch(drawQuery));
  const visibleDrawFamilies = $derived(ANIMATION_FAMILLES.map((fam, familyIndex) => ({
    ...fam, familyIndex, styles: fam.styles.filter(style => (drawFamily === -1 || drawFamily === familyIndex) && matchDraw(ANIMATION_STYLE_LABELS[style], DRAW_EN[style], style)),
  })).filter(fam => fam.styles.length > 0));
  const visibleDrawIds = $derived(visibleDrawFamilies.flatMap(fam => fam.styles));
  const selectedDrawPosition = $derived(visibleDrawIds.indexOf(candidateDraw));
  function drawLabel(style: AppConfig["animationStyle"]) { return config.langue === "en" ? DRAW_EN[style] : ANIMATION_STYLE_LABELS[style]; }
  function drawFamilyLabel(index: number) { return config.langue === "en" ? DRAW_FAMILY_EN[index] : ANIMATION_FAMILLES[index].titre; }
  let revealDraft = $state<AppConfig["revealEffect"] | null>(null);
  const candidateReveal = $derived(revealDraft ?? config.revealEffect);
  let revealFamily = $state(-1);
  let revealQuery = $state("");
  const matchReveal = $derived(compileStudioSearch(revealQuery));
  const visibleRevealFamilies = $derived(EFFECT_FAMILLES.map((fam, familyIndex) => ({
    ...fam, familyIndex, effets: fam.effets.filter(ef => (revealFamily === -1 || revealFamily === familyIndex) && matchReveal(REVEAL_EFFECT_LABELS[ef], REVEAL_EN[ef], ef)),
  })).filter(fam => fam.effets.length > 0));
  const revealCount = $derived(visibleRevealFamilies.reduce((n, fam) => n + fam.effets.length, 0));
  const visibleRevealIds = $derived(visibleRevealFamilies.flatMap(fam => fam.effets));
  const selectedRevealPosition = $derived(visibleRevealIds.indexOf(candidateReveal));
  let stageExpanded = $state(false);
  let stageLayoutEpoch = 0;
  let stageToggleEl = $state<HTMLButtonElement | null>(null);
  let previewEpoch = 0;
  let previewStopped = $state(false);
  let previewEnCours = $state(false);
  let previewReveal = $state(false);
  let previewErreur = $state(false);
  function signalerErreurApercu() { if (!disposed && categorie === "tirage") previewErreur = true; }
  let previewContainerEl = $state<HTMLDivElement | null>(null);
  let previewCanvasEl = $state<HTMLCanvasElement | null>(null);
  const currentFxProfile = $derived(normalizeFxProfile(config.fxPerformanceProfile));
  const currentFxBudget = $derived(fxBudget(currentFxProfile));
  const fxProfileLabels = { classic: ["Classic 1.0.8", "Classic 1.0.8"], eco: ["Éco", "Eco"], balanced: ["Équilibré", "Balanced"], premium: ["Premium", "Premium"], ultra: ["Ultra", "Ultra"] } as const;

  function resetPreviewFeedback() {
    previewErreur = false;
    previewStopped = false;
  }
  function chooseStudioKind(next: "draw" | "reveal") {
    if (disposed || categorie !== "tirage" || previewEnCours || studioKind === next) return;
    studioKind = next;
    resetPreviewFeedback();
  }
  function discardStudioDraft() {
    if (disposed || categorie !== "tirage" || previewEnCours) return;
    if (studioKind === "draw") drawDraft = null;
    else revealDraft = null;
    resetPreviewFeedback();
  }
  function stopPreview() {
    ++previewEpoch;
    if (previewContainerEl) clearAnimationNodes(previewContainerEl);
    if (previewCanvasEl) stopParticles(previewCanvasEl);
    previewStopped = previewEnCours;
    previewEnCours = false;
    previewReveal = false;
    previewErreur = false;
  }
  async function toggleStage() {
    if (disposed || categorie !== "tirage") return;
    const epoch = ++stageLayoutEpoch;
    // Never resize a live renderer: keep the existing canvas, stop first.
    if (previewEnCours) stopPreview();
    stageExpanded = !stageExpanded;
    await tick();
    if (disposed || categorie !== "tirage" || epoch !== stageLayoutEpoch) return;
    stageToggleEl?.scrollIntoView({ block: "nearest", behavior: "instant" });
    stageToggleEl?.focus({ preventScroll: true });
  }
  function browseReveal(direction: -1 | 1) {
    if (previewEnCours || studioKind !== "reveal") return;
    const next = adjacentReveal(visibleRevealIds, candidateReveal, direction);
    if (next !== null) choisirEffet(next);
  }
  function choisirEffet(effet: AppConfig["revealEffect"]) {
    if (previewEnCours) return;
    revealDraft = effet;
    previewErreur = false;
    previewStopped = false;
  }
  function testerDepuisCatalogue() {
    if (!previewContainerEl || previewEnCours) return;
    previewContainerEl.scrollIntoView({ block: "center", behavior: "instant" });
    previewContainerEl.focus({ preventScroll: true });
    void apercuEffetRevelation();
  }
  function appliquerEffet() {
    if (previewEnCours || candidateReveal === config.revealEffect || saveStatus === "saving") return;
    onConfigChange({ ...config, revealEffect: candidateReveal });
  }
  const NOMS_DEMO = ["Hadès", "Celeste", "Baldur's Gate 3", "Disco Elysium", "Outer Wilds", "Slay the Spire"];

  async function apercuAnimationTirage() {
    if (!previewContainerEl || previewEnCours) return;
    const epoch = ++previewEpoch;
    previewStopped = false;
    previewErreur = false;
    previewReveal = false;
    previewEnCours = true;
    clearAnimationNodes(previewContainerEl);
    const gagnant = NOMS_DEMO[Math.floor(Math.random() * NOMS_DEMO.length)];
    const echantillon = NOMS_DEMO.filter((n) => n !== gagnant);
    const container = previewContainerEl;
    try { if (!prefersReducedMotion()) await drawAnimations[candidateDraw]({
      container,
      duration: config.animationDurationMs,
      winner: gagnant,
      sample: echantillon,
    }); } catch { if (epoch === previewEpoch) signalerErreurApercu(); } finally { if (epoch === previewEpoch) { clearAnimationNodes(container); previewReveal = false; previewEnCours = false; } }
  }

  function basculerOnglet(id: OngletMasquable) {
    const masque = config.ongletsMasques.includes(id);
    onConfigChange({
      ...config,
      ongletsMasques: masque ? config.ongletsMasques.filter((x) => x !== id) : [...config.ongletsMasques, id],
    });
  }

  function choisirAnimation(style: AppConfig["animationStyle"]) {
    if (previewEnCours) return;
    drawDraft = style;
    previewErreur = false;
    previewStopped = false;
  }
  function browseDraw(direction: -1 | 1) {
    if (previewEnCours || studioKind !== "draw") return;
    const next = adjacentReveal(visibleDrawIds, candidateDraw, direction);
    if (next !== null) choisirAnimation(next);
  }
  function testerTirageDepuisCatalogue() {
    if (!previewContainerEl || previewEnCours) return;
    previewContainerEl.scrollIntoView({ block: "center", behavior: "instant" });
    previewContainerEl.focus({ preventScroll: true });
    void apercuAnimationTirage();
  }
  function appliquerAnimation() {
    if (previewEnCours || candidateDraw === config.animationStyle || saveStatus === "saving") return;
    onConfigChange({ ...config, animationStyle: candidateDraw });
  }

  async function apercuEffetRevelation() {
    if (!previewCanvasEl || previewEnCours) return;
    const epoch = ++previewEpoch;
    const effet = candidateReveal;
    previewStopped = false;
    previewErreur = false;
    previewReveal = true;
    previewEnCours = true;
    // Same finite engine, same configured duration; never writes a preference.
    try { await revealEffects[effet](previewCanvasEl, config.revealDurationMs); }
    catch { if (epoch === previewEpoch) signalerErreurApercu(); }
    finally { if (epoch === previewEpoch) { previewReveal = false; previewEnCours = false; } }
  }

  function ajouterObjectif() {
    const n = Number(nouvelObjectif);
    if (!n || n <= 0) return;
    const existeDeja = config.objectifsDisponibles.some((o) => o.valeur === n && o.unite === nouvelleUnite);
    if (existeDeja) return;
    const nouveau: ObjectifSession = { valeur: n, unite: nouvelleUnite };
    onConfigChange({
      ...config,
      objectifsDisponibles: [...config.objectifsDisponibles, nouveau].sort(
        (a, b) => objectifEnMinutes(a) - objectifEnMinutes(b)
      ),
    });
    nouvelObjectif = "";
  }
  function retirerObjectif(o: ObjectifSession) {
    onConfigChange({
      ...config,
      objectifsDisponibles: config.objectifsDisponibles.filter((x) => !(x.valeur === o.valeur && x.unite === o.unite)),
    });
  }

  function ajouterLeStatut() {
    const label = nouveauStatutLabel.trim();
    if (!label) return;
    onConfigChange({ ...config, statuts: ajouterStatut(config.statuts, label, nouveauStatutCouleur) });
    nouveauStatutLabel = "";
  }

  async function exporterSauvegarde() {
    if (disposed || categorie !== "donnees" || recoveryRequired || restaurationTerminee || suppressionTerminee || confirmationSuppression) return;
    if (backupCheckBusy || diagnosticEnCours || sauvegardeEnCours || restaurationEnCours || suppressionEnCours) return;
    const epoch = dataRequestEpoch;
    messageDonnees = null;
    dataMessageKind = "backup"; dataMessageError = false;
    sauvegardeEnCours = true;
    const password = motDePasseExport;
    try {
      const stamp = new Date().toISOString().replace(/[:.]/g, "-");
      const dest = await save({
        defaultPath: `GameDraw-sauvegarde-${stamp}.zip`,
        filters: [{ name: "Archive GameDraw", extensions: ["zip"] }],
      });
      if (!dest || disposed || epoch !== dataRequestEpoch) return;
      await api.exportBackup(dest, password);
      messageDonnees = password.trim()
        ? tr(config.langue, "Sauvegarde chiffrée créée avec succès — garde bien le mot de passe, il ne peut pas être récupéré.", "Encrypted backup created successfully — keep the password safe, it cannot be recovered.")
        : tr(config.langue, "Sauvegarde créée avec succès.", "Backup created successfully.");
    } catch (e) {
      dataMessageError = true;
      messageDonnees = `${tr(config.langue, "Erreur de sauvegarde", "Backup error")} : ${String(e)}`;
    } finally {
      sauvegardeEnCours = false;
    }
  }

  async function verifierSauvegarde() {
    if (disposed || categorie !== "donnees" || recoveryRequired || restaurationTerminee || suppressionTerminee || confirmationSuppression) return;
    if (backupCheckBusy || diagnosticEnCours || sauvegardeEnCours || restaurationEnCours || suppressionEnCours) return;
    const epoch = dataRequestEpoch;
    const password = motDePasseImport;
    backupCheckBusy = true; backupCheck = null; backupCheckError = false;
    try {
      const source = await open({ multiple: false, filters: [{ name: "Archive GameDraw", extensions: ["zip"] }] });
      if (!source || Array.isArray(source) || disposed || epoch !== dataRequestEpoch) return;
      const report = validateBackupInspection(await api.inspectBackup(source, password));
      if (!disposed && epoch === dataRequestEpoch) backupCheck = report;
    } catch { if (!disposed && epoch === dataRequestEpoch) backupCheckError = true; }
    finally { backupCheckBusy = false; }
  }

  async function restaurerSauvegarde() {
    if (disposed || categorie !== "donnees" || recoveryRequired || restaurationTerminee || suppressionTerminee || confirmationSuppression) return;
    if (backupCheckBusy || diagnosticEnCours || sauvegardeEnCours || restaurationEnCours || suppressionEnCours) return;
    diagnostic = null;
    backupCheck = null; backupCheckError = false;
    const epoch = dataRequestEpoch;
    messageDonnees = null;
    dataMessageKind = "restore"; dataMessageError = false;
    restaurationEnCours = true;
    const password = motDePasseImport;
    try {
      const source = await open({ multiple: false, filters: [{ name: "Archive GameDraw", extensions: ["zip"] }] });
      if (!source || Array.isArray(source) || disposed || epoch !== dataRequestEpoch) return;
      const filename = source.split(/[\\/]/).pop() || source;
      const confirme = await confirmer(
        tr(config.langue, "Archive sélectionnée : ", "Selected archive: ") + filename + "\n\n" +
        tr(config.langue, "Restaurer ce ZIP va REMPLACER les données actuelles après contrôle de l’archive. Ce choix est indépendant du diagnostic précédent. Une copie de récupération sera conservée. Ferme puis relance GameDraw après succès. Continuer ?", "Restoring this ZIP will REPLACE current data after archive checks. This choice is independent of the previous diagnostic. A recovery copy will be kept. Close and reopen GameDraw after success. Continue?")
      );
      if (!confirme || disposed || epoch !== dataRequestEpoch) return;
      restaurationCommit = true;
      const recoveryInfo = await api.importBackup(source, password);
      messageDonnees = tr(config.langue, "Sauvegarde restaurée et vérifiée — ferme et relance GameDraw. ", "Backup restored and validated — close and restart GameDraw. ") + recoveryInfo;
      restaurationTerminee = true;
    } catch (e) {
      dataMessageError = true;
      messageDonnees = `${tr(config.langue, "Erreur de restauration", "Restore error")} : ${String(e)}`;
      if (restaurationCommit && persistenceStatus().sealed) { recoveryRequired = true; messageDonnees += " " + tr(config.langue, "Écritures bloquées par précaution. Ferme GameDraw et relance-le ; conserve les dossiers de récupération.", "Writes blocked as a precaution. Close and restart GameDraw; keep recovery folders."); }
    } finally {
      restaurationEnCours = false; restaurationCommit = false;
    }
  }
</script>

<section class="options">
  <nav class="sidebar" use:settingsNavMotion aria-label={tr(config.langue, "Catégories des options", "Settings categories")}>
    <div class="sidebar-caption">{tr(config.langue, "Préférences", "Preferences")}</div>
    {#each categories as item (item.id)}
      {#if item.id === "tirage" || item.id === "notifications" || item.id === "donnees"}
        <p class="settings-group-label">{item.id === "tirage" ? tr(config.langue, "Expérience", "Experience") : item.id === "notifications" ? tr(config.langue, "Services", "Services") : tr(config.langue, "Maintenance", "Maintenance")}</p>
      {/if}
      <button type="button" class="item-sidebar" class:active={categorie === item.id} aria-current={categorie === item.id ? "page" : undefined} aria-controls="settings-content" onclick={() => choisirCategorie(item.id)}>
        <span class="settings-nav-edge" aria-hidden="true"><span data-settings-sheen></span></span>
        <span class="settings-nav-icon gd-emblem" aria-hidden="true"><item.icon size={16} strokeWidth={2}/></span>
        <span class="settings-nav-label">{tr(config.langue, item.fr, item.en)}</span>
        <svg class="settings-nav-chevron" aria-hidden="true" viewBox="0 0 12 16" fill="none"><path d="m4 4 4 4-4 4" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></svg>
      </button>
    {/each}
  </nav>

  <div class="contenu" id="settings-content" data-settings-category={categorie}>
    <header class="settings-hero">
      {#key categorie}
        <div class="settings-hero-copy" use:categoryHeadingMotion={config.transitionOnglets}>
          <span class="settings-hero-emblem gd-emblem" aria-hidden="true">
            
            <selectedCategory.icon size={24} strokeWidth={1.8}/>
          </span>
          <div class="settings-hero-text"><p class="eyebrow">GameDraw · {tr(config.langue, "Options", "Settings")}</p><h2>{tr(config.langue, selectedCategory.fr, selectedCategory.en)}</h2><p>{tr(config.langue, selectedCategory.descFr, selectedCategory.descEn)}</p></div>
        </div>
      {/key}
      <div class="settings-save-status" data-state={saveStatus} class:save-error={saveStatus === "error"} aria-busy={saveStatus === "saving"}>
        <span class="settings-save-icon gd-emblem" aria-hidden="true" use:saveConfirmationMotion={saveStatus}>{#if saveStatus === "error"}<ShieldAlert size={16}/>{:else if saveStatus === "saving"}<Loader2 size={16}/>{:else if saveStatus === "saved"}<CheckCircle2 size={16}/>{:else}<Database size={16}/>{/if}</span>
        <span role="status">{#if saveStatus === "error"}{tr(config.langue, "Enregistrement non confirmé", "Save not confirmed")}{:else if saveStatus === "saving"}{tr(config.langue, "Enregistrement…", "Saving…")}{:else if saveStatus === "saved"}{tr(config.langue, "Réglages enregistrés", "Settings saved")}{:else}{tr(config.langue, "Configuration locale", "Local configuration")}{/if}</span>
        {#if saveStatus === "error"}<button type="button" class="settings-save-retry" onclick={retryConfigSave}>{tr(config.langue, "Réenregistrer", "Save again")}</button>{/if}
      </div>
    </header>
    {#if categorie === "tirage"}
      <div class="carte-reglage" data-settings-wide>
        <h3 class="settings-section-title">{tr(config.langue,"Mode de tirage","Draw mode")}</h3>
        <MotionDropdown id="default-draw-mode" label={tr(config.langue,"Mode de tirage","Draw mode")} value={config.drawDefaultManualStop === true ? "manual" : "auto"}
          items={[{value:"auto",label:tr(config.langue,"Automatique (par défaut)","Automatic (default)")},{value:"manual",label:tr(config.langue,"Manuel — arrêter soi-même","Manual — stop yourself")}]} onChange={v => onConfigChange({ ...config, drawDefaultManualStop: v === "manual" })}/>
        <p class="aide">{tr(config.langue,"Ce choix s’applique directement au prochain tirage.","This choice applies to the next draw.")}</p>
      </div>
      <details class="carte-reglage advanced-draw" data-settings-wide bind:open={advancedDrawOpen} ontoggle={(e) => {if (!e.currentTarget.open) {stopPreview(); stageExpanded = false; stageLayoutEpoch++;}}}>
        <summary>{tr(config.langue,"Options avancées","Advanced settings")} · {tr(config.langue,"Performances et studio","Performance and studio")}</summary>
      {#if advancedDrawOpen}
      <div class="carte-reglage" data-settings-wide>
        <h3 class="settings-section-title">{tr(config.langue, "Performances graphiques", "Graphics performance")}</h3>
        <div class="fx-budget-panel">
          <label for="fx-profile" class="eyebrow">{tr(config.langue, "Profil de performance FX", "FX performance profile")}</label>
          <select id="fx-profile" value={currentFxProfile} disabled={previewEnCours} onchange={(e) => onConfigChange({ ...config, fxPerformanceProfile: normalizeFxProfile(e.currentTarget.value) })}>
            {#each FX_PROFILES as profile (profile)}
              <option value={profile}>{tr(config.langue, fxProfileLabels[profile][0], fxProfileLabels[profile][1])}</option>
            {/each}
          </select>
          <div class="fx-budget-metrics">
            <span>{currentFxBudget.fps} FPS max.</span><span>{currentFxBudget.maxPixels.toLocaleString(config.langue)} px max.</span><span>DPR ≤ {currentFxBudget.maxDpr}</span>
          </div>
          <p class="aide">{tr(config.langue, "Classic conserve le rendu historique. Éco et Équilibré réduisent la résolution et la cadence de rendu, avec une horloge de simulation commune. Les autres profils optimisent la résolution ou arrêtent les FX hors écran. Aucun changement du chrono de session.", "Classic preserves the original rendering. Eco and Balanced reduce resolution and render cadence, with a shared simulation clock. Other profiles optimize resolution or stop offscreen FX. Session timing is unchanged.")}</p>
        </div>
        <PerformanceMonitor langue={config.langue} profile={currentFxProfile} />
      </div>
      <div class="carte-reglage" data-settings-wide>
        <h3 class="settings-section-title">{tr(config.langue, "Studio de tirage et révélation", "Draw and reveal studio")}</h3>
        <div class="motion-studio motion-studio-workbench" class:stage-expanded={stageExpanded}>
        <div class="motion-choices" hidden={stageExpanded}>
        <a class="motion-preview-link" href="#gd-motion-preview">{tr(config.langue, "Voir la scène d’aperçu", "Go to preview stage")}</a>
        <div class="studio-kind-switch" role="group" aria-label={tr(config.langue,"Type d’animation","Animation type")}>
          <button type="button" class:active={studioKind === "draw"} aria-pressed={studioKind === "draw"} disabled={previewEnCours} onclick={() => chooseStudioKind("draw")}><Dices size={16}/>{tr(config.langue,"Tirage","Draw")}</button>
          <button type="button" class:active={studioKind === "reveal"} aria-pressed={studioKind === "reveal"} disabled={previewEnCours} onclick={() => chooseStudioKind("reveal")}><Eye size={16}/>{tr(config.langue,"Révélation","Reveal")}</button>
        </div>
        {#if studioKind === "draw"}
        <div class="motion-section-head"><p class="eyebrow">{tr(config.langue, "Style d’animation", "Draw animation style")}</p><span class="motion-current">{visibleDrawIds.length}/20</span></div>
        <p class="aide">{tr(config.langue, "Choisis, teste puis applique le style souhaité.", "Choose, test, then apply your preferred style.")}</p>
        <div class="reveal-filters">
          <label for="gd-draw-family">{tr(config.langue,"Famille","Family")}</label>
          <select id="gd-draw-family" value={drawFamily} disabled={previewEnCours} onchange={(e) => drawFamily = Number(e.currentTarget.value)}>
            <option value={-1}>{tr(config.langue,"Toutes les familles","All families")}</option>
            {#each ANIMATION_FAMILLES as fam, familyIndex}<option value={familyIndex}>{drawFamilyLabel(familyIndex)} · {fam.styles.length}</option>{/each}
          </select>
          <label for="gd-draw-search">{tr(config.langue,"Rechercher un style","Find a style")}</label>
          <div class="reveal-search-row"><input id="gd-draw-search" type="search" bind:value={drawQuery} disabled={previewEnCours} placeholder={tr(config.langue,"Roulette, cartes, néon…","Roulette, cards, neon…")}/><button type="button" class="reveal-reset" disabled={previewEnCours || (!drawQuery && drawFamily === -1)} onclick={() => { drawQuery = ""; drawFamily = -1; }} aria-label={tr(config.langue,"Réinitialiser les filtres","Reset filters")}><X size={17}/></button></div>
          <button type="button" class="btn-apercu secondaire" disabled={previewEnCours} onclick={testerTirageDepuisCatalogue}><Play size={15}/>{tr(config.langue,"Tester la sélection","Test selection")} · {drawLabel(candidateDraw)}</button>
        </div>
        <div class="motion-family-grid" data-motion-kind="draw">
        {#each visibleDrawFamilies as fam (fam.familyIndex)}
          <div class="famille motion-family" data-draw-family={fam.familyIndex}>
            <p class="titre-famille"><span>{drawFamilyLabel(fam.familyIndex)}</span><span class="motion-family-count">{fam.styles.length}</span></p>
            <div class="galerie motion-gallery">
              {#each fam.styles as s (s)}
                <button
                  class="vignette"
                  class:active={candidateDraw === s} aria-pressed={candidateDraw === s}
                  disabled={previewEnCours}
                  onclick={() => choisirAnimation(s)}
                >
                  <svg class="effect-glyph" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d={DRAW_GLYPHS[s]}/></svg><span class="motion-choice-label">{drawLabel(s)}{#if config.animationStyle === s}<small class="reveal-saved-tag">{studioSaveLabel(saveStatus, config.langue)}</small>{/if}</span><svg class="motion-choice-check" viewBox="0 0 16 16" width="16" height="16" fill="none" aria-hidden="true"><path d="m3 8 3 3 7-7" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>
                </button>
              {/each}
            </div>
          </div>
        {:else}
          <p class="reveal-empty" role="status">{tr(config.langue,"Aucun style trouvé. Modifie les filtres.","No styles found. Change the filters.")}</p>
        {/each}
        </div>

        {:else}
        <div class="motion-section-head"><p class="eyebrow">{tr(config.langue, "Effet de révélation", "Reveal effect")}</p><span class="motion-current">{revealCount}/45</span></div>
        <p class="aide">{tr(config.langue, "Choisis un effet, teste-le puis applique-le si tu le souhaites.", "Choose an effect, test it, then apply it if you like.")}</p>
        <div class="reveal-filters">
          <label for="gd-reveal-family">{tr(config.langue,"Famille","Family")}</label>
          <select id="gd-reveal-family" value={revealFamily} disabled={previewEnCours} onchange={(e) => revealFamily = Number(e.currentTarget.value)}>
            <option value={-1}>{tr(config.langue,"Toutes les familles","All families")}</option>
            {#each EFFECT_FAMILLES as fam, familyIndex}<option value={familyIndex}>{familyLabel(familyIndex)} · {fam.effets.length}</option>{/each}
          </select>
          <label for="gd-reveal-search">{tr(config.langue,"Rechercher un effet","Find an effect")}</label>
          <div class="reveal-search-row"><input id="gd-reveal-search" type="search" bind:value={revealQuery} disabled={previewEnCours} placeholder={tr(config.langue,"Neige, laser, prisme…","Snow, laser, prism…")}/><button type="button" class="reveal-reset" disabled={previewEnCours || (!revealQuery && revealFamily === -1)} onclick={() => { revealQuery = ""; revealFamily = -1; }} aria-label={tr(config.langue,"Réinitialiser les filtres","Reset filters")}><X size={17}/></button></div>
          <button type="button" class="btn-apercu secondaire" disabled={previewEnCours} onclick={testerDepuisCatalogue}><Play size={15}/>{tr(config.langue,"Tester la sélection","Test selection")} · {revealLabel(candidateReveal)}</button>
        </div>
        <div class="motion-family-grid" data-motion-kind="reveal">
        {#each visibleRevealFamilies as fam (fam.familyIndex)}
          {@const familyIndex = fam.familyIndex}
          <div class="famille motion-family" data-fx-family={familyIndex}>
            <p class="titre-famille"><span>{familyLabel(familyIndex)}</span><span class="motion-family-count">{fam.effets.length}</span></p>
            <div class="galerie motion-gallery">
              {#each fam.effets as ef (ef)}
                <button
                  class="vignette"
                  class:active={candidateReveal === ef} aria-pressed={candidateReveal === ef}
                  disabled={previewEnCours}
                  onclick={() => choisirEffet(ef)}
                >
                  <svg class="effect-glyph" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d={REVEAL_GLYPHS[ef]}/></svg><span class="motion-choice-label">{revealLabel(ef)}{#if config.revealEffect === ef}<small class="reveal-saved-tag">{studioSaveLabel(saveStatus, config.langue)}</small>{/if}</span><svg class="motion-choice-check" viewBox="0 0 16 16" width="16" height="16" fill="none" aria-hidden="true"><path d="m3 8 3 3 7-7" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>
                </button>
              {/each}
            </div>
          </div>
        {:else}
          <p class="reveal-empty" role="status">{tr(config.langue,"Aucun effet trouvé. Modifie la recherche ou la famille.","No effects found. Change the search or family.")}</p>
        {/each}
        </div>
        {/if}
        </div>
        <div class="zone-apercu" id="gd-motion-preview">
          <div class="preview-head">
            <div class="preview-heading"><span class="motion-emblem gd-emblem" aria-hidden="true"><Dices size={19} strokeWidth={2}/></span><span>{tr(config.langue, "Scène de test", "Test stage")}</span></div>
            <div class="preview-head-actions"><span class="preview-status" class:running={previewEnCours} role="status" class:preview-failed={previewErreur && !previewEnCours}>{previewEnCours ? tr(config.langue, "En cours", "Playing") : previewErreur ? tr(config.langue, "Indisponible", "Unavailable") : previewStopped ? tr(config.langue, "Arrêté", "Stopped") : tr(config.langue, "Prêt", "Ready")}</span>
            <button type="button" class="stage-size-button" bind:this={stageToggleEl} aria-expanded={stageExpanded} onclick={toggleStage}>
              {#if stageExpanded}<svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 10h6V4m10 10h-6v6M10 10 4 4m10 10 6 6"/></svg>{tr(config.langue,"Réduire","Compact")}{:else}<svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14 4h6v6M4 14v6h6M20 4l-7 7M4 20l7-7"/></svg>{tr(config.langue,"Grand format","Expand stage")}{/if}
            </button></div>
          </div>
          <div class="motion-preview-selection"><span>{tr(config.langue, "Tirage", "Draw")} <strong>{drawLabel(candidateDraw)}</strong></span><span>{tr(config.langue, "Révélation", "Reveal")} <strong>{revealLabel(candidateReveal)}</strong></span></div>
          <div class="reveal-context"><span>{#if studioKind === "reveal"}{fxProfileLabels[currentFxProfile][config.langue === "en" ? 1 : 0]} · {currentFxBudget.fps} FPS max. (Canvas){:else}{tr(config.langue,"Animation DOM · cadence navigateur","DOM animation · browser cadence")}{/if}</span><span>{#if studioKind === "reveal" && candidateReveal === "neige"}{tr(config.langue,"Durée cible Neige","Snow target duration")} · {(snowDurationMs(config.revealDurationMs) / 1000).toLocaleString(config.langue)} s{:else if studioKind === "reveal" && (candidateReveal === "sakura" || candidateReveal === "automne")}{tr(config.langue,"Durée cible","Target duration")} · {(natureDurationMs(config.revealDurationMs) / 1000).toLocaleString(config.langue)} s{:else}{tr(config.langue,"Durée réglée","Configured duration")} · {((studioKind === "reveal" ? config.revealDurationMs : config.animationDurationMs) / 1000).toLocaleString(config.langue)} s{/if}</span></div>
          {#if studioKind === "draw" && config.drawDefaultManualStop === true}<p class="reveal-draft-note">{tr(config.langue, "Le mode manuel utilise sa roulette continue. Ce style et sa durée s’appliquent en mode automatique.", "Manual mode uses its continuous wheel. This style and duration apply in automatic mode.")}</p>{/if}
          {#if studioKind === "draw" && candidateDraw !== config.animationStyle}<div class="reveal-draft-note">{tr(config.langue,"Actuellement actif :","Currently active:")} <strong>{drawLabel(config.animationStyle)}</strong><button type="button" class="reveal-discard" disabled={previewEnCours} onclick={discardStudioDraft}>{tr(config.langue,"Revenir à ce style","Use current style")}</button></div>{/if}
          {#if studioKind === "reveal" && candidateReveal !== config.revealEffect}<div class="reveal-draft-note">{tr(config.langue,"Actuellement actif :","Currently active:")} <strong>{revealLabel(config.revealEffect)}</strong><button type="button" class="reveal-discard" disabled={previewEnCours} onclick={discardStudioDraft}>{tr(config.langue,"Revenir à cet effet","Use current effect")}</button></div>{/if}
          {#if studioKind === "draw"}
            <div class="stage-browser" role="group" aria-label={tr(config.langue,"Parcourir les styles filtrés","Browse filtered styles")}>
              <button type="button" class="stage-nav-button" disabled={previewEnCours || visibleDrawIds.length === 0 || (visibleDrawIds.length === 1 && selectedDrawPosition === 0)} onclick={() => browseDraw(-1)} aria-label={tr(config.langue,"Style précédent","Previous style")}><ChevronLeft size={20}/></button>
              <div class="stage-browser-copy"><strong>{drawLabel(candidateDraw)}</strong><span>{selectedDrawPosition >= 0 ? `${selectedDrawPosition + 1} / ${visibleDrawIds.length}` : tr(config.langue,"Hors filtre actuel","Outside current filter")}</span></div>
              <button type="button" class="stage-nav-button" disabled={previewEnCours || visibleDrawIds.length === 0 || (visibleDrawIds.length === 1 && selectedDrawPosition === 0)} onclick={() => browseDraw(1)} aria-label={tr(config.langue,"Style suivant","Next style")}><ChevronRight size={20}/></button>
            </div>
          {:else}
            <div class="stage-browser" role="group" aria-label={tr(config.langue,"Parcourir les effets filtrés","Browse filtered effects")}>
              <button type="button" class="stage-nav-button" disabled={previewEnCours || visibleRevealIds.length === 0 || (visibleRevealIds.length === 1 && selectedRevealPosition === 0)} onclick={() => browseReveal(-1)} aria-label={tr(config.langue,"Effet précédent","Previous effect")}><ChevronLeft size={20}/></button>
              <div class="stage-browser-copy"><strong>{revealLabel(candidateReveal)}</strong><span>{selectedRevealPosition >= 0 ? `${selectedRevealPosition + 1} / ${visibleRevealIds.length}` : tr(config.langue,"Hors filtre actuel","Outside current filter")}</span></div>
              <button type="button" class="stage-nav-button" disabled={previewEnCours || visibleRevealIds.length === 0 || (visibleRevealIds.length === 1 && selectedRevealPosition === 0)} onclick={() => browseReveal(1)} aria-label={tr(config.langue,"Effet suivant","Next effect")}><ChevronRight size={20}/></button>
            </div>
          {/if}
          <div class="scene-apercu" bind:this={previewContainerEl} tabindex="-1" role="group" aria-label={tr(config.langue,"Scène de démonstration","Demo stage")}>
            {#if !previewEnCours}
              <div class="preview-idle" aria-hidden="true">{#if studioKind === "reveal"}<svg class="stage-glyph" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="round"><path d={REVEAL_GLYPHS[candidateReveal]}/></svg>{:else}<svg class="stage-glyph" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="round"><path d={DRAW_GLYPHS[candidateDraw]}/></svg>{/if}<strong>{studioKind === "reveal" ? revealLabel(candidateReveal) : drawLabel(candidateDraw)}</strong><span>{tr(config.langue, "Aperçu de démonstration · aucun tirage réel", "Demo preview · no real draw")}</span></div>
            {:else if previewReveal}
              <div class="preview-result-sample" aria-hidden="true"><CheckCircle2 size={26} strokeWidth={1.7}/><span>{tr(config.langue, "Résultat du tirage", "Draw result")}</span><strong>North Star</strong></div>
            {/if}
            <canvas class="canvas-apercu" aria-hidden="true" bind:this={previewCanvasEl} width="1" height="1" data-gd-fx-profile={currentFxProfile}></canvas>
          </div>
          <p class="reveal-motion-note">{tr(config.langue,"Animations décoratives désactivées par les préférences système.","Decorative animations disabled by system preferences.")}</p>
          {#if previewErreur}<p class="aide motion-preview-error">{tr(config.langue, "Aperçu indisponible. Réessaie.", "Preview unavailable. Try again.")}</p>{/if}
          <div class="boutons-apercu">
            {#if studioKind === "draw"}
            <button class="btn-apercu" onclick={apercuAnimationTirage} disabled={previewEnCours}>
              <Play size={15} strokeWidth={2.2} />
              {tr(config.langue, "Tester le tirage", "Test draw")}
            </button>
            {:else}
            <button class="btn-apercu" onclick={apercuEffetRevelation} disabled={previewEnCours}>
              <Play size={15} strokeWidth={2.2} />
              {tr(config.langue, "Tester la révélation", "Test reveal")}
            </button>
            {/if}
            <button type="button" class="btn-apercu secondaire" disabled={!previewEnCours} onclick={stopPreview}><X size={16}/>{tr(config.langue,"Arrêter le test","Stop test")}</button>
            {#if studioKind === "draw"}<button type="button" class="btn-apercu secondaire reveal-apply" disabled={previewEnCours || candidateDraw === config.animationStyle || saveStatus === "saving"} onclick={appliquerAnimation}><CheckCircle2 size={16}/>{candidateDraw === config.animationStyle ? studioSaveLabel(saveStatus, config.langue) : tr(config.langue,"Appliquer ce style","Apply style")}</button>{:else}<button type="button" class="btn-apercu secondaire reveal-apply" disabled={previewEnCours || candidateReveal === config.revealEffect || saveStatus === "saving"} onclick={appliquerEffet}><CheckCircle2 size={16}/>{candidateReveal === config.revealEffect ? studioSaveLabel(saveStatus, config.langue) : tr(config.langue,"Appliquer cet effet","Apply effect")}</button>{/if}
          </div>
          <div class="studio-persist" data-state={saveStatus} aria-busy={saveStatus === "saving"}>
            <span class="studio-persist-icon" aria-hidden="true">{#if saveStatus === "saved"}<CheckCircle2 size={18}/>{:else if saveStatus === "error"}<ShieldAlert size={18}/>{:else}<Database size={18}/>{/if}</span>
            <span class="studio-persist-copy">{#if saveStatus === "saving"}{tr(config.langue,"Enregistrement des réglages…","Saving settings…")}{:else if saveStatus === "saved"}{tr(config.langue,"Réglages enregistrés","Settings saved")}{:else if saveStatus === "error"}{tr(config.langue,"Configuration active, sauvegarde non confirmée","Active configuration, save not confirmed")}{:else}{tr(config.langue,"Tester ne modifie pas les réglages","Testing does not change settings")}{/if}</span>
            {#if saveStatus === "error"}<button type="button" class="settings-save-retry" onclick={retryConfigSave}>{tr(config.langue,"Réessayer","Retry")}</button>{/if}
          </div>
        </div>
        </div>
      </div>

      {/if}
      </details>
      <div class="carte-reglage">
        <h3 class="settings-section-title">{tr(config.langue, "Règles de tirage", "Draw rules")}</h3>
        <div class="ligne-toggle">
          <span>{tr(config.langue, "Éviter les répétitions (pool anti-répétition)", "Avoid repeats (anti-repeat pool)")}</span>
          <button type="button" class="toggle gd-switch" role="switch" aria-checked={config.eviterRepetitions} class:actif={config.eviterRepetitions} onclick={() => onConfigChange({ ...config, eviterRepetitions: !config.eviterRepetitions })} aria-label={tr(config.langue, "Éviter les répétitions", "Avoid repetitions")}>
            <span class="pastille"></span>
          </button>
        </div>
        <div class="ligne-toggle">
          <span>{tr(config.langue, "Avertir avant un nouveau tirage si une session est active", "Warn before a new draw while a session is active")}</span>
          <button type="button" class="toggle gd-switch" role="switch" aria-checked={config.avertirAvantNouveauTirage} class:actif={config.avertirAvantNouveauTirage} onclick={() => onConfigChange({ ...config, avertirAvantNouveauTirage: !config.avertirAvantNouveauTirage })} aria-label={tr(config.langue, "Avertir avant un nouveau tirage", "Warn before a new draw")}>
            <span class="pastille"></span>
          </button>
        </div>
      </div>

      <div class="carte-reglage">
        <p class="eyebrow">{tr(config.langue, "Sons", "Sounds")}</p>
        <p class="aide">
          {tr(config.langue, "Sons courts synthétisés par l’application (aucun fichier audio) : tirage, révélation, succès et fin de session.", "Short synthesized sounds (no audio files): draw, reveal, achievement and session end.")}
        </p>
        <div class="ligne-toggle">
          <span>{tr(config.langue, "Activer les sons", "Enable sounds")}</span>
          <button type="button" class="toggle gd-switch" role="switch" aria-checked={config.sonsActifs} class:actif={config.sonsActifs} onclick={() => onConfigChange({ ...config, sonsActifs: !config.sonsActifs })} aria-label={tr(config.langue, "Activer les sons", "Enable sounds")}>
            <span class="pastille"></span>
          </button>
        </div>
        {#if config.sonsActifs}
          <p class="eyebrow">Volume ({Math.round(config.volumeSons * 100)}%)</p>
          <input
            type="range" class="gd-range" aria-label={tr(config.langue, "Volume des sons", "Sound volume")}
            min="0"
            max="1"
            step="0.05"
            value={config.volumeSons}
            style={`--gd-range-fill:${Math.max(0, Math.min(1, config.volumeSons)) * 100}%`}
            oninput={(e) => onConfigChange({ ...config, volumeSons: Number(e.currentTarget.value) })}
          />
          <div class="boutons-apercu">
            {#each SON_ORDER as s}
              <button class="btn-apercu secondaire" onclick={() => jouerSon(s, config.volumeSons)}>
                <Play size={13} strokeWidth={2.2} />
                {SON_LABELS[s]}
              </button>
            {/each}
          </div>
        {/if}
      </div>

      <div class="carte-reglage">
        <p class="eyebrow">{tr(config.langue, "Objectif de session par défaut", "Default session goal")}</p>
        <div class="ligne-objectif">
          <input
            type="number"
            min="1"
            value={config.objectifParDefaut.valeur}
            onchange={(e) => onConfigChange({ ...config, objectifParDefaut: { ...config.objectifParDefaut, valeur: Number(e.currentTarget.value) || config.objectifParDefaut.valeur } })}
          />
          <select class="gd-native-select" aria-label={tr(config.langue,"Unité de l’objectif par défaut","Default goal unit")}
            value={config.objectifParDefaut.unite}
            onchange={(e) => onConfigChange({ ...config, objectifParDefaut: { ...config.objectifParDefaut, unite: e.currentTarget.value as UniteDuree } })}
          >
            <option value="minutes">{tr(config.langue, "minutes", "minutes")}</option>
            <option value="heures">{tr(config.langue, "heures", "hours")}</option>
            <option value="jours">{tr(config.langue, "jours", "days")}</option>
          </select>
        </div>

        <p class="eyebrow">{tr(config.langue, "Objectifs proposés", "Suggested goals")}</p>
        <div class="puces-objectifs">
          {#each config.objectifsDisponibles as o}
            <span class="puce-objectif">
              {formaterObjectifLangue(o)}
              <button onclick={() => retirerObjectif(o)} aria-label="Retirer {formaterObjectifLangue(o)}"><X size={11} strokeWidth={2.2} /></button>
            </span>
          {/each}
        </div>
        <div class="ajout-objectif">
          <input type="number" min="1" placeholder={tr(config.langue, "Nouvel objectif", "New goal")} bind:value={nouvelObjectif} onkeydown={(e) => e.key === "Enter" && ajouterObjectif()} />
          <select class="gd-native-select" aria-label={tr(config.langue,"Unité du nouvel objectif","New goal unit")} bind:value={nouvelleUnite}>
            <option value="minutes">{tr(config.langue, "minutes", "minutes")}</option>
            <option value="heures">{tr(config.langue, "heures", "hours")}</option>
            <option value="jours">{tr(config.langue, "jours", "days")}</option>
          </select>
          <button class="btn-ajout" onclick={ajouterObjectif} disabled={!nouvelObjectif}><Plus size={15} strokeWidth={2.2} /></button>
        </div>
      </div>

      <div class="carte-reglage">
        <p class="eyebrow">{config.langue === "en" ? `Saved history (${historique.entrees.length} entr${historique.entrees.length === 1 ? "y" : "ies"})` : `Historique conservé (${historique.entrees.length} entrée${historique.entrees.length > 1 ? "s" : ""})`}</p>
        <input
          type="number"
          min="1"
          value={config.nombreHistorique}
          onchange={(e) => onConfigChange({ ...config, nombreHistorique: Number(e.currentTarget.value) || config.nombreHistorique })}
        />
        <button class="btn-effacer" onclick={onEffacerHistorique}>
          <Trash2 size={15} strokeWidth={2.2} />
          {tr(config.langue, "Effacer l’historique", "Clear history")}
        </button>
      </div>
      <div class="carte-reglage">
        <p class="eyebrow">{tr(config.langue, "Raccourcis clavier", "Keyboard shortcuts")}</p>
        <div class="liste-raccourcis">
          <div class="ligne-raccourci"><kbd>{tr(config.langue, "Espace", "Space")}</kbd><span>{tr(config.langue, "Lancer un tirage", "Start a draw")}</span></div>
          <div class="ligne-raccourci"><kbd>1</kbd>–<kbd>6</kbd><span>{tr(config.langue, "Aller à un onglet", "Go to a tab")}</span></div>
          <div class="ligne-raccourci"><kbd>{tr(config.langue, "Échap", "Esc")}</kbd><span>{tr(config.langue, "Fermer une fiche", "Close game details")}</span></div>
          <div class="ligne-raccourci"><kbd>{tr(config.langue, "Clic droit", "Right click")}</kbd><span>{tr(config.langue, "Menu contextuel", "Context menu")}</span></div>
        </div>
        <p class="aide">{tr(config.langue, "Sans effet pendant une saisie de texte.", "Disabled while typing in a text field.")}</p>
      </div>
    {:else if categorie === "notifications"}
      <NotificationPreferences {config} onConfigChange={saveStudioConfig} {saveStatus} {confirmer} onPreview={onNotificationPreview}/>
    {:else if categorie === "connexion"}
      <div class="surface-workbench connection-workbench">
      <div class="carte-reglage surface-card">
        <div class="surface-heading"><span class="surface-emblem gd-emblem" aria-hidden="true"><CheckCircle2 size={21}/></span><div class="surface-copy"><h3>{tr(config.langue, "Sources de jaquettes", "Cover sources")}</h3><p class="aide">{tr(config.langue, "Activation indépendante", "Independent activation")}</p></div></div>
        <p class="aide">{tr(config.langue, "Désactive une source pour ne plus la voir proposée dans la Fiche du jeu.", "Disable a source to hide it from the game details view.")}</p>
        <div class="ligne-toggle">
          <span>{tr(config.langue,"Steam (sans clé)","Steam (no key)")}</span>
          <button type="button" class="toggle gd-switch" role="switch" aria-checked={config.sourcesCoverActives.steam} class:actif={config.sourcesCoverActives.steam} onclick={() => onConfigChange({ ...config, sourcesCoverActives: { ...config.sourcesCoverActives, steam: !config.sourcesCoverActives.steam } })} aria-label={tr(config.langue, "Activer Steam", "Enable Steam")}>
            <span class="pastille"></span>
          </button>
        </div>
        <div class="ligne-toggle">
          <span>RAWG</span>
          <button type="button" class="toggle gd-switch" role="switch" aria-checked={config.sourcesCoverActives.rawg} class:actif={config.sourcesCoverActives.rawg} onclick={() => onConfigChange({ ...config, sourcesCoverActives: { ...config.sourcesCoverActives, rawg: !config.sourcesCoverActives.rawg } })} aria-label={tr(config.langue, "Activer RAWG", "Enable RAWG")}>
            <span class="pastille"></span>
          </button>
        </div>
        <div class="ligne-toggle">
          <span>SteamGridDB</span>
          <button type="button" class="toggle gd-switch" role="switch" aria-checked={config.sourcesCoverActives.steamgriddb} class:actif={config.sourcesCoverActives.steamgriddb} onclick={() => onConfigChange({ ...config, sourcesCoverActives: { ...config.sourcesCoverActives, steamgriddb: !config.sourcesCoverActives.steamgriddb } })} aria-label={tr(config.langue, "Activer SteamGridDB", "Enable SteamGridDB")}>
            <span class="pastille"></span>
          </button>
        </div>
        <div class="ligne-toggle">
          <span>IGDB</span>
          <button type="button" class="toggle gd-switch" role="switch" aria-checked={config.sourcesCoverActives.igdb} class:actif={config.sourcesCoverActives.igdb} onclick={() => onConfigChange({ ...config, sourcesCoverActives: { ...config.sourcesCoverActives, igdb: !config.sourcesCoverActives.igdb } })} aria-label={tr(config.langue,"Activer IGDB","Enable IGDB")}><span class="pastille"></span></button>
        </div>
        <p class="aide">{tr(config.langue,"IGDB : identifiants de session dans la fiche du jeu, aucun secret enregistré.","IGDB: session credentials in game details, no saved secret.")}</p>
      </div>
      <details class="carte-reglage connection-help connection-credentials" data-settings-wide ontoggle={(event) => { if (!event.currentTarget.open) { rawgKeyVisible = false; steamKeyVisible = false; steamGridKeyVisible = false; } }}>
        <summary>{tr(config.langue,"Connexions avancées et clés API","Advanced connections and API keys")}</summary>
        <p class="aide">{tr(config.langue,"La recherche Steam de jaquettes ne nécessite aucune clé. Ouvre cette section uniquement pour connecter un service ou importer une bibliothèque Steam.","Steam cover searches require no key. Open this section only to connect a service or import a Steam library.")}</p>
        <div class="surface-workbench">
      <div class="carte-reglage surface-card">
        <div class="surface-heading"><span class="surface-emblem gd-emblem" aria-hidden="true"><Search size={21}/></span><div class="surface-copy"><h3>RAWG</h3><p class="aide">{tr(config.langue, "Recherche de jaquettes", "Cover search")}</p></div></div>
        <label class="connection-label" for="gd-rawg-key">{tr(config.langue,"Clé API (facultative)","API key (optional)")}</label>
        <div class="settings-key-row"><input id="gd-rawg-key" type={rawgKeyVisible ? "text" : "password"} autocomplete="off" spellcheck="false" placeholder="RAWG" value={config.rawgApiKey} onchange={(e) => onConfigChange({ ...config, rawgApiKey: e.currentTarget.value })} /><button class="btn-sgdb-action" type="button" aria-label={rawgKeyVisible ? tr(config.langue,"Masquer la clé RAWG","Hide RAWG key") : tr(config.langue,"Afficher la clé RAWG","Show RAWG key")} onclick={() => rawgKeyVisible = !rawgKeyVisible}>{#if rawgKeyVisible}<EyeOff size={15}/>{:else}<Eye size={15}/>{/if}</button></div>
        <p class="aide">{tr(config.langue, "Utilisée dans la Fiche du jeu pour la recherche automatique de jaquette.", "Used in the game details view for automatic cover searches.")}</p>
      </div>
      <div class="carte-reglage surface-card">
        <div class="surface-heading"><span class="surface-emblem gd-emblem" aria-hidden="true"><LibraryBig size={21}/></span><div class="surface-copy"><h3>Steam</h3><p class="aide">{tr(config.langue, "Import de bibliothèque", "Library import")}</p></div></div>
        <label class="connection-label" for="gd-steam-key">{tr(config.langue,"Clé API (pour importer)","API key (for import)")}</label>
        <div class="settings-key-row"><input id="gd-steam-key" type={steamKeyVisible ? "text" : "password"} autocomplete="off" spellcheck="false" placeholder="Steam" value={config.steamApiKey} onchange={(e) => onConfigChange({ ...config, steamApiKey: e.currentTarget.value })} /><button class="btn-sgdb-action" type="button" aria-label={steamKeyVisible ? tr(config.langue,"Masquer la clé Steam","Hide Steam key") : tr(config.langue,"Afficher la clé Steam","Show Steam key")} onclick={() => steamKeyVisible = !steamKeyVisible}>{#if steamKeyVisible}<EyeOff size={15}/>{:else}<Eye size={15}/>{/if}</button></div>
        <label class="connection-label" for="gd-steam-id">SteamID64</label>
        <input id="gd-steam-id" type="text" placeholder="SteamID64" value={config.steamId64} onchange={(e) => onConfigChange({ ...config, steamId64: e.currentTarget.value })} />
        <p class="aide">{tr(config.langue, "Utilisées dans Bibliothèque → Importer → Depuis Steam.", "Used in Library → Import → From Steam.")}</p>
      </div>
      <div class="carte-reglage surface-card">
        <div class="surface-heading"><span class="surface-emblem gd-emblem" aria-hidden="true"><Image size={21}/></span><div class="surface-copy"><h3>SteamGridDB</h3><p class="aide">{tr(config.langue, "Atelier de jaquettes", "Artwork studio")}</p></div></div>
        <label class="connection-label" for="gd-sgdb-key">{tr(config.langue,"Clé API (facultative)","API key (optional)")}</label>
        <div class="settings-key-row">
          <input id="gd-sgdb-key" type={steamGridKeyVisible ? "text" : "password"} placeholder={tr(config.langue,"Coller uniquement la clé personnelle", "Paste your personal key only")} bind:value={steamGridDraft} oninput={invaliderTestSteamGridDB} onchange={() => { onConfigChange({ ...config, steamgriddbApiKey: steamGridDraft.trim() }); }} autocomplete="off" spellcheck="false" />
          <button class="btn-sgdb-action" type="button" onclick={() => (steamGridKeyVisible = !steamGridKeyVisible)} aria-label={steamGridKeyVisible ? tr(config.langue,"Masquer la clé", "Hide key") : tr(config.langue,"Afficher la clé", "Show key")}>
            {#if steamGridKeyVisible}<EyeOff size={15}/>{:else}<Eye size={15}/>{/if}
          </button>
        </div>
        <button class="btn-sgdb-action" onclick={testerSteamGridDB} disabled={steamGridTesting || !steamGridDraft.trim()}>
          {#if steamGridTesting}<Loader2 size={15}/>{:else}<Link2 size={15}/>{/if}
          {tr(config.langue, "Tester la connexion SteamGridDB", "Test SteamGridDB connection")}
        </button>
        {#if steamGridTestMessage}<p class="aide" role="status" style:color={steamGridTestOk ? "var(--success)" : "var(--danger)"}>{steamGridTestMessage}</p>{/if}
        <details class="connection-help"><summary>{tr(config.langue,"Comment ça fonctionne ?","How does it work?")}</summary><p class="aide">{tr(config.langue,
          "Avec clé : recherches intégrées, choix du jeu, galerie de jaquettes portrait/paysage/carré et aperçu. Sans clé : ouvre le site dans le navigateur puis importe une image locale ou une URL dans l'atelier. La clé Steam Web API ne convient pas.",
          "With a key: in-app game search, portrait/landscape/square artwork galleries and previews. Without a key: browse the website, then import a local image or direct URL in the studio. A Steam Web API key will not work.")}</p></details>
        <button type="button" class="btn-sgdb-action" onclick={() => void openUrl("https://www.steamgriddb.com/profile/preferences/api").catch(() => {})}>{tr(config.langue,"Obtenir une clé API", "Get an API key")}</button>
      </div>
        </div>
      </details>
      </div>
    {:else if categorie === "apparence"}
      <div class="carte-reglage" data-settings-wide>
        <ThemeStudio value={config.theme} langue={config.langue} onChange={theme => saveStudioConfig({ ...config, theme })} {saveStatus} />
      </div>
      <div class="carte-reglage" data-settings-wide><WindowsStartupCard langue={config.langue} trayConfigured={config.reduireBarreSysteme}/></div>
      <details class="carte-reglage settings-disclosure" data-settings-wide>
        <summary>{tr(config.langue,"Fenêtre et écrans · Diagnostic et recentrage","Window and displays · Diagnostics and recentering")}</summary>
        <div class="settings-disclosure-body"><WindowPlacementCard langue={config.langue}/></div>
      </details>
      <div class="carte-reglage gd-christmas-settings" data-settings-wide>
        <p class="eyebrow">{tr(config.langue, "Ambiance de Noël", "Christmas atmosphere")}</p>
        <p class="aide">{tr(config.langue, "Neige, guirlande, sapin et Père Noël indépendants du thème et les uns des autres. Le mode automatique s’active en décembre (au démarrage ou au retour dans l’application).", "Snow, lights, tree and Santa independent of the theme and each other. Auto mode activates in December (at startup or when returning to the app).")}</p>
        <div class="gd-christmas-grid">
          <MotionDropdown id="christmas-mode" label={tr(config.langue, "Mode saisonnier", "Seasonal mode")} value={christmas.mode}
            items={[{value:"off",label:tr(config.langue,"Désactivé","Off")},{value:"auto",label:tr(config.langue,"Automatique — décembre","Auto — December")},{value:"on",label:tr(config.langue,"Toujours activé","Always on")}]} onChange={v => updateChristmas({mode:v as ChristmasSettings["mode"]})}/>
          <MotionDropdown id="christmas-motion" label={tr(config.langue,"Animations de Noël","Christmas motion")} value={christmas.motion}
            items={[{value:"static",label:tr(config.langue,"Statique","Static")},{value:"brief",label:tr(config.langue,"Sapin : animation courte","Tree: brief animation")},{value:"continuous",label:tr(config.langue,"Sapin : animation continue","Tree: continuous animation")}]} onChange={v => updateChristmas({motion:v as ChristmasSettings["motion"]})}/>
        </div>
        <div class="gd-christmas-panels">
        <div class="gd-christmas-decoration">
          <p class="eyebrow">{tr(config.langue,"Décor et révélation","Decor and reveal")}</p>
        {#each [{key:"snow",fr:"Neige dans toute l’interface",en:"Snow across the interface"},{key:"snowContinuous",fr:"Neige en continu",en:"Continuous snowfall"},{key:"garland",fr:"Guirlande lumineuse",en:"Festive lights"},{key:"garlandAnimated",fr:"Clignotement de la guirlande",en:"Festive lights animation"},{key:"santaContinuous",fr:"Passages du Père Noël en continu",en:"Recurring Santa passages"},{key:"tree",fr:"Sapin et cadeaux",en:"Tree and gifts"},{key:"seasonalReveal",fr:"Révélation Noël automatique",en:"Automatic Christmas reveal"}] as item}
          {@const key = item.key as "snow" | "snowContinuous" | "garland" | "garlandAnimated" | "santaContinuous" | "tree" | "seasonalReveal"}
          <div class="ligne-toggle"><span>{tr(config.langue,item.fr,item.en)}</span><button type="button" class="toggle gd-switch" role="switch" aria-checked={christmas[key]} class:actif={christmas[key]} aria-label={tr(config.langue,item.fr,item.en)} onclick={() => updateChristmas({[key]: !christmas[key]})}><span class="pastille"></span></button></div>
        {/each}
          <div class="ligne-toggle"><span>{tr(config.langue,"Neige accumulée en bas","Snow accumulation at the bottom")}</span><button type="button" class="toggle gd-switch" role="switch" aria-checked={christmas.snowAccumulation === true} class:actif={christmas.snowAccumulation === true} aria-label={tr(config.langue,"Neige accumulée en bas","Snow accumulation at the bottom")} disabled={!christmas.snow} onclick={() => updateChristmas({snowAccumulation: christmas.snowAccumulation !== true})}><span class="pastille"></span></button></div>
          <p class="aide">{tr(config.langue,"Les petits dépôts irréguliers se forment progressivement en bas de la fenêtre. Ils disparaissent si la neige ou son accumulation est désactivée.","Small uneven snow drifts form gradually at the bottom of the window. They disappear when snow or accumulation is disabled.")}</p>
          <p class="aide">{tr(config.langue,"Hors mode statique, les durées de la neige, de la guirlande et du Père Noël sont indépendantes du sapin. Le mode Éco, le mouvement réduit et le contraste forcé arrêtent les animations du décor.","Outside static mode, snow, lights and Santa have independent durations from the tree. Eco, reduced motion and forced colors stop decorative animations.")}</p>
          <MotionDropdown id="christmas-santa" label={tr(config.langue,"Père Noël et traîneau","Santa and sleigh")} value={christmas.santa}
            items={[{value:"off",label:tr(config.langue,"Désactivé","Off")},{value:"santa",label:tr(config.langue,"Père Noël seul","Santa only")},{value:"sleigh",label:tr(config.langue,"Père Noël et traîneau","Santa and sleigh")}]} onChange={v=>updateChristmas({santa:v as ChristmasSettings["santa"]})}/>
          <div class="gd-garland-choice">
            <p class="eyebrow">{tr(config.langue,"Animation de la guirlande","Light pattern")}</p>
            <MotionDropdown id="christmas-garland-pattern" label={tr(config.langue,"Animation de la guirlande","Light pattern")} value={christmas.garlandPattern}
              items={GARLAND_PATTERNS.map(p=>({value:p.id,label:tr(config.langue,p.fr,p.en)}))} onChange={v=>updateChristmas({garlandPattern:normalizeGarlandPattern(v)})}/>
            <div class="gd-garland-controls">
              <div><p class="gd-garland-label">{tr(config.langue,"Couleurs","Colors")}</p>
                <MotionDropdown id="christmas-garland-palette" label={tr(config.langue,"Couleurs de la guirlande","Light colors")} value={christmas.garlandPalette}
                  items={GARLAND_PALETTES.map(p=>({value:p.id,label:tr(config.langue,p.fr,p.en),swatch:`linear-gradient(90deg,${p.colors.join(',')})`}))} onChange={v=>updateChristmas({garlandPalette:garlandPalette(v).id})}/>
              </div>
              <div><p class="gd-garland-label">{tr(config.langue,"Vitesse","Speed")}</p>
                <MotionDropdown id="christmas-garland-speed" label={tr(config.langue,"Vitesse de la guirlande","Light speed")} value={christmas.garlandSpeed}
                  items={GARLAND_SPEEDS.map(p=>({value:p.id,label:tr(config.langue,p.fr,p.en)}))} onChange={v=>updateChristmas({garlandSpeed:garlandSpeed(v).id})}/>
              </div>
              <div class="gd-garland-brightness">
                <div class="gd-garland-brightness-heading"><label for="christmas-garland-intensity">{tr(config.langue,"Luminosité","Brightness")}</label><output for="christmas-garland-intensity">{garlandPercent} %</output></div>
                <input id="christmas-garland-intensity" type="range" min="0" max="100" step="1" value={garlandPercent} aria-valuetext={`${garlandPercent} %`}
                  oninput={e=>garlandDraft=e.currentTarget.valueAsNumber}
                  onchange={e=>commitGarlandBrightness(e.currentTarget.valueAsNumber)}
                  onpointercancel={()=>garlandDraft=null}/>
                <div class="gd-garland-brightness-scale"><span>{tr(config.langue,"Discrète","Dim")}</span><span>{tr(config.langue,"Très lumineuse","Extra bright")}</span></div>
              </div>
            </div>
            <p class="aide">{tr(config.langue,"Ajuste la luminosité de 0 à 100 %. Aperçu immédiat ; le réglage est enregistré à la fin du geste. Pour éteindre la guirlande, utilise son interrupteur.","Adjust brightness from 0 to 100%. Instant preview; the setting is saved when you finish adjusting. Use the garland switch to turn it off.")}</p>
            <div class="gd-garland-summary">
              <svg class="gd-garland-swatches" aria-hidden="true" viewBox="0 0 320 30" fill="none">
                <path d="M0 5Q40 30 80 5Q120 30 160 5Q200 30 240 5Q280 30 320 5" stroke="#39765e" stroke-width="1.4"/>
                {#each garlandPreviewColors as color, i}
                  <g transform={`translate(${20+i*40} 23)`}>
                    <rect x="-3" y="-7" width="6" height="4" rx="1" fill="#39765e"/>
                    <g opacity={garlandPreviewIntensity.core}>
                      <ellipse rx="8.5" ry={6.8 * garlandPreviewIntensity.haloScale} fill={color} opacity={garlandPreviewIntensity.visualHalo}/>
                      <path d="M-2.7 -4.7Q-5 -2 -4.4 1.7Q-3.8 5.1 0 5.1Q3.8 5.1 4.4 1.7Q5 -2 2.7 -4.7Z" fill={color} stroke="#263b32" stroke-opacity=".28" stroke-width=".6"/>
                      <path d="M-3 2Q0 5.4 3 2M-2.4 -3.1Q0 -4.4 2.4 -3.1M2.8 -1.6Q3.5 -.2 3.1 .7" stroke="#fff4da" stroke-opacity=".62" stroke-linecap="round" stroke-width=".65"/>
                      <ellipse cx="-1.3" cy="-1.6" rx={garlandPreviewIntensity.highlightRx} ry={garlandPreviewIntensity.highlightRy} fill="white" opacity={garlandPreviewIntensity.highlightOpacity} transform="rotate(16 -1.3 -1.6)"/>
                    </g>
                  </g>
                {/each}
              </svg>
              <span>{tr(config.langue,"Cycle configuré","Configured cycle")} : {Number(garlandDuration(christmas.garlandPattern,christmas.garlandSpeed).toFixed(2)).toLocaleString(config.langue === 'en' ? 'en-US' : 'fr-FR')} s</span>
            </div>
            <p class="aide">{tr(config.langue,"Aperçu statique des couleurs et de l’intensité, même hors saison. Le bandeau réel anime le cycle uniquement si les protections le permettent.","Static preview of colors and brightness, even out of season. The live ribbon animates the cycle only when motion policies allow it.")}</p>
            <button type="button" class="gd-garland-reset" disabled={!garlandReset} onclick={resetGarlandRecipe}>
              <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 11a9 9 0 1 1 2.7 6.4M3 4v7h7"/></svg>
              {tr(config.langue,"Rétablir les réglages de la guirlande","Reset festive light settings")}
            </button>
          </div>
        </div>
        <div class="gd-seasonal-icons">
          <p class="eyebrow">{tr(config.langue,"Icônes de Noël Windows","Windows Christmas icons")}</p>
          <div class="gd-seasonal-icon-preview">
            <img src="/icons/gamedraw-christmas-light.png" alt={tr(config.langue,"Icône Noël claire","Light Christmas icon")} width="64" height="64" />
            <img src="/icons/gamedraw-christmas-dark.png" alt={tr(config.langue,"Icône Noël sombre","Dark Christmas icon")} width="64" height="64" />
          </div>
          {#each [{key:"taskbarIcon",fr:"Fenêtre et barre des tâches",en:"Window and taskbar"},{key:"trayIcon",fr:"Zone de notification (si active)",en:"Notification area (if enabled)"},{key:"desktopIcon",fr:"Raccourci Bureau personnalisable",en:"Customizable desktop shortcut"}] as item}
            {@const key = item.key as "taskbarIcon" | "trayIcon" | "desktopIcon"}
            <div class="ligne-toggle"><span>{tr(config.langue,item.fr,item.en)}</span><button type="button" class="toggle gd-switch" role="switch" aria-checked={christmas[key]} class:actif={christmas[key]} aria-label={tr(config.langue,item.fr,item.en)} onclick={() => updateChristmas({[key]: !christmas[key]})}><span class="pastille"></span></button></div>
          {/each}
          <p class="aide">{tr(config.langue,"Choix indépendants, désactivés par défaut. Le raccourci dédié GameDraw - Custom icon revient à l’icône normale hors saison. Les raccourcis existants et l’icône EXE restent intacts. Windows peut conserver l’icône d’un raccourci épinglé en cache.","Independent opt-ins, off by default. The dedicated GameDraw - Custom icon shortcut returns to normal outside the season. Existing shortcuts and the EXE icon remain intact. Windows may cache pinned shortcut icons.")}</p>
          {#if iconStatus && iconStatus !== "updated"}<p role="status" class="aide">{tr(config.langue,"Icônes natives : ","Native icons: ")}{iconStatus}</p>{/if}
          {#if desktopIconStatus}<p role="status" class="aide">{tr(config.langue,"Bureau : ","Desktop: ")}{desktopIconStatus === "updated" || desktopIconStatus === "unchanged" ? tr(config.langue,"Raccourci synchronisé","Shortcut synchronized") : desktopIconStatus === "not-managed" ? tr(config.langue,"Aucun raccourci géré","No managed shortcut") : desktopIconStatus}</p>{/if}
          <button type="button" class="btn-secondaire" onclick={onRetryIcons}>{tr(config.langue,"Actualiser les icônes Windows","Refresh Windows icons")}</button>
        </div>
        </div>
        <p class="aide">{tr(config.langue,"Pour une neige permanente, active « Neige dans toute l’interface » et « Neige en continu ». Si Neige en continu est désactivée, les flocons s’arrêtent après deux cycles. Le mode Statique prime toujours.","For persistent snowfall, enable “Snow across the interface” and “Continuous snowfall”. With Continuous snowfall off, flakes stop after two cycles. Static mode always takes precedence.")}</p>
        <p class="aide">{tr(config.langue,"Éco : décor statique. Le mouvement réduit et le contraste forcé sont respectés. Les effets Père Noël, Cadeaux et Noël sont aussi disponibles manuellement dans Tirage.","Eco: static decor. Reduced motion and forced colors are respected. Santa, Gifts and Christmas are also available manually under Draw.")}</p>
      </div>
      <details class="carte-reglage settings-disclosure" data-settings-wide>
        <summary>{tr(config.langue,"Options visuelles avancées · Matériaux","Advanced visual settings · Materials")}</summary>
        <div class="settings-disclosure-body">
        <p class="eyebrow">Crystal Engine 2.0</p>
        <p class="aide">{tr(config.langue, "Matériaux des surfaces principales, indépendants du thème. Relief statique, sans flou dynamique. Classic conserve le matériau historique.", "Main surface materials, independent of the theme. Static depth, no dynamic blur. Classic retains the original material.")}</p>
        <MotionDropdown id="material-list" label={tr(config.langue, "Matériau", "Material")} value={normalizeMaterial(config.material)}
          items={MATERIALS.map(m => ({ value: m.id, label: m.label }))}
          onChange={v => saveStudioConfig({ ...config, material: normalizeMaterial(v) })} />
        <MaterialStudio {config} onChange={onConfigChange} />
        </div>
      </details>
      <div class="carte-reglage" data-settings-wide><CoverFinishStudio langue={config.langue} eco={config.fxPerformanceProfile === "eco"}/></div>
      <div class="carte-reglage">
        <p class="eyebrow">{tr(config.langue, "Densité d’affichage", "Display density")}</p>
        <p class="aide">{tr(config.langue, "La densité modifie les espacements. La largeur suit toujours la fenêtre, même agrandie.", "Density adjusts spacing. Width always follows the window, including when maximized.")}</p>
        <MotionDropdown id="density-list" label={tr(config.langue, "Densité d’affichage", "Display density")} value={config.densite}
          items={[
          { value: "compact", label: tr(config.langue, "Compact", "Compact") },
          { value: "normal", label: tr(config.langue, "Normal", "Normal") },
          { value: "confortable", label: tr(config.langue, "Confortable", "Comfortable") },
          { value: "spacieux", label: tr(config.langue, "Spacieux", "Spacious") }
          ]} onChange={v => onConfigChange({ ...config, densite: v as AppConfig["densite"] })} />

        <div class="ligne-toggle">
          <span>{tr(config.langue, "Afficher la jaquette du jeu tiré", "Show the drawn game cover")}</span>
          <button type="button" class="toggle gd-switch" role="switch" aria-checked={config.afficherCoverResultat} class:actif={config.afficherCoverResultat} onclick={() => onConfigChange({ ...config, afficherCoverResultat: !config.afficherCoverResultat })} aria-label={tr(config.langue, "Afficher la jaquette au résultat", "Show result cover")}>
            <span class="pastille"></span>
          </button>
        </div>
        <div class="ligne-toggle">
          <span>{tr(config.langue, "Afficher le récap en haut de l’onglet Tirage", "Show the summary at the top of the Draw tab")}</span>
          <button type="button" class="toggle gd-switch" role="switch" aria-checked={config.afficherRecap} class:actif={config.afficherRecap} onclick={() => onConfigChange({ ...config, afficherRecap: !config.afficherRecap })} aria-label={tr(config.langue, "Afficher le récap", "Show summary")}>
            <span class="pastille"></span>
          </button>
        </div>
        {#if config.afficherRecap}
          <p class="aide">{tr(config.langue, "Blocs affichés dans le récap — décoche ceux qui ne te servent pas.", "Blocks shown in the recap — uncheck the ones you do not need.")}</p>
          <div class="galerie harmony-gallery">
            {#each BLOCS_RECAP as b}
              <button
                class="vignette"
                class:active={!config.blocsRecapMasques.includes(b.id)} aria-pressed={!config.blocsRecapMasques.includes(b.id)}
                onclick={() => onConfigChange({
                  ...config,
                  blocsRecapMasques: config.blocsRecapMasques.includes(b.id)
                    ? config.blocsRecapMasques.filter((x) => x !== b.id)
                    : [...config.blocsRecapMasques, b.id],
                })}
              >
                <span>{b.label}</span><svg class="harmony-check" aria-hidden="true" width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="m3.5 8 3 3 6-6" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>
              </button>
            {/each}
          </div>
        {/if}

        <p class="eyebrow">{tr(config.langue, "Affichage du compte à rebours", "Countdown display")}</p>
        <p class="aide">{STYLES_CHRONO.find((s) => s.id === config.styleChrono)?.description ?? ""}</p>
        <div class="galerie harmony-gallery">
          {#each STYLES_CHRONO as s}
            <button
              class="vignette"
              class:active={config.styleChrono === s.id} aria-pressed={config.styleChrono === s.id}
              onclick={() => onConfigChange({ ...config, styleChrono: s.id })}
            >
              <span>{s.label}</span><svg class="harmony-check" aria-hidden="true" width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="m3.5 8 3 3 6-6" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>
            </button>
          {/each}
        </div>

        <p class="eyebrow">{tr(config.langue, "Transition entre les onglets", "Tab transition")}</p>
        <MotionDropdown id="tab-transition-list" label={tr(config.langue, "Transition entre les onglets", "Tab transition")} value={config.transitionOnglets}
          items={[
          { value: "glissement", label: tr(config.langue, "Glissement (suit le sens de navigation)", "Slide (follows navigation direction)") },
          { value: "fondu", label: tr(config.langue, "Fondu simple", "Simple fade") },
          { value: "aucune", label: tr(config.langue, "Aucune (instantané)", "None (instant)") }
          ]} onChange={v => onConfigChange({ ...config, transitionOnglets: v as AppConfig["transitionOnglets"] })} />
      </div>

      <div class="carte-reglage">
        <p class="eyebrow">{tr(config.langue, "Onglets affichés", "Visible tabs")}</p>
        <p class="aide">
          Masque les onglets dont tu ne te sers pas pour alléger la barre de navigation. Tirage
          et Options restent toujours visibles (sans Options, impossible de revenir en arrière).
        </p>
        {#each ONGLETS_MASQUABLES as o}
          <div class="ligne-toggle">
            <span>{o.label}</span>
            <button type="button"
              class="toggle gd-switch"
              role="switch" aria-checked={!config.ongletsMasques.includes(o.id)}
              class:actif={!config.ongletsMasques.includes(o.id)}
              onclick={() => basculerOnglet(o.id)}
              aria-label={tr(config.langue, `Afficher l’onglet ${o.label}`, `Show ${o.label} tab`)}
            >
              <span class="pastille"></span>
            </button>
          </div>
        {/each}
      </div>
      <div class="carte-reglage">
        <div class="ligne-toggle">
          <span>{tr(config.langue, "Afficher le raccourci discret de thème dans l’en-tête", "Show the theme selector in the header")}</span>
          <button type="button" class="toggle gd-switch" role="switch" aria-checked={config.afficherSelecteurTheme} class:actif={config.afficherSelecteurTheme} onclick={() => onConfigChange({ ...config, afficherSelecteurTheme: !config.afficherSelecteurTheme })} aria-label={tr(config.langue, "Afficher le sélecteur de thème", "Show theme selector")}>
            <span class="pastille"></span>
          </button>
        </div>
        <div class="ligne-toggle">
          <span>{tr(config.langue, "Animer la pastille « En cours » dans le Backlog (clignotement)", "Animate the In progress indicator in Backlog (pulse)")}</span>
          <button type="button"
            class="toggle gd-switch"
            role="switch" aria-checked={config.ledAnimation === "pulse"}
            class:actif={config.ledAnimation === "pulse"}
            onclick={() => onConfigChange({ ...config, ledAnimation: config.ledAnimation === "pulse" ? "fixe" : "pulse" })}
            aria-label={tr(config.langue, "Animer la pastille du Backlog", "Animate backlog indicator")}
          >
            <span class="pastille"></span>
          </button>
        </div>
        <div class="ligne-toggle">
          <span>{tr(config.langue, "Réduire dans la barre système à la fermeture (menu clic droit Ouvrir/Quitter)", "Minimize to system tray on close (right-click Open/Quit menu)")}</span>
          <button type="button"
            class="toggle gd-switch"
            role="switch" aria-checked={config.reduireBarreSysteme}
            class:actif={config.reduireBarreSysteme}
            onclick={() => onConfigChange({ ...config, reduireBarreSysteme: !config.reduireBarreSysteme })}
            aria-label={tr(config.langue, "Réduire dans la barre système", "Minimize to system tray")}
          >
            <span class="pastille"></span>
          </button>
        </div>
        <p class="aide">{tr(config.langue, "Nécessite de redémarrer GameDraw pour s’appliquer.", "Requires restarting GameDraw to apply.")}</p>
      </div>
      <div class="carte-reglage">
        <p class="eyebrow">{tr(config.langue, "Identité visuelle Windows", "Windows app icon")}</p>
        <p class="aide">
          {tr(config.langue,
            "Choisis une icône transparente pour la fenêtre, la barre des tâches et la barre système. L'exécutable et les raccourcis installés gardent l'icône claire par défaut.",
            "Choose a transparent icon for the window, taskbar and system tray. The executable and installed shortcuts keep the light icon by default.")}
        </p>
        <div class="choix-icone-fenetre">
          <button
            class="option-icone-fenetre"
            class:active={config.iconeFenetre !== "sombre"}
            aria-pressed={config.iconeFenetre !== "sombre"}
            onclick={() => onConfigChange({ ...config, iconeFenetre: "defaut" })}
          >
            <span class="harmony-icon-stage"><img src="/icons/gamedraw-light.png" alt="" width="74" height="74" /></span><svg class="harmony-check" aria-hidden="true" width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="m3.5 8 3 3 6-6" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>
            <strong>{tr(config.langue, "Clair / Blanc", "Light / White")}</strong>
            <small>{tr(config.langue, "Par défaut", "Default")}</small>
          </button>
          <button
            class="option-icone-fenetre"
            class:active={config.iconeFenetre === "sombre"}
            aria-pressed={config.iconeFenetre === "sombre"}
            onclick={() => onConfigChange({ ...config, iconeFenetre: "sombre" })}
          >
            <span class="harmony-icon-stage"><img src="/icons/gamedraw-dark.png" alt="" width="74" height="74" /></span><svg class="harmony-check" aria-hidden="true" width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="m3.5 8 3 3 6-6" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>
            <strong>{tr(config.langue, "Sombre / Noir", "Dark / Black")}</strong>
            <small>{tr(config.langue, "Alternative", "Alternative")}</small>
          </button>
        </div>
        <p class="aide">
          {tr(config.langue,
            "Pour changer un raccourci du Bureau : clic droit → Propriétés → Changer d’icône, puis sélectionne GameDraw-Dark.ico dans le dossier d’installation (ou dans Livrables\Icones-Windows après Release).",
            "For a desktop shortcut: right-click → Properties → Change Icon, then select GameDraw-Dark.ico from the installed resources (or from Livrables\Icones-Windows after Release).")}
        </p>
      </div>
    {:else if categorie === "statuts"}
      <div class="surface-workbench status-workbench">
      <div class="carte-reglage surface-card">
        <div class="surface-heading"><span class="surface-emblem gd-emblem" aria-hidden="true"><Tags size={21}/></span><div class="surface-copy"><h3>{tr(config.langue, "Statuts existants", "Existing statuses")}</h3><p class="aide">{tr(config.langue, "Visibilité et couleurs", "Visibility and colors")}</p></div></div>
        <p class="aide">
          {tr(config.langue, "Masquer un statut le retire des sélecteurs sans modifier les jeux associés. Seuls les statuts personnalisés peuvent être supprimés.", "Hiding a status removes it from selectors without changing associated games. Only custom statuses can be deleted.")}
        </p>
        <div class="liste-statuts">
          {#each config.statuts as s (s.id)}
            <div class="ligne-statut" class:status-hidden={!s.visible}>
              {#if s.integre}
                <span class="pastille-couleur" style="background: {s.couleur}" title={tr(config.langue, "Suit le thème actif", "Follows the active theme")}></span>
              {:else}
                <input
                  type="color"
                  class="pastille-couleur-input"
                  value={s.couleur}
                  onchange={(e) => onConfigChange({ ...config, statuts: modifierCouleurStatut(config.statuts, s.id, e.currentTarget.value) })}
                  aria-label={tr(config.langue, `Couleur de ${s.label}`, `Color of ${s.label}`)}
                />
              {/if}
              <div class="harmony-status-copy"><span class="label-statut">{labelStatut(config.langue, s.id, s.label, s.integre)}</span><div class="harmony-status-meta">{#if s.integre}<span class="puce-integre">{tr(config.langue, "intégré", "built-in")}</span>{/if}<span class="harmony-visibility">{s.visible ? tr(config.langue, "Visible", "Visible") : tr(config.langue, "Masqué", "Hidden")}</span></div></div>
              <button
                class="btn-icone"
                onclick={() => onConfigChange({ ...config, statuts: basculerVisibiliteStatut(config.statuts, s.id) })}
                aria-label={s.visible ? tr(config.langue, `Masquer ${s.label}`, `Hide ${s.label}`) : tr(config.langue, `Afficher ${s.label}`, `Show ${s.label}`)}
                title={s.visible ? tr(config.langue, "Visible", "Visible") : tr(config.langue, "Masqué", "Hidden")}
              >
                {#if s.visible}<Eye size={15} strokeWidth={2.2} />{:else}<EyeOff size={15} strokeWidth={2.2} />{/if}
              </button>
              <button
                class="btn-icone danger"
                onclick={() => onConfigChange({ ...config, statuts: supprimerStatut(config.statuts, s.id) })}
                disabled={s.integre}
                aria-label={tr(config.langue, `Supprimer ${s.label}`, `Delete ${s.label}`)}
                title={s.integre ? tr(config.langue, "Statuts d’origine non supprimables", "Built-in statuses cannot be deleted") : tr(config.langue, "Supprimer", "Delete")}
              >
                <Trash2 size={14} strokeWidth={2.2} />
              </button>
            </div>
          {/each}
        </div>

      </div>
      <div class="carte-reglage surface-card">
        <div class="surface-heading"><span class="surface-emblem gd-emblem" aria-hidden="true"><Plus size={21}/></span><div class="surface-copy"><h3>{tr(config.langue, "Ajouter un statut personnalisé", "Add a custom status")}</h3><p class="aide">{tr(config.langue, "Nom et couleur", "Name and color")}</p></div></div>
        <div class="ajout-statut">
          <input type="color" bind:value={nouveauStatutCouleur} aria-label={tr(config.langue, "Couleur du nouveau statut", "New status color")} />
          <input
            type="text"
            placeholder={tr(config.langue, "Nom du statut (ex. En rejeu)", "Status name (e.g. Replay)")}
            aria-label={tr(config.langue, "Nom du statut", "Status name")}
            bind:value={nouveauStatutLabel}
            onkeydown={(e) => e.key === "Enter" && ajouterLeStatut()}
          />
          <button class="btn-ajout" aria-label={tr(config.langue, "Ajouter le statut", "Add status")} onclick={ajouterLeStatut} disabled={!nouveauStatutLabel.trim()}>
            <Plus size={15} strokeWidth={2.2} />
          </button>
        </div>
      </div>
      </div>
    {:else if categorie === "donnees"}
      <div class="surface-workbench data-workbench">
      <div class="carte-reglage surface-card surface-wide">
        <div class="surface-heading"><span class="surface-emblem gd-emblem" aria-hidden="true"><Upload size={21}/></span><div class="surface-copy"><h3>{tr(config.langue, "Importer des jeux", "Import games")}</h3><p class="aide">{tr(config.langue, "Bibliothèque · par plateforme", "Library · per platform")}</p></div></div>
        <p class="aide">
          {tr(config.langue,
            "L’import (Steam, liste/CSV, archive .zip d’une bibliothèque exportée) se fait depuis Bibliothèque → Importer : il est propre à chaque plateforme et reste géré là où la plateforme active est déjà sélectionnée.",
            "Importing (Steam, list/CSV, exported library .zip) is done from Library → Import: it is platform-specific and stays where the active platform is already selected."
          )}
        </p>
      </div>

      <div class="carte-reglage data-operation surface-card" aria-busy={sauvegardeEnCours}>
        <div class="data-operation-heading"><span class="data-operation-icon"><Download size={21}/></span><div><p class="eyebrow">{tr(config.langue, "Sauvegarde complète", "Full backup")}</p><p class="aide">ZIP · {tr(config.langue,"Données et jaquettes","Data and covers")}</p></div></div>
        <p class="aide">
          {tr(config.langue,
            "Exporte tout le dossier de données (réglages, plateformes, toutes les bibliothèques, jaquettes et historique) en une seule archive. L’export Bibliothèque → Exporter ne couvre qu’une plateforme.",
            "Exports the whole data folder (settings, platforms, all libraries, covers and history) into one archive. Library → Export only covers one platform."
          )}
        </p>
        <p class="eyebrow">{tr(config.langue, "Mot de passe (optionnel)", "Password (optional)")}</p>
        <input type="password" placeholder={tr(config.langue, "Laisser vide pour ne pas chiffrer", "Leave empty for no encryption")} bind:value={motDePasseExport} disabled={backupCheckBusy || diagnosticEnCours || sauvegardeEnCours || restaurationEnCours || suppressionEnCours} />
        <p class="aide">{tr(config.langue, "Choisis un nouveau fichier hors du dossier de données. Le ZIP est relu avant validation ; une sauvegarde existante n’est jamais écrasée.", "Choose a new file outside the data folder. The ZIP is read back before completion; existing backups are never overwritten.")}</p>
        <p class="aide">
          {#if motDePasseExport.trim()}
            {tr(config.langue, "L’archive sera chiffrée (AES-256) — garde ce mot de passe, il ne peut pas être récupéré s’il est perdu.", "The archive will be encrypted (AES-256) — keep this password safe, it cannot be recovered if lost.")}
          {:else}
            {tr(config.langue, "Aucun mot de passe : l’archive ne sera pas chiffrée.", "No password: the archive will not be encrypted.")}
          {/if}
        </p>
        <button class="btn-sauvegarde" onclick={exporterSauvegarde} disabled={backupCheckBusy || diagnosticEnCours || sauvegardeEnCours || restaurationEnCours || suppressionEnCours}>
          {#if sauvegardeEnCours}<Loader2 size={15} strokeWidth={2.2} class="spin" />{:else}<Download size={15} strokeWidth={2.2} />{/if}
          {sauvegardeEnCours ? tr(config.langue,"Sauvegarde en cours…","Backup in progress…") : tr(config.langue, "Créer une sauvegarde", "Create backup")}
        </button>
        {#if messageDonnees && dataMessageKind === "backup"}<p class="message-donnees" class:data-error={dataMessageError} role={dataMessageError ? "alert" : "status"}>{messageDonnees}</p>{/if}
      </div>

      <div class="carte-reglage data-operation surface-card" aria-busy={restaurationEnCours || backupCheckBusy}>
        <div class="data-operation-heading"><span class="data-operation-icon"><Upload size={21}/></span><div><p class="eyebrow">{tr(config.langue, "Restauration", "Restore")}</p><p class="aide">{tr(config.langue,"Validation et récupération","Validation and recovery")}</p></div></div>
        <p class="aide aide-danger">
          ⚠️ {tr(config.langue, "Le ZIP est contrôlé et extrait à part avant remplacement. Les anciennes données sont conservées comme copie de récupération. Redémarre l’application après restauration.", "The ZIP is checked and extracted separately before replacement. Previous data is preserved for recovery. Restart the app after restoration.")}
        </p>
        <p class="eyebrow">{tr(config.langue, "Mot de passe (optionnel — seulement si l’archive en avait un)", "Password (optional — only if the archive had one)")}</p>
        <input type="password" placeholder={tr(config.langue, "Laisser vide si l’archive n’est pas chiffrée", "Leave empty if the archive is not encrypted")} bind:value={motDePasseImport} oninput={() => { backupCheck = null; backupCheckError = false; }} disabled={backupCheckBusy || diagnosticEnCours || restaurationEnCours || sauvegardeEnCours || suppressionEnCours} />
        <button type="button" class="btn-sauvegarde" onclick={verifierSauvegarde} disabled={backupCheckBusy || diagnosticEnCours || restaurationEnCours || sauvegardeEnCours || suppressionEnCours || confirmationSuppression || recoveryRequired || restaurationTerminee || suppressionTerminee}>
          {#if backupCheckBusy}<Loader2 size={15} class="spin" />{:else}<ShieldAlert size={15}/>{/if}
          {backupCheckBusy ? tr(config.langue, "Vérification en cours…", "Checking backup…") : tr(config.langue, "Vérifier une sauvegarde", "Check a backup")}
        </button>
        <p class="aide">{tr(config.langue, "Lecture seule, sans extraction ni restauration. Le résultat concerne le ZIP sélectionné à cet instant ; la restauration le contrôle à nouveau.", "Read-only, without extraction or restoration. The result applies to the selected ZIP at that time; restore validates it again.")}</p>
        {#if backupCheckError}<p class="message-donnees data-error" role="alert">{tr(config.langue, "Vérification non aboutie : vérifie le ZIP, son mot de passe, les limites de taille ou les opérations en cours. Aucune restauration lancée.", "Check did not complete: verify the ZIP, password, size limits or active operations. No restore was started.")}</p>{/if}
        {#if backupCheck}
          <div class="recovery-summary" role="status">
            <p class="eyebrow">{backupInspectionNeedsReview(backupCheck) ? tr(config.langue, "Lecture réussie · archive à examiner", "Read completed · review archive") : tr(config.langue, "Lecture ZIP et structures JSON réussies", "ZIP read and JSON structure checks passed")}</p>
            <p class="aide">{backupCheck.files} {tr(config.langue,"fichiers","files")} · {backupCheck.jsonChecked} JSON · {backupCheck.libraries} {tr(config.langue,"bibliothèques","libraries")} · {backupCheck.games} {tr(config.langue,"jeux","games")} · {(backupCheck.bytes / 1048576).toFixed(1)} {tr(config.langue,"Mio","MiB")}</p>
            {#if !backupCheck.hasConfig || !backupCheck.hasPlatforms}<p class="aide aide-danger">{tr(config.langue,"Configuration ou plateformes absentes.","Configuration or platforms missing.")}</p>{/if}
            <p class="aide">{tr(config.langue,"Le diagnostic ne valide pas les références, le décodage des images ni la compatibilité complète des données.","This check does not validate references, image decoding or full data compatibility.")}</p>
            {#if backupCheck.comparison}
              {@const diff = backupCheck.comparison}
              <div class="backup-comparison">
                <p class="eyebrow">{tr(config.langue,"Comparaison avec le profil actuel","Comparison with current profile")}</p>
                <table>
                  <thead><tr><th scope="col">{tr(config.langue,"Présence des identifiants","Identity membership")}</th><th scope="col">{tr(config.langue,"Bibliothèques","Libraries")}</th><th scope="col">{tr(config.langue,"Jeux","Games")}</th></tr></thead>
                  <tbody>
                    <tr><th scope="row">{tr(config.langue,"Dans les deux","In both")}</th><td>{diff.commonLibraries}</td><td>{diff.commonGames}</td></tr>
                    <tr><th scope="row">{tr(config.langue,"Profil actuel uniquement","Current profile only")}</th><td>{diff.currentOnlyLibraries}</td><td>{diff.currentOnlyGames}</td></tr>
                    <tr><th scope="row">{tr(config.langue,"Sauvegarde uniquement","Backup only")}</th><td>{diff.backupOnlyLibraries}</td><td>{diff.backupOnlyGames}</td></tr>
                  </tbody>
                </table>
                {#if diff.currentOnlyLibraries || diff.currentOnlyGames}
                  <p class="aide aide-danger">{tr(config.langue,"Des identifiants du profil actuel sont absents de cette sauvegarde. Une restauration remplace les données, elle ne les fusionne pas.","Some current identities are absent from this backup. Restore replaces data; it does not merge them.")}</p>
                {/if}
                {#if diff.fields}
                  {@const fields = diff.fields}
                  <details class="settings-disclosure">
                    <summary>{tr(config.langue,"Détails des jeux communs","Shared game details")} · {fields.changedGames} / {fields.comparedGames} {tr(config.langue,"avec différences","with differences")}</summary>
                    <p class="aide">{tr(config.langue,"Champs enregistrés comparés uniquement pour les jeux communs. Un jeu peut apparaître dans plusieurs catégories.","Stored fields compared for shared games only. A game can appear in multiple categories.")}</p>
                    <table>
                      <thead><tr><th scope="col">{tr(config.langue,"Catégorie","Category")}</th><th scope="col">{tr(config.langue,"Jeux différents","Games with differences")}</th></tr></thead>
                      <tbody>
                        {#each [[tr(config.langue,"Favoris et envies","Favorites and wishlist"),fields.favorites],[tr(config.langue,"Statuts, progression et défis","Status, progress and challenges"),fields.progress],[tr(config.langue,"Notes (évaluation)","Ratings"),fields.ratings],[tr(config.langue,"Temps de jeu enregistré","Stored playtime"),fields.playtime],[tr(config.langue,"Références de jaquettes","Cover references"),fields.coverReferences],[tr(config.langue,"Nom, tags, description et commentaire","Name, tags, description and comment"),fields.gameInformation]] as metric}
                          <tr><th scope="row">{metric[0]}</th><td>{metric[1]}</td></tr>
                        {/each}
                      </tbody>
                    </table>
                    <p class="aide">{tr(config.langue,"Un champ absent, nul ou explicite peut différer dans une ancienne sauvegarde. Les fichiers d’images, l’historique des sessions et les réglages ne sont pas comparés ici.","Missing, null or explicit fields may differ in older backups. Image bytes, session history and settings are not compared here.")}</p>
                  </details>
                  {#if fields.changedGames}<p class="aide aide-danger">{tr(config.langue,"Une restauration peut remplacer ces informations même lorsque les identifiants correspondent.","Restore may replace these details even when identities match.")}</p>{/if}
                {:else}
                <p class="aide">{tr(config.langue,"Instantané des identifiants, pas du contenu : notes, statuts, jaquettes et réglages peuvent différer même si tous les identifiants correspondent.","Identity snapshot, not content: notes, statuses, covers and settings may differ even when all identities match.")}</p>
                {/if}
              </div>
            {:else}
              <p class="aide">{tr(config.langue,"Comparaison du profil non disponible (identifiants, limites ou lecture du profil). Le contrôle ZIP reste indépendant.","Profile comparison unavailable (identities, limits or profile read). ZIP inspection remains independent.")}</p>
            {/if}
          </div>
        {/if}
        <button class="btn-restaurer" onclick={restaurerSauvegarde} disabled={backupCheckBusy || diagnosticEnCours || restaurationEnCours || sauvegardeEnCours || suppressionEnCours}>
          {#if restaurationEnCours}<Loader2 size={15} strokeWidth={2.2} class="spin" />{:else}<Upload size={15} strokeWidth={2.2} />{/if}
          {tr(config.langue, "Restaurer une sauvegarde", "Restore backup")}
        </button>
        {#if messageDonnees && dataMessageKind === "restore"}<p class="message-donnees" class:data-error={dataMessageError} role={dataMessageError ? "alert" : "status"}>{messageDonnees}</p>{/if}
      </div>

      <details class="carte-reglage recovery-center surface-card surface-wide settings-disclosure" aria-busy={diagnosticEnCours}>
        <summary>{tr(config.langue,"Diagnostic avancé des jaquettes","Advanced cover diagnostics")}{#if diagnosticEnCours} · {tr(config.langue,"Analyse en cours…","Scanning…")}{:else if diagnosticError} · {tr(config.langue,"Erreur","Error")}{:else if diagnostic} · {tr(config.langue,"Rapport disponible","Report available")}{/if}</summary>
        <div class="settings-disclosure-body">
        <div class="surface-heading"><span class="surface-emblem gd-emblem" aria-hidden="true"><Database size={21}/></span><div class="surface-copy"><h3>{tr(config.langue, "Data Health · Centre de récupération · Jaquettes", "Data Health · Recovery center · Covers")}</h3><p class="aide">{tr(config.langue, "Diagnostic local en lecture seule", "Local read-only diagnosis")}</p></div></div>
        <p class="aide">{tr(config.langue, "Analyse locale des bibliothèques enregistrées. Aucun fichier ne sera modifié ni supprimé. Les en-têtes sont contrôlés, pas le décodage complet des images.", "Local scan of saved libraries. No file is changed or deleted. Image headers are checked, not full image decoding.")}</p>
        <button class="btn-sauvegarde" onclick={analyserJaquettes} disabled={backupCheckBusy || diagnosticEnCours || sauvegardeEnCours || restaurationEnCours || suppressionEnCours || confirmationSuppression || restaurationTerminee || suppressionTerminee}>
          {#if diagnosticEnCours}<Loader2 size={15} class="spin" />{:else}<Database size={15} />{/if}
          {diagnosticEnCours ? tr(config.langue, "Analyse en cours…", "Scanning…") : tr(config.langue, "Analyser les jaquettes", "Scan covers")}
        </button>
        {#if diagnosticError}<p class="aide aide-danger" role="alert">{tr(config.langue, "Analyse interrompue : ", "Scan stopped: ")}{diagnosticError}</p>{/if}
        {#if diagnostic}
          <p class="aide" role="status">{tr(config.langue, "Instantané à ", "Snapshot at ")}{diagnosticTime} · {diagnostic.games} {tr(config.langue, "jeux", "games")} · {diagnostic.libraries} {tr(config.langue, "bibliothèques", "libraries")}</p>
          {#if healthSummary}
            <div class="health-overview" data-health-status={healthSummary.status}>
              <strong>{healthSummary.status === "review" ? tr(config.langue,"Vérifications conseillées","Review recommended") : healthSummary.status === "empty" ? tr(config.langue,"Aucun jeu analysé","No games scanned") : tr(config.langue,"Aucune anomalie de jaquette signalée","No cover issue reported")}</strong>
              <small>{tr(config.langue,"Diagnostic limité aux références et aux en-têtes des images ; ne valide ni le contenu complet ni les sauvegardes.","Limited to references and image headers; does not validate full image content or backups.")}</small>
            </div>
            <details class="health-share">
              <summary>{tr(config.langue,"Rapport partageable (compteurs uniquement)","Shareable report (counts only)")}</summary>
              <p class="aide">{tr(config.langue,"Sans nom de jeu, identifiant, chemin, détail d’erreur ni clé API. Vérifie les compteurs avant partage.","No game names, IDs, paths, error details or API keys. Review counts before sharing.")}</p>
              <textarea rows="5" readonly aria-label={tr(config.langue,"Rapport de diagnostic expurgé","Redacted diagnostic report")} value={healthShareText}></textarea>
              <button type="button" class="btn-sauvegarde" onclick={copyHealthSummary}>{tr(config.langue,"Copier le rapport","Copy report")}</button>
              {#if healthCopyStatus === "copied"}<p role="status" class="aide">{tr(config.langue,"Rapport copié.","Report copied.")}</p>{:else if healthCopyStatus === "failed"}<p role="status" class="aide">{tr(config.langue,"Copie indisponible : sélectionne le texte du rapport.","Copy unavailable: select the report text.")}</p>{/if}
            </details>
          {:else}
            <p class="aide aide-danger" role="status">{tr(config.langue,"Compteurs incohérents : synthèse indisponible. Relance l’analyse.","Inconsistent counters: summary unavailable. Scan again.")}</p>
          {/if}
          <div class="recovery-stats">
            {#each [[diagnostic.current, tr(config.langue, "Références reconnues", "Recognized references")], [diagnostic.withoutCover, tr(config.langue, "Sans jaquette", "Without cover")], [diagnostic.relocated, tr(config.langue, "Déplacements possibles", "Possible relocations")], [diagnostic.missing, tr(config.langue, "Manquantes", "Missing")], [diagnostic.invalid + diagnostic.unresolved, tr(config.langue, "À vérifier", "To review")], [diagnostic.unreferenced, tr(config.langue, "Non référencées (candidates)", "Unreferenced candidates")]] as metric}
              <div><strong>{metric[0]}</strong><span>{metric[1]}</span></div>
            {/each}
          </div>
          {#if diagnostic.otherFiles || diagnostic.missingLibraries}
            <p class="aide">{diagnostic.otherFiles} {tr(config.langue, "autres entrées (non analysées ou invalides)", "other entries (unscanned or invalid)")} · {diagnostic.missingLibraries} {tr(config.langue, "plateformes sans fichier bibliothèque (peut être normal)", "platforms without a library file (may be normal)")}</p>
          {/if}
          {#if diagnostic.problemCount > 0}
            <p class="aide">{diagnostic.problemCount} {tr(config.langue, "références à examiner. Les correspondances ne prouvent pas l’identité de l’image.", "references to review. Matches do not prove image identity.")}</p>
            <div class="recovery-filters">
              <label>{tr(config.langue,"Type d’anomalie","Issue type")}
                <select bind:value={diagnosticFilter} onchange={() => diagnosticPage = 0}>
                  <option value="all">{tr(config.langue,"Toutes les anomalies","All issues")}</option>
                  {#each ["missing", "invalid", "unresolved", "relocated"] as status}
                    <option value={status}>{diagnosticLabel(status as RecoveryProblem["status"])}</option>
                  {/each}
                </select>
              </label>
              <label>{tr(config.langue,"Rechercher dans les détails","Search details")}
                <input type="search" bind:value={diagnosticQuery} oninput={() => diagnosticPage = 0} placeholder={tr(config.langue,"Jeu ou plateforme","Game or platform")} />
              </label>
              <button type="button" class="btn-sauvegarde" onclick={() => { diagnosticFilter = "all"; diagnosticQuery = ""; diagnosticPage = 0; }}>{tr(config.langue,"Réinitialiser les filtres","Reset filters")}</button>
            </div>
            <p class="aide" role="status">{filteredIssues.length} / {diagnostic.problems.length} {tr(config.langue,"détails affichables (filtres locaux ; compteurs globaux inchangés)","available details (local filters; global counts unchanged)")}</p>
            <div class="recovery-issues">
              {#each filteredIssues.slice(diagnosticPage * diagnosticPageSize, (diagnosticPage + 1) * diagnosticPageSize) as problem}
                <div class="recovery-issue"><strong>{problem.gameName} · {problem.platform}</strong><span>{diagnosticLabel(problem.status)}</span>{#if problem.candidate}<code>{problem.candidate}</code>{/if}</div>
              {/each}
            </div>
            {#if filteredIssues.length === 0}<p class="aide">{tr(config.langue,"Aucun détail correspondant dans l’échantillon disponible.","No matching detail in the available sample.")}</p>{/if}
            {#if filteredIssues.length > diagnosticPageSize}
              <div class="recovery-pagination">
                <button class="btn-sauvegarde" disabled={diagnosticPage === 0} onclick={() => diagnosticPage--}>{tr(config.langue, "Précédent", "Previous")}</button>
                <span>{diagnosticPage + 1} / {Math.ceil(filteredIssues.length / diagnosticPageSize)}</span>
                <button class="btn-sauvegarde" disabled={(diagnosticPage + 1) * diagnosticPageSize >= filteredIssues.length} onclick={() => diagnosticPage++}>{tr(config.langue, "Suivant", "Next")}</button>
              </div>
            {/if}
            {#if diagnostic.problemCount > diagnostic.problems.length}<p class="aide">{tr(config.langue, "Détail limité aux 200 premières références ; les compteurs restent globaux.", "Details limited to the first 200 references; counts remain global.")}</p>{/if}
          {/if}
          <p class="aide">{tr(config.langue, "Après sauvegarde, ouvre la fiche du jeu et sélectionne manuellement la bonne image locale. Ne supprime pas les candidates non référencées sur la seule foi de ce rapport. Relance l’analyse après modification.", "After backing up, open the game details and manually select the correct local image. Do not delete unreferenced candidates based solely on this report. Scan again after changes.")}</p>
        {/if}
        </div>
      </details>

      <div class="carte-reglage zone-danger surface-wide">
        <p class="eyebrow danger">⚠️ {tr(config.langue, "Zone de danger", "Danger zone")}</p>
        <p class="aide">
          {tr(config.langue,
            "Supprime toutes les données de GameDraw : jeux, plateformes, historique, succès, réglages et jaquettes téléchargées. Cette action est irréversible — exporte une sauvegarde avant si nécessaire.",
            "Deletes all GameDraw data: games, platforms, history, achievements, settings and downloaded covers. This cannot be undone — export a backup first if needed."
          )}
        </p>
        <button class="btn-danger" disabled={backupCheckBusy || diagnosticEnCours || restaurationEnCours || sauvegardeEnCours || suppressionEnCours} onclick={() => { confirmationSuppression = true; saisieSuppression = ""; messageDonnees = null; }}>
          <Trash2 size={15} strokeWidth={2.2} />
          {tr(config.langue, "Supprimer toutes les données…", "Delete all data…")}
        </button>

      </div>
      </div>
    {:else if categorie === "misesajour"}
      <GithubUpdatesView {config} {onConfigChange} {confirmer} {canPrepareUpdate} {discoveredUpdate} />
    {:else if categorie === "apropos"}
      <div class="carte-reglage carte-apropos" data-settings-wide>
        <div class="apropos-entete">
          <div class="apropos-logo">🎲</div>
          <div>
            <p class="apropos-nom">{APP_NAME}</p>
            <p class="apropos-version">{tr(config.langue, "Version", "Version")} {APP_VERSION} · {APP_BUILD}</p>
          </div>
        </div>
        <p class="aide apropos-description">
          {tr(config.langue, "Application locale de tirage et de gestion de bibliothèque de jeux vidéo, conçue pour Windows.", "Local-first game drawing and video game library management app designed for Windows.")}
        </p>
      </div>

      <div class="carte-reglage" data-settings-wide>
        <p class="eyebrow">{tr(config.langue, "Retours et suggestions", "Feedback and suggestions")}</p>
        <button type="button" class="gd-empty-action" onclick={() => void openUrl("https://github.com/FaboulousSan/GameDraw/issues").catch(() => {})}>{tr(config.langue, "Signaler un problème sur GitHub", "Report an issue on GitHub")}</button>
      </div>
      <div class="carte-reglage" data-settings-wide>
        <p class="eyebrow">{tr(config.langue, "Historique des versions", "Release history")}</p>
        <button type="button" class="gd-empty-action" onclick={openReleaseHistory}>
          {tr(config.langue, "Voir les nouveautés sur GitHub", "View release notes on GitHub")} ↗
        </button>
        {#if releaseLinkFailed}
          <p role="status" class="aide">{tr(config.langue, "Ouverture impossible. Copiez ce lien dans votre navigateur.", "Could not open GitHub. Copy this link into your browser.")}</p>
          <code class="release-address">{releaseHistoryUrl}</code>
        {/if}
      </div>

      <div class="carte-reglage">
        <p class="eyebrow"><Languages size={15} strokeWidth={2.2} /> {tr(config.langue, "Langue de l’interface", "Interface language")}</p>
        <div class="choix-langue" role="group" aria-label={tr(config.langue, "Langue de l’interface", "Interface language")}>
          <button class="btn-langue" class:active={config.langue === "fr"} onclick={() => onConfigChange({ ...config, langue: "fr" })}>🇫🇷 Français</button>
          <button class="btn-langue" class:active={config.langue === "en"} onclick={() => onConfigChange({ ...config, langue: "en" })}>🇬🇧 English</button>
        </div>
        <p class="aide">{tr(config.langue, "Le choix est enregistré automatiquement dans la configuration locale.", "Your choice is automatically saved in the local configuration.")}</p>
      </div>

      <div class="carte-reglage">
        <p class="eyebrow">{tr(config.langue, "Créateur", "Creator")}</p>
        <p class="credit-createur">{APP_CREATOR}</p>
        <p class="aide">{config.langue === "en" ? APP_COPYRIGHT_EN : APP_COPYRIGHT}</p>
        <h3 class="settings-section-title">{tr(config.langue,"Contributeurs et retours utilisateurs","Contributors and user feedback")}</h3>
        <p><strong>Oll-PC</strong> · {tr(config.langue,"Tests et retours d’expérience GitHub","Testing and GitHub feedback")}</p>
      </div>

      <div class="carte-reglage">
        <p class="eyebrow">{tr(config.langue, "Technologies", "Technology")}</p>
        <p class="aide">Tauri 2 · Rust · Svelte 5 · TypeScript</p>
        <p class="aide">{tr(config.langue, "Données locales, sans télémétrie intégrée.", "Local data, with no built-in telemetry.")}</p>
      </div>
    {/if}
  </div>
</section>

{#if restaurationCommit || restaurationTerminee || recoveryRequired}
  <dialog class="gd-delete-dialog gd-delete-overlay" use:dataModal={() => {}} aria-labelledby="gd-restore-title" aria-describedby="gd-restore-message">
    {#if restaurationCommit}
      <div class="gd-delete-emblem"><ShieldAlert size={30}/></div>
      <h2 id="gd-restore-title">{tr(config.langue,"Restauration en cours","Restoring data")}</h2>
      <p id="gd-restore-message" role="status">{tr(config.langue,"Contrôle de l’archive et remplacement sécurisé. Ne ferme pas GameDraw.","Checking the archive and safely replacing data. Do not close GameDraw.")}</p>
    {:else if recoveryRequired}
      <div class="gd-delete-emblem"><ShieldAlert size={30}/></div>
      <h2 id="gd-restore-title">{tr(config.langue,"Opération non confirmée","Operation not confirmed")}</h2>
      <p id="gd-restore-message" role="alert">{messageDonnees}</p>
      {#if erreurFermeture}<p class="aide-danger" role="alert">{erreurFermeture}</p>{/if}
      <button class="gd-delete-primary" disabled={closingRecovery} onclick={fermerApresRestauration}><DoorOpen size={16}/> {tr(config.langue,"Fermer GameDraw maintenant","Close GameDraw now")}</button>
    {:else}
      <div class="gd-delete-emblem gd-delete-success"><svg class="data-success-ring" viewBox="0 0 64 64" aria-hidden="true" use:drawResultMotion={true}><circle cx="32" cy="32" r="29" fill="none" stroke="currentColor" stroke-dasharray="3 5"/><circle cx="32" cy="32" r="25" fill="none" stroke="currentColor" pathLength="1" stroke-dasharray="1" stroke-dashoffset="0" data-result-ring/></svg><CheckCircle2 size={30} /></div>
      <h2 id="gd-restore-title">{tr(config.langue, "Restauration vérifiée", "Restore validated")}</h2>
      <p id="gd-restore-message">{messageDonnees}</p>
      <div class="gd-delete-warning"><ShieldAlert size={17}/>{tr(config.langue, "Pour éviter tout écrasement depuis l'ancienne session, quitte complètement GameDraw avant de reprendre.", "To avoid writes from the previous session, fully exit GameDraw before continuing.")}</div>
      {#if erreurFermeture}<p class="aide-danger" role="alert">{erreurFermeture}</p>{/if}
      <button class="gd-delete-primary" disabled={closingRecovery} onclick={fermerApresRestauration}><DoorOpen size={16} /> {tr(config.langue, "Fermer GameDraw maintenant", "Close GameDraw now")}</button>
    {/if}
  </dialog>
{/if}

{#if confirmationSuppression || suppressionTerminee}
  <dialog class="gd-delete-dialog gd-delete-overlay" use:dataModal={cancelDeletion} aria-labelledby="gd-delete-title" aria-describedby="gd-delete-message">
      {#if suppressionTerminee}
        <div class="gd-delete-emblem gd-delete-success"><svg class="data-success-ring" viewBox="0 0 64 64" aria-hidden="true" use:drawResultMotion={true}><circle cx="32" cy="32" r="29" fill="none" stroke="currentColor" stroke-dasharray="3 5"/><circle cx="32" cy="32" r="25" fill="none" stroke="currentColor" pathLength="1" stroke-dasharray="1" stroke-dashoffset="0" data-result-ring/></svg><CheckCircle2 size={30} /></div>
        <h2 id="gd-delete-title">{tr(config.langue, "Ménage de boss final réussi !", "Final-boss cleanup complete!")}</h2>
        <p id="gd-delete-message">{messageDonnees}</p>
        <div class="gd-delete-warning"><DoorOpen size={17}/>{tr(config.langue, "Ferme complètement GameDraw avant de le relancer. Ne continue pas à modifier les réglages.", "Fully close GameDraw before reopening. Do not edit settings until restart.")}</div>
        {#if erreurFermeture}<p class="aide-danger" role="alert">{erreurFermeture}</p>{/if}
        <button class="gd-delete-primary" disabled={closingRecovery} onclick={fermerApresSuppression}><DoorOpen size={16} /> {tr(config.langue, "Fermer GameDraw maintenant", "Close GameDraw now")}</button>
      {:else}
        <div class="gd-delete-emblem"><ShieldAlert size={30}/></div>
        <h2 id="gd-delete-title">{tr(config.langue, "Attention, bouton nucléaire !", "Warning, nuclear button!")}</h2>
        <p id="gd-delete-message">{tr(config.langue,
          "Ton backlog est sur le point de rejoindre le royaume des sauvegardes perdues. Pas de New Game+ pour tes données : cette suppression est définitive.",
          "Your backlog is about to enter the realm of lost saves. No New Game+ for your data: this deletion is permanent.")}</p>
        <div class="gd-delete-warning"><ShieldAlert size={17}/>{tr(config.langue, "Une sauvegarde est vivement recommandée. Après suppression, ferme et relance GameDraw.", "A backup is strongly recommended. After deletion, close and reopen GameDraw.")}</div>
        <label for="gd-delete-word">{tr(config.langue, "Pour confirmer, tape SUPPRIMER :", "To confirm, type SUPPRIMER:")}</label>
        <input id="gd-delete-word" class="gd-delete-input" type="text" placeholder="SUPPRIMER" autocomplete="off" disabled={suppressionEnCours} bind:value={saisieSuppression}/>
        {#if messageDonnees}<p class="gd-delete-error" role="alert">{messageDonnees}</p>{/if}
        <div class="gd-delete-actions">
          <button class="gd-delete-secondary" onclick={cancelDeletion} disabled={suppressionEnCours}>{tr(config.langue, "Non, je tiens à mes jeux !", "No, I love my games!")}</button>
          <button class="gd-delete-primary" disabled={saisieSuppression.trim().toUpperCase() !== "SUPPRIMER" || suppressionEnCours} onclick={supprimerToutesDonnees}>
            {#if suppressionEnCours}<Loader2 size={16} class="spin" />{:else}<Trash2 size={16}/>{/if}
            {tr(config.langue, "Supprimer définitivement", "Delete permanently")}
          </button>
        </div>
      {/if}
  </dialog>
{/if}

<style>
  .carte-reglage.settings-disclosure { display:block; }
  .settings-disclosure > summary { cursor:pointer; font-weight:650; color:var(--text); overflow-wrap:anywhere; }
  .settings-disclosure > summary:focus-visible { outline:2px solid var(--accent); outline-offset:3px; border-radius:4px; }
  .settings-disclosure-body { display:grid; gap:12px; min-width:0; margin-top:12px; }
  .advanced-draw > summary { cursor:pointer; font-weight:650; color:var(--text); }
  .advanced-draw > .carte-reglage { margin-top:12px; min-width:0; }
  .health-overview { display:grid; gap:5px; border:1px solid var(--border); border-radius:10px; padding:10px 12px; background:var(--input); }
  .health-overview small { color:var(--muted); line-height:1.45; }
  .health-share { border:1px solid var(--border); border-radius:10px; padding:10px 12px; }
  .health-share summary { cursor:pointer; font-weight:600; }
  .health-share textarea { display:block; box-sizing:border-box; width:100%; margin:8px 0; resize:vertical; font-family:monospace; color:var(--text); background:var(--input); border:1px solid var(--border); border-radius:6px; padding:8px; }

  .fx-budget-panel { display:grid; gap:10px; padding:14px; margin-block:12px; border:1px solid var(--border); border-radius:var(--radius-sm); background:var(--card); }
  .fx-budget-panel select { min-width:0; width:100%; min-height:36px; }
  .fx-budget-panel select:focus-visible { outline:2px solid var(--accent); outline-offset:2px; }
  .fx-budget-metrics { display:flex; flex-wrap:wrap; gap:8px; font-variant-numeric:tabular-nums; }
  .fx-budget-metrics span { border:1px solid var(--border); border-radius:6px; padding:4px 8px; color:var(--text); }
  @media (forced-colors: active) { .fx-budget-panel, .fx-budget-metrics span { border-color:CanvasText; } .fx-budget-panel select:focus-visible { outline-color:Highlight; } }


  /* B21: balanced seasonal panels, sized by available content. */
  .gd-christmas-panels { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,340px),1fr)); gap:var(--space-3); align-items:start; margin-block:var(--space-3); min-width:0; }
  .gd-seasonal-icons, .gd-christmas-decoration { padding:var(--space-3); border:1px solid var(--border); border-radius:12px; min-width:0; overflow-wrap:anywhere; background:var(--gd-material-panel,var(--surface-2,var(--card))); }
  .gd-christmas-panels .ligne-toggle { min-height:44px; padding-block:5px; }
  .gd-christmas-panels .ligne-toggle + .ligne-toggle { border-top:1px solid var(--border); }
  .gd-seasonal-icons .btn-secondaire { display:flex; align-items:center; justify-content:center; width:100%; min-height:44px; margin-top:10px; padding:8px 14px; max-width:100%; white-space:normal; overflow-wrap:anywhere; font:inherit; font-weight:600; color:var(--text); background:var(--gd-material-panel,var(--surface-2,var(--card))); border:1px solid var(--studio-outline,var(--border)); border-radius:var(--radius-sm,9px); cursor:pointer; }
  .gd-seasonal-icons .btn-secondaire:hover { border-color:var(--accent); }
  .gd-seasonal-icons .btn-secondaire:focus-visible { outline:2px solid var(--accent); outline-offset:2px; }
  @media(forced-colors:active) { .gd-seasonal-icons .btn-secondaire { background:ButtonFace; color:ButtonText; border-color:ButtonText; } .gd-seasonal-icons .btn-secondaire:focus-visible { outline-color:Highlight; } }
  @media(forced-colors:active) { .gd-seasonal-icons,.gd-christmas-decoration,.gd-christmas-panels .ligne-toggle + .ligne-toggle { border-color:CanvasText; } }
  .gd-seasonal-icon-preview { display:flex; flex-wrap:wrap; gap:12px; margin-block:8px; }
  .gd-seasonal-icon-preview img { border-radius:12px; background:var(--surface); object-fit:contain; }
  .gd-garland-choice { display:grid; gap:8px; min-width:0; margin-top:12px; padding:10px; border:1px solid var(--border); border-radius:10px; background:var(--input); }
  .gd-garland-choice .aide { margin:0; }
  .gd-garland-controls { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,140px),1fr)); gap:8px; min-width:0; }
  .gd-garland-controls > div { min-width:0; }
  .gd-garland-brightness { grid-column:1/-1; display:grid; gap:5px; }
  .gd-garland-brightness-heading,.gd-garland-brightness-scale { display:flex; justify-content:space-between; align-items:center; gap:12px; font-size:.8rem; color:var(--muted); }
  .gd-garland-brightness-heading output { color:var(--text); font-weight:700; font-variant-numeric:tabular-nums; }
  .gd-garland-brightness input { width:100%; min-width:0; accent-color:var(--accent); cursor:pointer; }
  .gd-garland-brightness input:focus-visible { outline:2px solid var(--accent); outline-offset:3px; }
  .gd-garland-label { margin:0 0 5px; font-size:.78rem; font-weight:600; color:var(--text); }
  .gd-garland-summary { display:flex; flex-wrap:wrap; align-items:center; justify-content:space-between; gap:8px; padding:8px; border:1px solid var(--border); border-radius:8px; color:var(--text); font-size:.75rem; }
   .gd-garland-swatches { display:block; width:100%; min-width:0; max-width:320px; height:auto; }
  .gd-garland-reset { display:flex; align-items:center; justify-content:center; gap:6px; min-height:40px; min-width:0; padding:6px 10px; white-space:normal; overflow-wrap:anywhere; color:var(--text); font:inherit; font-size:.78rem; font-weight:600; background:var(--card); border:1px solid var(--border); border-radius:8px; cursor:pointer; }
  .gd-garland-reset svg { flex:none; }
  .gd-garland-reset:not(:disabled):hover { border-color:var(--accent); }
  .gd-garland-reset:focus-visible { outline:2px solid var(--accent); outline-offset:2px; }
  .gd-garland-reset:disabled { opacity:.6; cursor:default; }
  @media(forced-colors:active) { .gd-garland-reset { background:ButtonFace; color:ButtonText; border-color:ButtonText; } .gd-garland-reset:focus-visible { outline-color:Highlight; } .gd-garland-reset:disabled { color:GrayText; opacity:1; } }
  @media(forced-colors:active) { .gd-garland-summary { border-color:CanvasText; } .gd-garland-swatches { display:none; } }
  .gd-christmas-grid { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,240px),1fr)); gap:var(--space-3); }
  .gd-christmas-settings { border-top: 2px solid color-mix(in srgb,#49916b 55%,var(--border)); }
  .carte-apropos {
    background: linear-gradient(135deg, color-mix(in srgb, var(--accent) 12%, var(--surface)), var(--surface));
  }
  .apropos-entete > div:last-child { min-width:0; overflow-wrap:anywhere; }
  .apropos-entete { display: flex; align-items: center; gap: var(--space-3); }
  .apropos-logo {
    width: 52px; height: 52px; display: grid; place-items: center;
    border-radius: 16px; font-size: 28px; background: color-mix(in srgb, var(--accent) 16%, transparent);
    border: 1px solid color-mix(in srgb, var(--accent) 35%, transparent);
  }
  .apropos-nom { margin: 0; font-family: var(--font-display); font-weight: 700; font-size: 1.35rem; }
  .apropos-version { margin: 2px 0 0; color: var(--studio-muted, var(--muted)); font-family: var(--font-mono); font-size: .8rem; }
  .apropos-description { margin-top: var(--space-3); }
  .choix-langue { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--space-2); }
  .btn-langue {
    padding: 10px 12px; border-radius: 10px; border: 1px solid var(--border);
    background: var(--surface-2); color: var(--text); cursor: pointer; font-weight: 650;
  }
  .btn-langue:hover { border-color: color-mix(in srgb, var(--accent) 55%, var(--border)); }
  .btn-langue.active { border-color: var(--accent); background: color-mix(in srgb, var(--accent) 14%, var(--surface-2)); }
  .credit-createur { margin: 0; font-size: 1.05rem; font-weight: 700; color: var(--studio-ink, var(--accent)); }
  .options {
    display: grid;
    grid-template-columns: minmax(0, 194px) minmax(0, 1fr);
    min-width: 0;
    gap: var(--space-3);
    align-items: start;
    width: 100%;
  }
  @media (max-width: 600px) {
    .options {
      grid-template-columns: minmax(0, 1fr);
    }
  }

  .sidebar {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 8px;
    border-radius: var(--radius);
    border: 1px solid color-mix(in srgb, var(--border) 70%, transparent);
    min-width: 0;
    background: var(--gd-material-panel,linear-gradient(160deg, var(--studio-top, var(--card)), var(--studio-bottom, var(--card))));
    box-shadow: inset 0 1px color-mix(in srgb, var(--text) 6%, transparent), 0 6px 18px var(--studio-shadow, #00000029);
  }
  @media (max-width: 600px) { .sidebar { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); } }
  .sidebar-caption { grid-column:1/-1; padding:7px 10px 5px; font-size:.69rem; font-weight:750; text-transform:uppercase; letter-spacing:.075em; color:var(--studio-muted,var(--muted)); }
  .item-sidebar {
    position:relative;
    min-width: 0;
    min-height: 42px;
    overflow-wrap: anywhere;
    display: flex;
    align-items: center;
    gap: 8px;
    background: transparent;
    color: var(--studio-muted, var(--muted));
    border: none;
    border-radius: var(--radius-sm);
    padding: 6px 8px;
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 0.9rem;
    cursor: pointer;
    text-align: left;
    transition: background-color 0.15s ease, color 0.15s ease;
  }
  .item-sidebar :global(svg) { flex-shrink: 0; }
  .settings-nav-icon { display:grid; place-items:center; flex:0 0 28px; height:28px; border-radius:8px; background:var(--input); color:var(--studio-ink,var(--accent)); border:1px solid var(--border); }
  .item-sidebar.active .settings-nav-icon { background:color-mix(in srgb,var(--on-accent) 12%,transparent); color:inherit; border-color:color-mix(in srgb,var(--on-accent) 24%,transparent); }
  .settings-nav-label { flex:1; min-width:0; overflow-wrap:anywhere; }
  .settings-nav-chevron { flex:0 0 12px; height:16px; opacity:0; transition:opacity 150ms ease,transform 150ms ease; transform:translateX(-2px); }
  .item-sidebar.active .settings-nav-chevron,.item-sidebar:hover .settings-nav-chevron,.item-sidebar:focus-visible .settings-nav-chevron { opacity:1; transform:none; }
  .settings-nav-edge { position:absolute; inset:0; border-radius:inherit; overflow:hidden; pointer-events:none; }
  .settings-nav-edge span { position:absolute; inset:0; opacity:0; background:linear-gradient(115deg,transparent 30%,color-mix(in srgb,var(--text) 13%,transparent) 50%,transparent 70%); }
  .item-sidebar.active .settings-nav-edge span { background:linear-gradient(115deg,transparent 30%,color-mix(in srgb,var(--on-accent) 16%,transparent) 50%,transparent 70%); }
  @media(max-width:600px) { .settings-nav-chevron { display:none; } }

  .item-sidebar:hover:not(.active) {
    background: color-mix(in srgb, var(--accent) 12%, transparent);
    color: var(--text);
  }
  .item-sidebar.active {
    background: var(--accent);
    color: var(--on-accent);
    box-shadow: inset 0 1px color-mix(in srgb,var(--on-accent) 15%,transparent), 0 3px 12px color-mix(in srgb, var(--glow) 35%, transparent);
  }

  .contenu {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
  }

  .settings-hero { display:flex; flex-direction:column; gap:12px; min-width:0; padding:clamp(12px,2vw,20px); border-radius:var(--radius); border:1px solid var(--border); background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 8%,transparent),0 8px 24px var(--studio-shadow,#00000029); }
  .settings-hero-copy { display:flex; align-items:center; gap:12px; min-width:0; }
  .settings-hero-emblem { display:grid; place-items:center; position:relative; flex:0 0 54px; height:54px; border-radius:16px; color:var(--studio-ink,var(--accent)); background:radial-gradient(ellipse at 30% 15%,color-mix(in srgb,var(--accent) 18%,var(--card)),var(--input)); }
  .settings-hero-text { min-width:0; overflow-wrap:anywhere; }
  .settings-hero-text .eyebrow { color:var(--studio-muted,var(--muted)); margin:0 0 3px; }
  .settings-hero-text h2 { margin:0 0 4px; font-family:var(--font-display); font-size:clamp(1.12rem,2.4vw,1.5rem); line-height:1.2; color:var(--studio-text,var(--text)); }
  .settings-hero-text p:last-child { color:var(--studio-muted,var(--muted)); margin:0; font-size:.8rem; line-height:1.45; }
  .settings-save-status { min-width:0; display:flex; align-items:center; flex-wrap:wrap; gap:8px; border:1px solid var(--border); border-radius:10px; padding:8px 10px; font-size:.78rem; color:var(--studio-muted,var(--muted)); background:var(--input); overflow-wrap:anywhere; }
  .settings-save-status > span[role="status"] { flex:1; min-width:0; }
  .settings-save-icon { display:grid; place-items:center; flex:0 0 26px; height:26px; border-radius:8px; border:1px solid var(--border); background:var(--card); color:var(--studio-ink,var(--accent)); }
  .settings-save-status.save-error { color:var(--studio-danger-ink,var(--danger)); background:var(--card); border-color:var(--studio-danger-ink,var(--danger)); }
  .settings-save-status[data-state="saved"] { border-color:var(--studio-success-ink,var(--success)); }
  .settings-save-status[data-state="saved"] .settings-save-icon { color:var(--studio-success-ink,var(--success)); border-color:currentColor; background:color-mix(in srgb,var(--success) 10%,var(--card)); }
  .save-error .settings-save-icon { color:inherit; }
  /* Q36 — visible pending state, no spinning or persistent animation. */
  .settings-save-status[data-state="saving"] { border-style:dashed; }
  @media(forced-colors:active) { .settings-save-status[data-state="saved"],.settings-save-status[data-state="saved"] .settings-save-icon { color:CanvasText; border-color:CanvasText; background:Canvas; } }
  .settings-save-retry { font:inherit; font-weight:700; color:inherit; border:1px solid currentColor; border-radius:7px; padding:6px 10px; background:transparent; cursor:pointer; }
  .settings-save-retry:hover { background:color-mix(in srgb,currentColor 8%,transparent); }
  @media(forced-colors:active) { .settings-nav-edge { display:none; } .settings-nav-icon,.settings-hero-emblem,.settings-save-status { border:1px solid CanvasText; } .item-sidebar.active { outline:2px solid Highlight; } }
  @media(prefers-reduced-motion:reduce) { .settings-nav-chevron { transition:none; } }
  .carte-reglage {
    padding: clamp(14px, 2vw, 20px);
    display: flex;
    flex-direction: column;
    gap: 11px;
    width: 100%;
    min-width: 0;
    border-radius: var(--radius);
    border: 1px solid color-mix(in srgb, var(--border) 70%, transparent);
    background: var(--gd-material-panel,linear-gradient(160deg, var(--studio-top, var(--card)), var(--studio-bottom, var(--card))));
    color: var(--studio-text, var(--text));
    box-shadow: var(--gd-material-depth,inset 0 1px color-mix(in srgb, var(--text) 10%, transparent), 0 2px 6px var(--studio-shadow, #00000029), 0 8px 20px var(--studio-shadow, #00000029));
    overflow-wrap: anywhere;
    transition: border-color .2s ease;
  }
  .carte-reglage .eyebrow { color: var(--studio-muted, var(--muted)); }
  .carte-reglage:hover { border-color: color-mix(in srgb, var(--accent) 24%, var(--border)); }

  select,
  input[type="text"],
  input[type="number"],
  input[type="password"] {
    background: color-mix(in srgb, var(--input) 85%, transparent);
    color: var(--text);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 10px 12px;
    font-family: var(--font-body);
    font-size: 0.85rem;
    width: 100%;
    min-width: 0;
  }
  input:focus-visible, select:focus-visible { outline: 2px solid var(--studio-outline, var(--accent)); outline-offset: 1px; }
  input[type="range"] {
    width: 100%;
    accent-color: var(--accent);
  }

  .aide {
    color: var(--studio-muted, var(--muted));
    font-size: 0.76rem;
    margin: 0;
  }

  .ligne-toggle {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    font-size: 0.85rem;
    color: var(--text);
  }

  .zone-apercu {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 9px; margin-top: 4px; min-width: 0;
    padding: 12px; border: 1px solid var(--border); border-radius: var(--radius);
    background: linear-gradient(145deg, var(--studio-top, var(--card)), var(--studio-bottom, var(--input)));
  }
  .preview-head { display:flex; align-items:center; justify-content:space-between; flex-wrap:wrap; gap:8px; min-width:0; }
  .preview-heading { display:flex; align-items:center; gap:7px; color:var(--studio-text,var(--text)); font-weight:700; font-size:.86rem; }
  .preview-heading :global(svg), .preview-idle :global(svg) { color:var(--studio-ink,var(--accent)); flex:none; }
  .preview-status { color:var(--studio-muted,var(--muted)); border:1px solid var(--border); border-radius:999px; padding:4px 9px; font-size:.72rem; }
  .preview-status.running { color:var(--studio-ink,var(--accent)); border-color:var(--studio-outline,var(--accent)); }
  .preview-idle { position:absolute; inset:0; display:flex; flex-direction:column; align-items:center; justify-content:center; gap:10px; padding:12px; text-align:center; font-size:.78rem; color:var(--studio-muted,var(--muted)); pointer-events:none; }
  .scene-apercu {
    position: relative;
    width: 100%;
    min-height: 156px;
    border-radius: var(--radius-sm);
    background: radial-gradient(ellipse at 50% 20%, color-mix(in srgb, var(--accent) 12%, var(--studio-bottom, var(--card))), var(--studio-bottom, var(--card)) 75%);
    border: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
  }
  .canvas-apercu {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
  /* Galerie de sélection (styles d'animation / effets de révélation) —
     sélection temporaire, lecture et application explicites. */
  .famille {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .titre-famille {
    font-size: 0.74rem;
    color: var(--studio-muted, var(--muted));
    margin: 4px 0 0;
    font-weight: 600;
  }

  .galerie {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }
  .vignette {
    background: color-mix(in srgb, var(--input) 80%, transparent);
    color: var(--studio-muted, var(--muted));
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 5px 11px;
    font-family: var(--font-body);
    font-size: 0.78rem;
    cursor: pointer;
    transition: color 0.15s ease, border-color 0.15s ease, background-color 0.15s ease, transform 0.15s ease;
  }
  .vignette:hover:not(:disabled):not(.active) {
    transform: translateY(-1px);
    color: var(--text);
    border-color: color-mix(in srgb, var(--accent) 50%, var(--border));
  }
  .vignette.active {
    background: var(--accent);
    color: var(--on-accent);
    border-color: var(--accent);
    box-shadow: inset 0 1px color-mix(in srgb, var(--on-accent) 15%, transparent);
  }
  .vignette:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .liste-raccourcis {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .ligne-raccourci {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--studio-muted, var(--muted));
    font-size: 0.8rem;
  }
  .ligne-raccourci kbd {
    background: color-mix(in srgb, var(--input) 90%, transparent);
    border: 1px solid var(--border);
    border-bottom-width: 2px;
    border-radius: 4px;
    padding: 1px 7px;
    font-family: var(--font-mono, monospace);
    font-size: 0.74rem;
    color: var(--text);
  }
  .ligne-raccourci span {
    margin-left: 4px;
  }

  .boutons-apercu {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    justify-content: center;
  }
  .btn-apercu {
    display: flex;
    align-items: center;
    gap: 6px;
    background: var(--accent);
    color: var(--on-accent);
    border: 1px solid var(--accent);
    border-radius: var(--radius-sm);
    padding: 8px 16px;
    min-width: 0; max-width: 100%; overflow-wrap: anywhere;
    box-shadow: inset 0 1px color-mix(in srgb, var(--on-accent) 15%, transparent);
    font-family: var(--font-display);
    font-weight: 700;
    font-size: 0.9rem;
    cursor: pointer;
  }
  .btn-apercu.secondaire {
    background: var(--gd-control-off, transparent);
    color: var(--studio-ink, var(--accent));
    border: 1px solid color-mix(in srgb, var(--accent) 50%, transparent);
  }
  .btn-apercu:disabled {
    opacity: 0.6;
    cursor: not-allowed;
  }

  .puces-objectifs {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .puce-objectif {
    display: flex;
    align-items: center;
    gap: 4px;
    background: color-mix(in srgb, var(--accent) 15%, transparent);
    color: var(--text);
    border: 1px solid color-mix(in srgb, var(--accent) 40%, var(--border));
    border-radius: 999px;
    padding: 3px 6px 3px 10px;
    font-size: 0.8rem;
  }
  .puce-objectif button {
    background: transparent;
    border: none;
    color: var(--studio-muted, var(--muted));
    cursor: pointer;
    padding: 2px;
    display: flex;
  }
  .puce-objectif button:hover {
    color: var(--danger);
  }

  .ligne-objectif {
    display: flex;
    gap: 6px;
  }
  .ligne-objectif input {
    flex: 1;
  }
  .ligne-objectif select {
    width: auto;
    flex-shrink: 0;
  }

  .ajout-objectif {
    display: flex;
    gap: 6px;
  }
  .ajout-objectif input {
    flex: 1;
  }
  .ajout-objectif select {
    width: auto;
    flex-shrink: 0;
  }
  .btn-ajout {
    background: color-mix(in srgb, var(--accent) 20%, var(--input));
    color: var(--studio-ink, var(--accent));
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 0 10px;
    cursor: pointer;
    display: flex;
    align-items: center;
  }
  .btn-ajout:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  /* Zone de danger : visuellement distincte du reste pour qu'on ne clique
     pas dedans par inadvertance en parcourant les options. */
  .zone-danger {
    border-color: color-mix(in srgb, var(--danger) 45%, transparent);
    background: linear-gradient(160deg, color-mix(in srgb, var(--danger) 8%, transparent), transparent);
  }
  .eyebrow.danger {
    color: var(--danger);
  }

  .recovery-center { min-width: 0; }
  .recovery-stats { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(130px, 100%), 1fr)); gap: 8px; }
  .recovery-stats > div { display: grid; gap: 3px; padding: 10px; min-width: 0; border: 1px solid var(--border); border-radius: var(--radius-sm); }
  .recovery-stats strong { font-size: 1.4rem; font-variant-numeric: tabular-nums; color: var(--accent); }
  .recovery-stats span, .recovery-issue span { font-size: .8rem; color: var(--studio-muted, var(--muted)); overflow-wrap: anywhere; }
  .recovery-issues { display: grid; gap: 6px; }
  .recovery-issue { display: grid; gap: 4px; padding: 8px 10px; border: 1px solid var(--border); border-radius: var(--radius-sm); overflow-wrap: anywhere; min-width: 0; }
  .recovery-issue code { font-size: .75rem; white-space: pre-wrap; overflow-wrap: anywhere; }
  .recovery-filters { display: flex; flex-wrap: wrap; align-items: end; gap: 8px; }
  .recovery-filters label { flex: 1 1 180px; display: grid; gap: 5px; font-size: .8rem; min-width: 0; }
  .recovery-filters :is(select,input) { width: 100%; box-sizing: border-box; min-height: 36px; border: 1px solid var(--border); border-radius: var(--radius-sm); background: var(--input); color: var(--text); padding: 6px 9px; font: inherit; }
  .recovery-filters :is(select,input,button):focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
  .recovery-pagination { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }

  .aide-danger {
    color: var(--danger);
    font-size: 0.82rem;
    margin: 0;
  }
  .btn-danger {
    display: flex;
    align-items: center;
    gap: 6px;
    background: var(--danger);
    color: var(--studio-on-danger, #fff);
    border: none;
    border-radius: var(--radius-sm);
    padding: 8px 14px;
    font-family: var(--font-display);
    font-weight: 700;
    font-size: 0.85rem;
    cursor: pointer;
  }
  .btn-danger:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }

  .btn-sgdb-action {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    padding: 8px 12px;
    border: 1px solid color-mix(in srgb, var(--accent) 50%, var(--border));
    border-radius: var(--radius-sm);
    color: var(--text);
    background: var(--gd-control-off, color-mix(in srgb, var(--accent) 13%, var(--input)));
    cursor: pointer;
    align-self: flex-start;
    font-size: .81rem;
  }
  .btn-sgdb-action:hover:not(:disabled) { background: var(--gd-control-off, color-mix(in srgb, var(--accent) 25%, var(--input))); }
  @media (forced-colors:active) {
    .btn-sgdb-action { background:ButtonFace; color:ButtonText; border-color:ButtonText; }
    .btn-sgdb-action:disabled { color:GrayText; border-style:dashed; }
    .btn-sgdb-action:focus-visible { outline:2px solid Highlight; }
    .btn-sgdb-action:hover:not(:disabled) { background:ButtonFace; }
  }

  .btn-effacer {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    background: transparent;
    border: 1px solid color-mix(in srgb, var(--danger) 50%, var(--border));
    color: var(--danger);
    border-radius: var(--radius-sm);
    padding: 8px 12px;
    font-family: var(--font-body);
    font-size: 0.82rem;
    cursor: pointer;
    align-self: flex-start;
  }
  .btn-effacer:hover {
    background: color-mix(in srgb, var(--danger) 12%, transparent);
  }

  .choix-icone-fenetre {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 10px;
  }
  .option-icone-fenetre {
    min-width: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    background: color-mix(in srgb, var(--input) 80%, transparent);
    color: var(--text);
    border: 1px solid var(--border);
    font-family: var(--font-body);
    font-size: 0.85rem;
    padding: 12px;
    border-radius: var(--radius-sm);
    cursor: pointer;
    transition: border-color 0.15s ease, background-color 0.15s ease;
  }
  .option-icone-fenetre img {
    display: block;
    max-width: 100%;
    object-fit: contain;
    filter: drop-shadow(0 3px 7px #0004);
  }
  .option-icone-fenetre small { color: var(--studio-muted, var(--muted)); }
  .option-icone-fenetre:hover { border-color: var(--accent); }
  .option-icone-fenetre.active {
    background: color-mix(in srgb, var(--accent) 13%, var(--input));
    border-color: var(--accent);
  }
  @media (max-width: 440px) {
    .choix-icone-fenetre { grid-template-columns: 1fr 1fr; }
    .option-icone-fenetre { padding: 7px; }
    .option-icone-fenetre img { width: 56px; height: 56px; }
  }

  .liste-statuts {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .ligne-statut {
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 4px 0;
  }
  .pastille-couleur {
    width: 16px;
    height: 16px;
    border-radius: 50%;
    flex-shrink: 0;
  }
  .pastille-couleur-input {
    width: 22px;
    height: 22px;
    padding: 0;
    border: 1px solid var(--border);
    border-radius: 50%;
    background: none;
    cursor: pointer;
    flex-shrink: 0;
  }
  .label-statut {
    min-width: 0;
    overflow-wrap: anywhere;
    flex: 1;
    font-size: 0.85rem;
    color: var(--text);
  }
  .puce-integre {
    background: color-mix(in srgb, var(--input) 90%, transparent);
    color: var(--studio-muted, var(--muted));
    font-size: 0.68rem;
    padding: 2px 7px;
    border-radius: 999px;
  }
  .btn-icone {
    background: transparent;
    border: none;
    color: var(--studio-muted, var(--muted));
    cursor: pointer;
    padding: 4px;
    border-radius: 6px;
    display: flex;
  }
  .btn-icone:hover:not(:disabled) {
    color: var(--text);
    background: color-mix(in srgb, var(--input) 80%, transparent);
  }
  .btn-icone.danger:hover:not(:disabled) {
    color: var(--danger);
  }
  .btn-icone:disabled {
    opacity: 0.3;
    cursor: not-allowed;
  }

  .ajout-statut {
    display: flex;
    gap: 6px;
    align-items: center;
  }
  .ajout-statut input[type="text"] {
    flex: 1;
  }
  .ajout-statut input[type="color"] {
    width: 32px;
    height: 32px;
    padding: 0;
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    background: none;
    cursor: pointer;
    flex-shrink: 0;
  }

  .aide-danger {
    color: var(--danger);
  }

  .btn-sauvegarde,
  .btn-restaurer {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    border-radius: var(--radius-sm);
    padding: 8px 14px;
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 0.9rem;
    cursor: pointer;
    align-self: flex-start;
  }
  .btn-sauvegarde {
    background: var(--accent);
    color: var(--on-accent);
    border: none;
  }
  .btn-restaurer {
    background: transparent;
    border: 1px solid color-mix(in srgb, var(--danger) 50%, var(--border));
    color: var(--danger);
  }
  .btn-restaurer:hover:not(:disabled) {
    background: color-mix(in srgb, var(--danger) 12%, transparent);
  }
  .btn-sauvegarde:disabled,
  .btn-restaurer:disabled {
    opacity: 0.6;
    cursor: not-allowed;
  }

  .message-donnees {
    color: var(--studio-muted, var(--muted));
    font-size: 0.8rem;
    margin: 0;
  }

  :global(.spin) {
    animation: spin 0.6s linear infinite;
  }
  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  .gd-delete-overlay { position: fixed; inset: 0; z-index: 1200; background: rgba(5, 6, 17, .78); display: grid; place-items: center; padding: 18px; animation: gd-overlay-in .2s ease-out; }
  .gd-delete-dialog { width: min(480px, 100%); max-height: min(calc(100dvh - 36px), 740px); min-width: 0; overflow-wrap: anywhere; overflow-y: auto; display: flex; flex-direction: column; align-items: stretch; gap: 14px; background: var(--gd-material-panel,linear-gradient(155deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card)))); color: var(--text); padding: clamp(16px,4vw,30px); border-radius: 22px; border: 1px solid color-mix(in srgb,var(--danger) 37%,var(--border)); box-shadow: 0 25px 100px rgba(0,0,0,.53); animation: gd-dialog-in .24s cubic-bezier(.2,1,.3,1); }
  .gd-delete-dialog h2 { color: var(--text); font-family: var(--font-display); margin: 0; font-size: 1.45rem; line-height: 1.2; text-align: center; }
  .gd-delete-dialog p { margin: 0; color: var(--studio-muted, var(--muted)); line-height: 1.6; font-size: .91rem; }
  .gd-delete-emblem { margin: auto; display: grid; place-items: center; width: 62px; height: 62px; color: var(--danger); border: 1px solid color-mix(in srgb,var(--danger) 60%,transparent); border-radius: 19px; background: color-mix(in srgb,var(--danger) 14%,transparent); box-shadow: 0 0 26px color-mix(in srgb,var(--danger) 20%,transparent); }
  .gd-delete-success { color: var(--studio-success-ink,var(--success)); border-color: var(--studio-success-ink,var(--success)); background: var(--input); }
  .gd-delete-dialog label { color: var(--text); font-weight: 700; font-size: .85rem; }
  .gd-delete-input { width: 100%; padding: 12px 14px; background: var(--input); border: 1px solid var(--border); color: var(--text); border-radius: 10px; font-family: var(--font-mono); }
  .gd-delete-dialog .gd-delete-error { color: var(--studio-danger-ink, var(--danger)); font-weight:700; }
  .gd-delete-warning { display: flex; align-items: flex-start; gap: 10px; padding: 12px; background: color-mix(in srgb, var(--warning) 9%, transparent); border: 1px solid color-mix(in srgb, var(--warning) 40%, transparent); border-radius: 12px; font-size: .82rem; color: var(--text); line-height: 1.5; }
  .gd-delete-warning :global(svg) { flex-shrink: 0; color: var(--studio-warning-ink,var(--warning)); }
  .gd-delete-actions { display: flex; flex-wrap: wrap; gap: 10px; }
  .gd-delete-primary, .gd-delete-secondary { display: inline-flex; align-items: center; justify-content: center; gap: 8px; border-radius: 11px; min-height: 42px; padding: 10px 14px; cursor: pointer; font-family: var(--font-display); font-size: .92rem; font-weight: 700; }
  .gd-delete-primary { flex: 1 1 145px; min-width: 0; border: 0; background: var(--danger); color: var(--studio-on-danger, #fff); }
  .gd-delete-secondary { flex: 1 1 145px; min-width: 0; border: 1px solid var(--border); background: var(--input); color: var(--text); }
  .gd-delete-primary:disabled { opacity: .45; cursor: not-allowed; }
  .gd-delete-primary:hover:not(:disabled), .gd-delete-secondary:hover:not(:disabled) { box-shadow: inset 0 0 0 2px color-mix(in srgb, currentColor 25%, transparent); }
  @keyframes gd-overlay-in { from { opacity: 0 } to { opacity: 1 } }
  @keyframes gd-dialog-in { from { transform: translateY(12px) scale(.97); opacity:.5 } to { transform: translateY(0) scale(1); opacity:1 } }
  .options button:focus-visible, .gd-delete-dialog button:focus-visible { outline: 2px solid var(--studio-outline, var(--accent)); outline-offset: 2px; }
  .options button, .gd-delete-dialog button { max-width: 100%; overflow-wrap: anywhere; }
  .ligne-objectif, .ajout-objectif, .ligne-raccourci { flex-wrap: wrap; }
  .ligne-objectif input, .ajout-objectif input { min-width: 70px; }
  .aide-danger, .eyebrow.danger { color: var(--studio-danger-ink, var(--danger)); }
  @media (prefers-reduced-motion: reduce) {
    .gd-delete-overlay, .gd-delete-dialog { animation: none; }
    .item-sidebar, .carte-reglage, .vignette, .option-icone-fenetre { transition: none; }
    .vignette:hover:not(:disabled):not(.active) { transform: none; }
  }
  .data-operation { background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); min-width:0; }
  .data-operation-heading { display:flex; gap:12px; align-items:center; min-width:0; }
  .data-operation-heading > div { min-width:0; overflow-wrap:anywhere; }
  .data-operation-heading .eyebrow, .data-operation-heading .aide { margin:0; }
  .data-operation-icon { display:grid; place-items:center; width:44px; height:44px; flex:none; color:var(--studio-ink,var(--accent)); border-radius:13px; border:1px solid var(--border); background:linear-gradient(145deg,color-mix(in srgb,var(--accent) 15%,var(--card)),var(--card)); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 12%,transparent); }
  .message-donnees { padding:10px 12px; border:1px solid var(--border); border-radius:10px; background:var(--input); color:var(--text); overflow-wrap:anywhere; }
  .message-donnees.data-error { color:var(--studio-danger-ink,var(--danger)); }
  dialog.gd-delete-overlay { position:fixed; inset:0; margin:auto; width:min(480px,calc(100vw - 24px)); max-width:none; max-height:calc(100dvh - 24px); box-sizing:border-box; padding:clamp(16px,4vw,30px); background:linear-gradient(155deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); display:none; }
  dialog.gd-delete-overlay[open] { display:flex; animation:gd-dialog-in .24s cubic-bezier(.2,1,.3,1); }
  dialog.gd-delete-overlay::backdrop { background:rgba(5,6,17,.78); }
  .gd-delete-emblem { position:relative; flex:none; }
  .data-success-ring { position:absolute; inset:0; width:100%; height:100%; opacity:.65; pointer-events:none; }
  @media (prefers-reduced-motion:reduce), (forced-colors:active) { dialog.gd-delete-overlay[open] { animation:none; } .data-success-ring { display:none; } }
  @media (forced-colors:active) { .data-operation-icon, .message-donnees, dialog.gd-delete-overlay { border-color:CanvasText; } }

  /* T8O — Crystal Motion Studio. Decoration only; the engine owns its stage. */
  .motion-studio { display:grid; gap:12px; min-width:0; }
  .motion-section-head { display:flex; flex-wrap:wrap; align-items:center; justify-content:space-between; gap:8px; padding-top:9px; border-top:1px solid var(--border); min-width:0; }
  .motion-section-head .eyebrow { margin:0; }
  .motion-current, .motion-family-count { color:var(--studio-ink,var(--accent)); border:1px solid var(--studio-outline,var(--accent)); border-radius:8px; background:var(--studio-bottom,var(--card)); padding:4px 8px; font-size:.75rem; font-weight:700; overflow-wrap:anywhere; max-width:100%; }
  .motion-family-grid { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,290px),1fr)); gap:9px; min-width:0; }
  .motion-family { min-width:0; gap:8px; padding:10px; border:1px solid var(--border); border-radius:12px; background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 13%,transparent),0 3px 8px var(--studio-shadow,#00000029); }
  .motion-family .titre-famille { display:flex; justify-content:space-between; align-items:center; gap:8px; margin:0; color:var(--studio-text,var(--text)); }
  .motion-family-count { flex:none; padding:2px 6px; font-variant-numeric:tabular-nums; }
  .motion-gallery { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,125px),1fr)); gap:7px; }
  .motion-gallery .vignette { display:flex; align-items:center; justify-content:space-between; gap:5px; text-align:start; min-width:0; min-height:40px; padding:7px 8px; background:linear-gradient(160deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); color:var(--studio-text,var(--text)); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 12%,transparent),0 2px 4px var(--studio-shadow,#00000029); transition:border-color 150ms ease,transform 150ms ease; }
  .motion-choice-label { min-width:0; overflow-wrap:anywhere; }
  .motion-choice-check { flex:none; opacity:0; }
  .motion-gallery .vignette.active { color:var(--on-accent); background:var(--accent); border-color:var(--accent); box-shadow:inset 0 0 0 1px color-mix(in srgb,var(--on-accent) 45%,transparent); }
  .motion-gallery .vignette.active .motion-choice-check { opacity:1; }
  .motion-gallery .vignette:hover:not(:disabled):not(.active) { transform:none; color:var(--studio-text,var(--text)); border-color:var(--studio-outline,var(--accent)); }
  .motion-gallery .vignette:disabled, .motion-studio .btn-apercu:disabled { opacity:1; border-style:dashed; transform:none; cursor:not-allowed; }
  .motion-studio .zone-apercu { gap:12px; padding:clamp(10px,2vw,16px); border-radius:16px; box-shadow:inset 0 1px color-mix(in srgb,var(--text) 14%,transparent),0 6px 16px var(--studio-shadow,#00000029); }
  .motion-studio .preview-heading { gap:10px; min-width:0; }
  .motion-emblem { width:42px; height:42px; flex:none; position:relative; display:grid; place-items:center; border:1px solid var(--studio-outline,var(--accent)); border-radius:13px; background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 18%,transparent); }
  .motion-studio .preview-status { background:var(--studio-bottom,var(--card)); color:var(--studio-muted,var(--muted)); border-radius:8px; }
  .motion-studio .preview-status.running { color:var(--studio-ink,var(--accent)); border-color:var(--studio-outline,var(--accent)); }
  .motion-studio .preview-status.preview-failed, .motion-preview-error { color:var(--studio-danger-ink,var(--danger)); border-color:currentColor; }
  .motion-preview-error { border:1px solid currentColor; border-radius:8px; padding:8px; }
  .motion-studio .scene-apercu { min-height:180px; background:var(--studio-bottom,var(--card)); box-shadow:inset 0 0 0 3px color-mix(in srgb,var(--text) 8%,transparent),inset 0 5px 16px var(--studio-shadow,#00000029); }
  .motion-studio .preview-idle { color:var(--studio-muted,var(--muted)); }
  .motion-studio .boutons-apercu { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,180px),1fr)); }
  .motion-studio .btn-apercu { justify-content:center; min-height:40px; transition:border-color 150ms ease,transform 150ms ease; }
  .motion-studio .btn-apercu :global(svg) { flex:none; }
  .motion-studio .btn-apercu.secondaire { background:var(--gd-control-off,linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card)))); color:var(--studio-ink,var(--accent)); border-color:var(--studio-outline,var(--accent)); }
  @media (hover:hover) and (pointer:fine) {
    .motion-gallery .vignette:hover:not(:disabled):not(.active), .motion-studio .btn-apercu:hover:not(:disabled) { transform:translateY(-1px); }
  }
  @media (prefers-reduced-motion:reduce),(forced-colors:active) {
    .motion-gallery .vignette,.motion-studio .btn-apercu { transition:none; }
    .motion-gallery .vignette:hover:not(:disabled):not(.active),.motion-studio .btn-apercu:hover:not(:disabled) { transform:none; }
  }
  @media (forced-colors:active) {
    .motion-family,.motion-emblem,.motion-studio .zone-apercu,.motion-studio .scene-apercu,.motion-current,.motion-family-count,.motion-studio .preview-status { background:Canvas; color:CanvasText; border:1px solid CanvasText; box-shadow:none; }
    .motion-gallery .vignette,.motion-studio .btn-apercu,.motion-studio .btn-apercu.secondaire { background:ButtonFace; color:ButtonText; border:1px solid ButtonText; box-shadow:none; }
    .motion-gallery .vignette.active { outline:2px solid Highlight; outline-offset:-3px; }
    .motion-gallery .vignette:disabled,.motion-studio .btn-apercu:disabled { border-style:dashed; color:GrayText; }
    .motion-gallery .vignette:focus-visible,.motion-studio .btn-apercu:focus-visible { outline:2px solid Highlight; outline-offset:2px; }
  }

  /* T8P — Crystal Harmony. Static depth, native controls and truthful state. */
  .harmony-gallery { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,140px),1fr)); gap:8px; }
  .harmony-gallery .vignette { display:flex; align-items:center; justify-content:space-between; gap:8px; min-height:40px; min-width:0; text-align:start; }
  .harmony-gallery .vignette, .option-icone-fenetre, .ligne-statut, .ligne-statut .btn-icone, .ajout-statut .btn-ajout { background:linear-gradient(155deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); color:var(--studio-text,var(--text)); border:1px solid var(--border); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 13%,transparent),0 2px 6px var(--studio-shadow,#00000029); }
  .harmony-gallery .vignette, .option-icone-fenetre, .ligne-statut .btn-icone, .ajout-statut .btn-ajout { transition:border-color 150ms ease,box-shadow 150ms ease; }
  .harmony-gallery .vignette span { min-width:0; overflow-wrap:anywhere; }
  .harmony-check { flex:none; opacity:0; pointer-events:none; }
  .harmony-gallery .vignette.active { background:var(--accent); color:var(--on-accent); border-color:var(--accent); box-shadow:inset 0 0 0 1px color-mix(in srgb,var(--on-accent) 45%,transparent); }
  .harmony-gallery .vignette.active .harmony-check,.option-icone-fenetre.active .harmony-check { opacity:1; }
  .harmony-gallery .vignette:hover:not(:disabled):not(.active) { transform:none; color:var(--studio-text,var(--text)); border-color:var(--studio-outline,var(--accent)); }
  .choix-icone-fenetre { grid-template-columns:repeat(auto-fit,minmax(min(100%,125px),1fr)); }
  .option-icone-fenetre { position:relative; gap:8px; padding:10px; }
  .option-icone-fenetre .harmony-check { order:-1; align-self:flex-end; color:var(--studio-ink,var(--accent)); }
  .option-icone-fenetre.active { background:linear-gradient(155deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); border-color:var(--studio-outline,var(--accent)); box-shadow:inset 0 0 0 1px var(--studio-outline,var(--accent)),0 3px 8px var(--studio-shadow,#00000029); }
  .harmony-icon-stage { display:grid; place-items:center; width:100%; min-height:94px; border-radius:10px; background:linear-gradient(145deg,#8b97a8,#586578); box-shadow:inset 0 1px #ffffff42,inset 0 -3px 8px #00000029; }
  .harmony-icon-stage img { filter:none; }
  .ligne-statut { border-radius:12px; padding:8px; gap:8px; }
  .ligne-statut.status-hidden { border-style:dashed; }
  .harmony-status-copy { flex:1; min-width:0; display:grid; gap:5px; }
  .harmony-status-meta { display:flex; flex-wrap:wrap; gap:4px; align-items:center; }
  .harmony-visibility,.puce-integre { background:var(--studio-bottom,var(--card)); color:var(--studio-muted,var(--muted)); border:1px solid var(--border); border-radius:6px; padding:2px 5px; font-size:.7rem; }
  .ligne-statut .label-statut { color:var(--studio-text,var(--text)); }
  .ligne-statut .pastille-couleur,.ligne-statut .pastille-couleur-input { width:28px; height:28px; border:1px solid var(--studio-outline,var(--accent)); box-shadow:inset 0 0 0 2px var(--studio-bottom,var(--card)); }
  .ligne-statut .btn-icone,.ajout-statut .btn-ajout { min-width:36px; min-height:36px; flex:none; justify-content:center; align-items:center; border-radius:9px; }
  .ligne-statut .btn-icone.danger { color:var(--studio-danger-ink,var(--danger)); }
  .ligne-statut .btn-icone:hover:not(:disabled),.ajout-statut .btn-ajout:hover:not(:disabled) { background:var(--studio-bottom,var(--card)); color:var(--studio-text,var(--text)); border-color:var(--studio-outline,var(--accent)); }
  .ligne-statut .btn-icone.danger:hover:not(:disabled) { color:var(--studio-danger-ink,var(--danger)); }
  .ligne-statut .btn-icone:disabled,.ajout-statut .btn-ajout:disabled { opacity:1; border-style:dashed; cursor:not-allowed; color:var(--studio-muted,var(--muted)); }
  .ajout-statut input[type="text"] { min-height:40px; background:var(--studio-bottom,var(--card)); color:var(--studio-text,var(--text)); box-shadow:inset 0 2px 5px var(--studio-shadow,#00000029); }
  .ajout-statut input[type="text"]::placeholder { color:var(--studio-muted,var(--muted)); opacity:1; }
  @media (max-width:380px) { .ligne-statut { gap:5px; padding:6px; } .ligne-statut .btn-icone { min-width:32px; } }
  @media (prefers-reduced-motion:reduce),(forced-colors:active) { .harmony-gallery .vignette,.option-icone-fenetre,.ligne-statut .btn-icone,.ajout-statut .btn-ajout { transition:none; } }
  @media (forced-colors:active) {
    .harmony-gallery .vignette,.option-icone-fenetre,.ligne-statut .btn-icone,.ajout-statut .btn-ajout { background:ButtonFace; color:ButtonText; border-color:ButtonText; box-shadow:none; }
    .ligne-statut,.harmony-visibility,.puce-integre,.harmony-icon-stage { border:1px solid CanvasText; background:Canvas; color:CanvasText; box-shadow:none; }
    .ligne-statut.status-hidden { border-style:dashed; }
    .harmony-gallery .vignette.active,.option-icone-fenetre.active { outline:2px solid Highlight; outline-offset:-3px; }
    .option-icone-fenetre.active .harmony-check { color:Highlight; }
    .ligne-statut .btn-icone:disabled,.ajout-statut .btn-ajout:disabled { color:GrayText; border-color:GrayText; }
    .harmony-gallery .vignette:focus-visible,.option-icone-fenetre:focus-visible,.ligne-statut .btn-icone:focus-visible,.ajout-statut .btn-ajout:focus-visible { outline:2px solid Highlight; outline-offset:2px; }
  }

  /* A05: responsive settings shell, no size listener or decorative loop. */
  .options { grid-template-columns: minmax(0, clamp(194px, 17vw, 248px)) minmax(0, 1fr); }
  .contenu { width:100%; min-width:0; }
  .settings-hero { background:var(--gd-material-panel, linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card)))); }
  .settings-save-status { flex:0 1 auto; max-width:100%; }
  .settings-key-row { display:flex; flex-wrap:wrap; gap:8px; align-items:center; min-width:0; }
  .settings-key-row input { flex:1 1 140px; width:auto; }
  .settings-key-row button { flex:none; min-height:40px; }
  .ligne-toggle > span { min-width:0; overflow-wrap:anywhere; }
  .ligne-toggle > button { flex-shrink:0; }
  .ligne-objectif input,.ajout-objectif input { flex:1 1 90px; width:auto; max-width:100%; min-width:0; }
  .ligne-objectif select,.ajout-objectif select { max-width:100%; }
  .ajout-objectif .btn-ajout { min-width:40px; min-height:40px; }
  .ajout-statut { flex-wrap:wrap; min-width:0; }
  .ajout-statut input[type="text"] { flex:1 1 120px; width:auto; min-width:0; }
  .puce-objectif { max-width:100%; overflow-wrap:anywhere; }
  .puce-objectif button { flex:none; }
  .harmony-status-copy { flex:1 1 85px; }
  .liste-statuts { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,290px),1fr)); gap:8px; }
  .ligne-statut { flex-wrap:wrap; }
  @media (max-width: 899px) {
    .options { grid-template-columns:minmax(0,1fr); }
    .sidebar { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,150px),1fr)); }
    .settings-nav-chevron { display:none; }
  }
  @media (min-width:1200px) {
    .settings-hero { flex-direction:row; flex-wrap:wrap; align-items:center; justify-content:space-between; }
    .settings-hero-copy { flex:1 1 270px; }
    .contenu:is([data-settings-category="connexion"],[data-settings-category="apropos"],[data-settings-category="apparence"]) { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); align-items:start; }
    .contenu:is([data-settings-category="connexion"],[data-settings-category="apropos"],[data-settings-category="apparence"]) > .settings-hero,
    .contenu > .carte-reglage[data-settings-wide] { grid-column:1/-1; }
  }
  @media (max-width:360px) {
    .sidebar { grid-template-columns:minmax(0,1fr); }
    .settings-hero-emblem { flex-basis:42px; height:42px; }
    .ligne-objectif input,.ajout-objectif input { flex-basis:100%; }
  }
  @media (prefers-reduced-motion:reduce),(forced-colors:active) {
    .item-sidebar,.settings-nav-chevron,.carte-reglage,.vignette { transition:none; transform:none; }
    .vignette:hover:not(:disabled):not(.active) { transform:none; }
  }
  @media (hover:none),(pointer:coarse) { .vignette:hover:not(:disabled):not(.active) { transform:none; } }


  /* B07 — section hierarchy without changing preference handlers. */
  .settings-group-label { grid-column:1/-1; margin:9px 8px 2px; padding-top:8px; border-top:1px solid var(--border); color:var(--studio-muted,var(--muted)); font-size:.72rem; font-weight:700; letter-spacing:.045em; }
  .settings-section-title { margin:0; color:var(--studio-text,var(--text)); font-family:var(--font-display); font-size:clamp(1rem,1.6vw,1.2rem); line-height:1.3; overflow-wrap:anywhere; }
  .preview-result-sample { position:relative; display:grid; justify-items:center; gap:5px; max-width:100%; padding:16px; text-align:center; color:var(--studio-text,var(--text)); pointer-events:none; }
  .preview-result-sample :global(svg) { color:var(--studio-ink,var(--accent)); }
  .preview-result-sample span { color:var(--studio-muted,var(--muted)); font-size:.75rem; }
  .preview-result-sample strong { font-family:var(--font-display); font-size:1.45rem; overflow-wrap:anywhere; }
  @media (min-width:1200px) {
    .contenu[data-settings-category="tirage"] { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); align-items:start; }
    .contenu[data-settings-category="tirage"] > .settings-hero { grid-column:1/-1; }
  }
  @media (forced-colors:active) { .settings-group-label { border-color:CanvasText; color:CanvasText; } .preview-result-sample :global(svg) { color:CanvasText; } }


  /* B08 — a real two-pane studio: no duplicated canvas or JS resize observer. */
  .motion-choices { display:grid; gap:10px; min-width:0; align-content:start; }
  .motion-studio-workbench { align-items:start; }
  .motion-preview-selection { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); gap:6px; min-width:0; }
  .motion-preview-selection span { min-width:0; display:grid; gap:3px; padding:7px 8px; border:1px solid var(--border); border-radius:8px; color:var(--studio-muted,var(--muted)); font-size:.72rem; overflow-wrap:anywhere; }
  .motion-preview-selection strong { color:var(--studio-text,var(--text)); font-size:.78rem; }
  .motion-preview-link { color:var(--studio-ink,var(--accent)); font-size:.8rem; justify-self:start; text-underline-offset:3px; }
  .motion-studio-workbench .zone-apercu { margin:0; scroll-margin-block:64px; }
  .motion-studio-workbench .scene-apercu { background:radial-gradient(ellipse at 50% 24%,color-mix(in srgb,var(--accent) 15%,transparent),transparent 72%),var(--studio-bottom,var(--card)); }
  .motion-studio-workbench .preview-result-sample { border:1px solid color-mix(in srgb,var(--accent) 42%,var(--border)); border-radius:14px; background:var(--gd-material-panel,var(--card)); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 12%,transparent); }
  .motion-studio-workbench .motion-family { box-shadow:inset 0 1px color-mix(in srgb,var(--text) 8%,transparent); }
  .motion-studio-workbench .motion-gallery .vignette:not(.active) { background:var(--gd-control-off,var(--input)); }
  .motion-studio-workbench .motion-gallery .vignette { min-height:44px; }
  .motion-studio-workbench .motion-gallery .vignette::before { content:""; flex:0 0 18px; height:18px; border:1px solid currentColor; border-radius:5px; background:linear-gradient(135deg,transparent 35%,currentColor 36% 42%,transparent 43% 57%,currentColor 58% 64%,transparent 65%); opacity:.65; }
  .motion-studio-workbench [data-motion-kind="reveal"] .vignette::before { display:none; }
  .motion-studio-workbench [data-motion-kind="reveal"] .titre-famille::before { content:""; flex:0 0 14px; height:14px; border:1px solid currentColor; border-radius:50%; opacity:.7; }
  /* B10 — static visual signatures for the six reveal families. */
  .motion-studio-workbench [data-fx-family="0"] .titre-famille::before { border-radius:5px; background:radial-gradient(circle at 25% 24%,currentColor 0 9%,transparent 12%),radial-gradient(circle at 75% 38%,currentColor 0 9%,transparent 12%),radial-gradient(circle at 43% 75%,currentColor 0 9%,transparent 12%); }
  .motion-studio-workbench [data-fx-family="1"] .titre-famille::before { border-radius:5px; background:linear-gradient(125deg,transparent 32%,currentColor 34% 43%,transparent 45% 57%,currentColor 59% 68%,transparent 70%); }
  .motion-studio-workbench [data-fx-family="2"] .titre-famille::before { background:radial-gradient(circle,currentColor 0 12%,transparent 15% 34%,currentColor 36% 41%,transparent 44%); }
  .motion-studio-workbench [data-fx-family="3"] .titre-famille::before { border-radius:70% 8% 70% 8%; background:linear-gradient(135deg,transparent 46%,currentColor 48% 54%,transparent 56%); }
  .motion-studio-workbench [data-fx-family="4"] .titre-famille::before { background:radial-gradient(circle at 34% 28%,currentColor 0 12%,transparent 15%),radial-gradient(circle at 70% 72%,currentColor 0 8%,transparent 11%); }
  .motion-studio-workbench [data-fx-family="6"] .titre-famille::before { border-radius:4px; background:linear-gradient(90deg,transparent 42%,currentColor 43% 57%,transparent 58%),linear-gradient(0deg,transparent 42%,currentColor 43% 57%,transparent 58%); }
  .motion-studio-workbench [data-fx-family="5"] .titre-famille::before { border-radius:4px; background:conic-gradient(from 45deg,transparent 0 23%,currentColor 24% 26%,transparent 27% 48%,currentColor 49% 51%,transparent 52% 73%,currentColor 74% 76%,transparent 77%); }
  .motion-studio-workbench .motion-choice-label { flex:1; }
  @media (min-width:1450px) and (min-height:720px) {
    .motion-studio-workbench { grid-template-columns:minmax(0,1fr) minmax(0,clamp(300px,27vw,460px)); gap:16px; }
    .motion-studio-workbench .zone-apercu { position:sticky; top:64px; }
    .motion-studio-workbench .scene-apercu { min-height:clamp(230px,30vh,320px); }
    .motion-preview-link { display:none; }
  }
  @media (max-width:380px) { .motion-preview-selection { grid-template-columns:minmax(0,1fr); } .motion-studio-workbench .motion-gallery .vignette::before { display:none; } }
  @media (forced-colors:active) {
    .motion-preview-selection span,.motion-studio-workbench .preview-result-sample { background:Canvas; color:CanvasText; border-color:CanvasText; box-shadow:none; }
    .motion-preview-selection strong { color:CanvasText; }
    .motion-studio-workbench .scene-apercu { background:Canvas; }
    .motion-studio-workbench .motion-gallery .vignette:not(.active) { background:ButtonFace; }
    .motion-studio-workbench .motion-gallery .vignette::before { display:none; }
    .motion-preview-link { color:LinkText; }
  }

  /* B14 — the settings surface, not viewport width, drives these workbenches. */
  .contenu:is([data-settings-category="connexion"],[data-settings-category="statuts"],[data-settings-category="donnees"]) { container-type:inline-size; display:flex; flex-direction:column; align-items:stretch; }
  .surface-workbench { display:grid; grid-template-columns:minmax(0,1fr); gap:var(--space-3); min-width:0; align-items:start; }
  .surface-card { min-width:0; background:var(--gd-material-panel,linear-gradient(160deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card)))); }
  .surface-heading { display:flex; align-items:center; gap:12px; min-width:0; padding-bottom:10px; border-bottom:1px solid var(--border); }
  .surface-copy { min-width:0; overflow-wrap:anywhere; }
  .surface-copy h3 { margin:0 0 3px; color:var(--studio-text,var(--text)); font-size:1rem; line-height:1.35; }
  .surface-copy .aide { margin:0; }
  .surface-emblem { display:grid; place-items:center; flex:0 0 44px; height:44px; border:1px solid var(--border); border-radius:13px; color:var(--studio-ink,var(--accent)); background:linear-gradient(145deg,color-mix(in srgb,var(--accent) 18%,var(--card)),var(--card)); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 13%,transparent); }
  .surface-wide { grid-column:1/-1; }
  .surface-card .ligne-toggle { min-height:44px; }
  .status-workbench .ligne-statut .btn-icone,.status-workbench .btn-ajout { min-width:44px; min-height:44px; }
  .status-workbench .ajout-statut input[type="text"] { min-height:44px; }
  .surface-card .recovery-stats > div { background:var(--input); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 8%,transparent); }
  .data-workbench .data-operation { align-self:stretch; }
  .data-workbench .data-operation-heading { border-bottom:1px solid var(--border); padding-bottom:10px; }
  @container (min-width:780px) {
    .connection-workbench,.data-workbench { grid-template-columns:repeat(2,minmax(0,1fr)); }
    .status-workbench { grid-template-columns:minmax(0,1.65fr) minmax(0,1fr); }
  }
  @container (max-width:350px) {
    .surface-heading { gap:8px; }
    .surface-emblem { flex-basis:36px; height:36px; border-radius:10px; }
    .status-workbench .ajout-statut input[type="text"] { flex-basis:100%; }
  }
  @media(forced-colors:active) {
    .surface-emblem,.surface-card .recovery-stats > div { background:Canvas; color:CanvasText; border-color:CanvasText; box-shadow:none; }
    .surface-heading,.data-workbench .data-operation-heading { border-color:CanvasText; }
  }

  /* Q11 — focused reveal explorer, single finite preview. */
  .studio-kind-switch { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); gap:5px; padding:5px; background:var(--studio-bottom,var(--card)); border:1px solid var(--border); border-radius:12px; }
  .studio-kind-switch button { display:flex; align-items:center; justify-content:center; gap:7px; min-height:44px; min-width:0; border:1px solid transparent; border-radius:9px; background:transparent; color:var(--studio-text,var(--text)); font:inherit; font-weight:700; cursor:pointer; }
  .studio-kind-switch button.active { background:var(--gd-control-off,var(--input)); color:var(--studio-ink,var(--accent)); border-color:var(--studio-outline,var(--accent)); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 15%,transparent); }
  .reveal-filters { display:grid; gap:6px; min-width:0; padding:12px; border:1px solid var(--border); border-radius:12px; background:var(--studio-bottom,var(--card)); }
  .reveal-filters label { font-size:.76rem; font-weight:700; color:var(--studio-text,var(--text)); }
  .reveal-filters select,.reveal-filters input { box-sizing:border-box; width:100%; min-width:0; min-height:42px; padding:8px 10px; border:1px solid var(--border); border-radius:9px; background:var(--gd-control-off,var(--input)); color:var(--studio-text,var(--text)); font:inherit; }
  .reveal-filters select { appearance:auto; }
  .reveal-filters select option { background:var(--input); color:var(--text); }
  .reveal-search-row { display:grid; grid-template-columns:minmax(0,1fr) 44px; gap:6px; }
  .reveal-reset { display:grid; place-items:center; border:1px solid var(--border); border-radius:9px; background:var(--gd-control-off,var(--input)); color:var(--studio-text,var(--text)); cursor:pointer; }
  .reveal-reset:disabled,.studio-kind-switch button:disabled { opacity:.65; cursor:default; }
  .motion-studio-workbench [data-motion-kind="reveal"] .motion-gallery { grid-template-columns:repeat(auto-fit,minmax(min(100%,170px),1fr)); }
  .motion-studio-workbench [data-motion-kind="reveal"] .vignette { min-height:48px; }
  .reveal-saved-tag { display:block; font-size:.68rem; font-weight:700; margin-top:3px; }
  .reveal-empty,.reveal-draft-note { margin:0; padding:9px 10px; border:1px solid var(--border); border-radius:9px; font-size:.78rem; color:var(--studio-text,var(--text)); overflow-wrap:anywhere; }
  .reveal-discard { display:block; margin-top:6px; background:transparent; color:var(--studio-ink,var(--accent)); border:1px solid var(--border); border-radius:6px; padding:6px 9px; font:inherit; cursor:pointer; }
  .reveal-motion-note { display:none; margin:0; font-size:.78rem; color:var(--studio-muted,var(--muted)); }
  @media(prefers-reduced-motion:reduce),(forced-colors:active) { .reveal-motion-note { display:block; } }
  .scene-apercu:focus-visible { outline:2px solid var(--studio-ink,var(--accent)); outline-offset:2px; }
  .reveal-context { display:flex; flex-wrap:wrap; gap:6px; }
  .reveal-context span { padding:5px 8px; border:1px solid var(--border); border-radius:7px; font-size:.73rem; color:var(--studio-muted,var(--muted)); }
  .motion-studio-workbench .preview-idle strong { font-family:var(--font-display); color:var(--studio-text,var(--text)); font-size:clamp(1.05rem,2vw,1.35rem); overflow-wrap:anywhere; }
  .motion-studio-workbench .scene-apercu { min-height:clamp(205px,28vh,285px); }
  .motion-studio-workbench .boutons-apercu { grid-template-columns:repeat(2,minmax(0,1fr)); }
  .motion-studio-workbench .reveal-apply { grid-column:1/-1; }
  .reveal-discard:focus-visible,.studio-kind-switch button:focus-visible,.reveal-filters :is(input,select,button):focus-visible,.motion-studio-workbench .btn-apercu:focus-visible { outline:2px solid var(--studio-ink,var(--accent)); outline-offset:2px; }
  @media(max-width:480px) { .motion-studio-workbench .boutons-apercu { grid-template-columns:minmax(0,1fr); } }
  @media(forced-colors:active) { .studio-kind-switch,.reveal-filters,.reveal-context span,.reveal-draft-note,.reveal-empty { background:Canvas; color:CanvasText; border-color:CanvasText; } .studio-kind-switch button,.reveal-reset,.reveal-filters select,.reveal-filters input { background:ButtonFace; color:ButtonText; border-color:ButtonText; } .studio-kind-switch button.active { outline:2px solid Highlight; } .reveal-discard:focus-visible,.studio-kind-switch button:focus-visible,.reveal-filters :is(input,select,button):focus-visible,.motion-studio-workbench .btn-apercu:focus-visible { outline-color:Highlight; } }


  .motion-studio-workbench [data-motion-kind="reveal"] .titre-famille > span:first-of-type { margin-inline-end:auto; }
  .effect-glyph { flex:0 0 24px; width:24px; height:24px; opacity:.87; }
  .stage-glyph { width:48px; height:48px; }
  @media(forced-colors:active) { .motion-studio-workbench [data-motion-kind="reveal"] .titre-famille::before { display:none; } .effect-glyph,.stage-glyph { opacity:1; } }
  /* Q31 — semantic static SVGs replace the generic draw tile motifs. */
  .motion-studio-workbench [data-motion-kind="draw"] .vignette::before { display:none; }
  .motion-studio-workbench [data-motion-kind="draw"] .motion-gallery { grid-template-columns:repeat(auto-fit,minmax(min(100%,170px),1fr)); }
  .motion-studio-workbench [data-motion-kind="draw"] .vignette { min-height:48px; }
  .motion-studio-workbench .reveal-draft-note { display:flex; flex-wrap:wrap; align-items:center; gap:5px 8px; border-inline-start:3px solid var(--studio-outline,var(--accent)); }
  .motion-studio-workbench .reveal-discard { margin:0; margin-inline-start:auto; min-height:36px; }
  @media(forced-colors:active) { .motion-studio-workbench .reveal-draft-note { border-inline-start-color:Highlight; } .motion-studio-workbench .reveal-discard { color:ButtonText; background:ButtonFace; } }

  /* Q12 — expanded in-place stage; no overlay, no extra canvas or idle animation. */
  .motion-choices[hidden] { display:none; }
  .motion-studio-workbench.stage-expanded { grid-template-columns:minmax(0,1fr); }
  .motion-studio-workbench.stage-expanded .zone-apercu { position:static; width:100%; box-sizing:border-box; }
  .motion-studio-workbench.stage-expanded .scene-apercu { min-height:clamp(245px,50vh,540px); }
  .preview-head-actions { display:flex; flex-wrap:wrap; align-items:center; gap:7px; min-width:0; }
  .stage-size-button,.stage-nav-button { display:inline-flex; align-items:center; justify-content:center; gap:6px; min-height:40px; padding:7px 10px; background:var(--gd-control-off,var(--input)); color:var(--studio-text,var(--text)); border:1px solid var(--border); border-radius:9px; font:inherit; font-size:.78rem; font-weight:700; cursor:pointer; }
  .stage-size-button:hover,.stage-nav-button:not(:disabled):hover { border-color:var(--studio-outline,var(--accent)); color:var(--studio-ink,var(--accent)); }
  .stage-size-button[aria-expanded="true"] { border-color:var(--studio-outline,var(--accent)); color:var(--studio-ink,var(--accent)); }
  .stage-browser { display:grid; grid-template-columns:40px minmax(0,1fr) 40px; align-items:center; gap:8px; padding:7px; border:1px solid var(--border); border-radius:12px; background:var(--studio-bottom,var(--card)); }
  .stage-browser-copy { display:grid; gap:3px; text-align:center; min-width:0; overflow-wrap:anywhere; }
  .stage-browser-copy strong { font-family:var(--font-display); color:var(--studio-text,var(--text)); font-size:clamp(.95rem,1.3vw,1.18rem); }
  .stage-browser-copy span { color:var(--studio-muted,var(--muted)); font-size:.72rem; font-variant-numeric:tabular-nums; }
  .stage-nav-button { padding:0; width:40px; }
  .stage-nav-button:disabled { opacity:.5; cursor:default; }
  .stage-size-button:focus-visible,.stage-nav-button:focus-visible { outline:2px solid var(--studio-ink,var(--accent)); outline-offset:2px; }
  .motion-studio-workbench.stage-expanded .preview-result-sample { max-width:min(90%,420px); }
  @media(max-height:500px) { .motion-studio-workbench.stage-expanded .scene-apercu { min-height:220px; } }
  @media(forced-colors:active) { .stage-browser { background:Canvas; color:CanvasText; border-color:CanvasText; } .stage-size-button,.stage-nav-button { background:ButtonFace; color:ButtonText; border-color:ButtonText; } .stage-size-button[aria-expanded="true"] { outline:2px solid Highlight; } .stage-nav-button:disabled { color:GrayText; opacity:1; } .stage-size-button:focus-visible,.stage-nav-button:focus-visible { outline-color:Highlight; } }

  /* Q14 — feedback follows the actual write status, not optimistic selection. */
  .studio-persist { display:flex; flex-wrap:wrap; align-items:center; gap:8px; padding:9px 10px; min-width:0; border:1px solid var(--border); border-radius:10px; background:var(--input); color:var(--studio-text,var(--text)); font-size:.78rem; }
  .studio-persist > .studio-persist-copy { flex:1 1 130px; min-width:0; overflow-wrap:anywhere; }
  .studio-persist-icon { flex:0 0 32px; height:32px; display:grid; place-items:center; border-radius:9px; border:1px solid currentColor; color:var(--studio-ink,var(--accent)); }
  .studio-persist[data-state="saved"] { border-color:var(--studio-success-ink,var(--success)); }
  .studio-persist[data-state="saved"] .studio-persist-icon { color:var(--studio-success-ink,var(--success)); }
  .studio-persist[data-state="error"] { border-color:var(--studio-danger-ink,var(--danger)); }
  .studio-persist[data-state="error"] .studio-persist-icon { color:var(--studio-danger-ink,var(--danger)); }
  .motion-studio-workbench .reveal-apply:not(:disabled) { border-color:var(--studio-outline,var(--accent)); background:var(--accent); color:var(--on-accent); }
  @media(forced-colors:active) { .studio-persist,.studio-persist-icon { border-color:CanvasText!important; color:CanvasText!important; background:Canvas; } .motion-studio-workbench .reveal-apply:not(:disabled) { background:ButtonFace; color:ButtonText; border-color:ButtonText; } }
  /* Q69 — responsive connections, no fixed content width. */
  .connection-workbench { width:100%; align-self:stretch; align-items:stretch; }
  .connection-workbench .surface-card { display:flex; flex-direction:column; gap:10px; }
  .connection-workbench input { width:100%; min-width:0; max-width:100%; box-sizing:border-box; }
  .connection-workbench .settings-key-row { display:flex; min-width:0; align-items:center; }
  .connection-workbench .settings-key-row input { flex:1 1 0; }
  .connection-workbench .settings-key-row button { flex:none; }
  .connection-label { font-size:.8rem; font-weight:600; color:var(--studio-text,var(--text)); }
  .connection-credentials { grid-column:1 / -1; }
  .connection-credentials > .surface-workbench { margin-top:var(--space-3); }
  .connection-help { min-width:0; overflow-wrap:anywhere; }
  .connection-help summary { cursor:pointer; padding:6px 0; font-size:.8rem; color:var(--studio-text,var(--text)); }
  .connection-help summary:focus-visible { outline:2px solid var(--accent); outline-offset:3px; }
  .connection-help[open] .aide { margin-top:8px; }
  .settings-hero-emblem { border:1px solid var(--border); overflow:hidden; }
  .backup-comparison { margin-top: 12px; padding-top: 10px; border-top: 1px solid var(--border, #80808044); min-width: 0; }
  .backup-comparison table { width: 100%; border-collapse: collapse; table-layout: auto; font-size: .85rem; }
  .backup-comparison th, .backup-comparison td { padding: .45rem .35rem; border-bottom: 1px solid var(--border, #80808044); text-align: left; overflow-wrap: anywhere; }
  .backup-comparison td, .backup-comparison thead th:not(:first-child) { text-align: right; font-variant-numeric: tabular-nums; }
  .release-address { user-select:text; overflow-wrap:anywhere; font-size:.84rem; }
</style>
