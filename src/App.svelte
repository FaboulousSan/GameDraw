<script lang="ts">
  import { motionDuration, motionScrollBehavior, motionNavigation, motionHeader, motionView, prefersReducedMotion } from "./lib/ui-motion";
  import { drawResultMotion } from "./lib/theme-motion.mjs";
  import { resolveDrawAlternatives } from "./lib/draw-result";
  import { drawAvailability } from "./lib/draw-availability";
  import { createManualDrawGate } from "./lib/manual-draw.mjs";
  import CoverImage from "./lib/CoverImage.svelte";
  import BackToTop from "./lib/BackToTop.svelte";
  import WindowControls from "./lib/WindowControls.svelte";
  import UpdateNotification from "./lib/UpdateNotification.svelte";
  import { onMount, untrack, tick } from "svelte";
  import { startSessionClock } from "./lib/session-clock.mjs";
  import { fade, fly } from "svelte/transition";
  import { jouerSon } from "./lib/sons";
  import { listen } from "@tauri-apps/api/event";
  import { createCloseGuard } from "./lib/close-guard.mjs";
  import { createCloseListener } from "./lib/close-listener";
  import MenuContextuel from "./lib/MenuContextuel.svelte";
  import type { ActionMenu } from "./lib/menu-contextuel";

  import { Dices, Gamepad2, Timer, SlidersHorizontal, Settings, LayoutGrid, LibraryBig, Activity, Search, Check, ChevronDown, X } from "@lucide/svelte";
  import { langueApp, tr, labelStatut, langueDepuisLocale, type LangueApp } from "./lib/i18n";
  import { api, persistenceStatus, closePersistenceStatus, finishWindowClose, registerCloseListener, updateHandoffReserved, compositeActive, withComposite, updateDownloadState, type GithubRelease } from "./lib/api";
  import { APP_VERSION } from "./lib/app-meta";
  import { downloadBusy } from "./lib/update-download";
  import { doitVerifierAuDemarrage, assetPourEdition, selectedDownloadAsset, editionEffective, autoDownloadAutorise, startupConsentKeys, notifyUpdateIfCurrent } from "./lib/github-updates";
  import { applyTheme } from "./lib/themes";
  import ThemePicker from "./lib/ThemePicker.svelte";
  import ConfirmDialog from "./lib/ConfirmDialog.svelte";
  import Toast from "./lib/Toast.svelte";
  import { canReplaceToast, createToastLifetime } from "./lib/toast-lifetime";
  import type { CollectionSort } from "./lib/library-page.mjs";
  import BibliothequeView from "./lib/BibliothequeView.svelte";
  import BacklogView from "./lib/BacklogView.svelte";
  import StatistiquesView from "./lib/StatistiquesView.svelte";
  import RechercheGlobaleView from "./lib/RechercheGlobaleView.svelte";
  import FicheJeu from "./lib/FicheJeu.svelte";
  import ChristmasDecor from "./lib/ChristmasDecor.svelte";
  import { visiblePlatforms, shouldCheckLegacySwitch, hideLegacyEmptySwitch, planPlatformVisibility, availableIncludedPacks } from "./lib/platform-visibility";
  import { normalizeChristmas, christmasActive, christmasReveal, christmasIcons, seasonalGreeting, observeChristmasVisibility } from "./lib/christmas";
  import OptionsView from "./lib/OptionsView.svelte";
  import LanguageSetupDialog from "./lib/LanguageSetupDialog.svelte";
  import UpdatesFirstRunDialog from "./lib/UpdatesFirstRunDialog.svelte";
  import type { AppConfig, Platform, GameLibrary, DrawSession, Historique, Badges, ThemeName, OngletMasquable } from "./lib/types";
  import { BLOCS_RECAP, DEFAULT_CONFIG, EMPTY_SESSION, EMPTY_HISTORIQUE, EMPTY_BADGES, SCHEMA_VERSION, objectifEnMinutes } from "./lib/types";
  import { drawFromLibrary, sampleNames, drawMultiple, appliquerFiltres, compterFiltres, compterRecap, FILTRES_VIDES, filtresActifs, type FiltresTirage } from "./lib/draw";
  import { modifierJeu, supprimerJeu, importerLignes } from "./lib/library";
  import { packsAImporter, type PackInclusId } from "./lib/catalogues-complets";
  import { drawAnimations, clearAnimationNodes } from "./lib/animations/animations";
  import { revealEffects } from "./lib/effects/effects";
  import { particlesRunning, stopParticles } from "./lib/effects/engine";
  import { computeRemainingMs, computeEndsAt, countdownPhase, formatDuration, remainingPercent, segmentPercent, sessionGameName } from "./lib/session";
  import { applyDensite } from "./lib/densite";
  import { applyMaterial, applyMaterialOverrides, applyMaterialFinish, effectiveMaterial } from "./lib/materials";
  import { badgeProgress } from "./lib/stats-presentation";
  import { calculerStatsPourBadges, badgesDebloquables, nouveauxBadges, BADGE_DEFINITIONS, LABELS_PALIER, highestCollectionBadge } from "./lib/badges";

  import { notificationChannels } from "./lib/notification-preferences";

  let config = $state<AppConfig>(DEFAULT_CONFIG);
  let manualDrawOverride = $state<boolean | null>(null);
  const christmas = $derived(normalizeChristmas(config.christmas));
  let seasonalDate = $state(new Date());
  $effect(() => {
    if (christmas.mode === "off") return;
    let midnight: number;
    const refresh = () => {
      window.clearTimeout(midnight);
      const now = new Date();
      seasonalDate = now;
      const next = new Date(now.getFullYear(), now.getMonth(), now.getDate() + 1);
      midnight = window.setTimeout(refresh, next.getTime() - now.getTime());
    };
    refresh();
    window.addEventListener("focus", refresh);
    document.addEventListener("visibilitychange", refresh);
    return () => { window.clearTimeout(midnight); window.removeEventListener("focus", refresh); document.removeEventListener("visibilitychange", refresh); };
  });
  const resultMaterial = $derived(effectiveMaterial(config.material, config.materialOverrides, "draw"));
  let availableUpdate = $state<GithubRelease | null>(null);
  let focusUpdates = $state(0);
  let startupCheckEpoch = 0;
  let startupDownloadEpoch = 0;
  let sessionNoticeEpoch = 0;
  let badgeNoticeEpoch = 0;
  let updateNoticeEpoch = 0;
  // The root owns the download receipt, even if Options has been unmounted.
  onMount(() => updateDownloadState.subscribe(state => {
    if (state.phase !== "ready" || !state.request) return;
    const request = state.request;
    void majConfig({ ...config, updatesLastDownloadedTag: request.tag, updatesLastDownloadedPath: state.path,
      updatesLastDownloadedAsset: request.assetName, updatesLastDownloadedExe: request.exe })
      .catch(error => { void api.logError(`Enregistrement du téléchargement : ${String(error)}`).catch(() => {}); });
  }));
  // Local sender eligibility, not a claim that Windows permits banners.
  async function notificationEligible(): Promise<boolean> {
    const status = await api.windowsNotificationStatus();
    return status === "installed" || status === "portable-ready";
  }
  async function dispatchWindowsNotification({ title, body }: { title: string; body: string }) {
    await api.windowsNotificationSend(title, body);
  }
  async function notifyWindowsBestEffort(current: () => boolean, title: string, body: string) {
    try {
      await notifyUpdateIfCurrent(current, notificationEligible, () => dispatchWindowsNotification({ title, body }));
    } catch (error) {
      void api.logError(`Notification Windows : ${String(error)}`).catch(() => {});
    }
  }
  async function checkUpdatesAtStartup(saved: AppConfig) {
    if (!doitVerifierAuDemarrage(saved)) return;
    const checkEpoch = ++startupCheckEpoch;
    const downloadEpoch = startupDownloadEpoch;
    const noticeEpoch = updateNoticeEpoch;
    const nativeNoticeAllowed = () => notificationChannels(saved, "update").windows &&
      notificationChannels(config, "update").windows && noticeEpoch === updateNoticeEpoch;
    const checkKey = startupConsentKeys(saved).check;
    const checkStillAllowed = () => checkEpoch === startupCheckEpoch &&
      doitVerifierAuDemarrage(config) && startupConsentKeys(config).check === checkKey;
    try {
      const [exe, detected] = await Promise.all([
        api.updateExecutablePath().catch(() => ""),
        api.updateRuntimeEdition().catch(() => "development" as const),
      ]);
      if (!checkStillAllowed()) return;
      const found = await api.githubReleaseCheck("FaboulousSan/GameDraw", saved.updatesChannel, APP_VERSION);
      // Éviter une notification si l'utilisateur a désactivé le contrôle entre-temps.
      if (checkStillAllowed()) {
        availableUpdate = found;
        if (found) {
          // Le téléchargement automatique est un consentement supplémentaire,
          // jamais une autorisation d'exécuter un fichier. Édition choisie explicitement.
          const edition = editionEffective(saved, exe, detected);
          const installer = assetPourEdition(found.assets, edition);
          const target = selectedDownloadAsset(found, installer, edition);
          const stillAllowed = () => checkStillAllowed() && downloadEpoch === startupDownloadEpoch &&
            startupConsentKeys(config).download === startupConsentKeys(saved).download &&
            autoDownloadAutorise(config, exe, detected) && editionEffective(config, exe, detected) === edition;
          if (target && autoDownloadAutorise(saved, exe, detected) && stillAllowed()) {
            // Revalidate the cached file, not just the tag; a moved, corrupted or deleted file must not suppress a new download.
            const same = saved.updatesLastDownloadedTag === found.tag && saved.updatesLastDownloadedAsset === installer && saved.updatesLastDownloadedExe === exe;
            const alreadyReady = same && await api.githubDownloadMatches(saved.updatesLastDownloadedPath, target.digest, target.size).catch(() => false);
            if (!alreadyReady && stillAllowed()) {
              void api.githubReleaseDownload({repository: "FaboulousSan/GameDraw", tag: found.tag, assetName: installer, digest: target.digest, size: target.size, channel: saved.updatesChannel, exe})
                .catch((e) => { void api.logError(`Téléchargement auto : ${String(e)}`).catch(() => {}); });
            }
          }
          // Notification native seulement si Windows l'autorise déjà ; aucun prompt intrusif.
          try {
            await notifyUpdateIfCurrent(() => checkStillAllowed() && nativeNoticeAllowed(), notificationEligible, () => dispatchWindowsNotification({ title: `GameDraw ${found.version}`, body: tr(config.langue,
              `Mise à jour disponible (actuellement ${APP_VERSION}). Ouvre GameDraw pour les détails.`,
              `Update available (currently ${APP_VERSION}). Open GameDraw for details.`) }));
          } catch (error) { void api.logError(`Notification Windows (mise à jour) : ${String(error)}`).catch(() => {}); }
        }
      }
    } catch (e) {
      // Un réseau indisponible ne doit JAMAIS casser le démarrage.
      void api.logError(`GitHub updater (démarrage): ${String(e)}`).catch(() => {});
    }
  }

  let afficherChoixLanguePremierLancement = $state(false);
  let langueSystemeDetectee = $state<LangueApp>("fr");
  let erreurChoixLangue = $state<string | null>(null);
  let afficherChoixMisesAJourPremierLancement = $state(false);
  let erreurChoixMisesAJour = $state<string | null>(null);

  function detecterLangueSysteme(): LangueApp {
    const locale = typeof navigator !== "undefined"
      ? (navigator.languages?.[0] ?? navigator.language ?? "")
      : "";
    return langueDepuisLocale(locale);
  }

  $effect(() => {
    langueApp.set(config.langue);
    document.documentElement.lang = config.langue;
    document.documentElement.dataset.gdCoverGlassEco = config.fxPerformanceProfile === "eco" ? "on" : "off";
    document.documentElement.dataset.gdNavigationEco = config.fxPerformanceProfile === "eco" ? "on" : "off";
  });
  let platforms = $state<Platform[]>([]);
  const activePlatforms = $derived(visiblePlatforms(platforms));
  let platformVisibilityBusy = $state(false);
  let selectedPlatformId = $state<string | null>(null);
  let library = $state<GameLibrary | null>(null);
  let session = $state<DrawSession>(EMPTY_SESSION);
  let loading = $state(true);
  const greeting = $derived(!loading ? seasonalGreeting(christmas.mode, seasonalDate) : null);
  const seasonalEnabled = $derived(!loading && christmasActive(christmas.mode, seasonalDate));
  const seasonalMotionEnabled = $derived(seasonalEnabled && config.fxPerformanceProfile !== "eco" && christmas.motion !== "static" && (christmas.snow || christmas.tree || christmas.santa !== "off" || (christmas.garland && christmas.garlandAnimated)));
  let seasonalVisible = $state(false);
  $effect(() => {
    if (!seasonalMotionEnabled) { seasonalVisible = false; return; }
    return observeChristmasVisibility(document, value => { seasonalVisible = value; });
  });
  let desktopIconStatus = $state("");
  let iconStatus = $state("");
  let iconRetry = $state(0);
  // Serialize native changes and skip obsolete queued requests. No periodic polling.
  let iconQueue: Promise<void> = Promise.resolve();
  let desktopQueue: Promise<void> = Promise.resolve();
  let iconKey = "", desktopKey = "";
  $effect(() => {
    if (loading) return;
    const prefs = christmasIcons(config.christmas, seasonalDate);
    const variant = config.iconeFenetre;
    const retry = iconRetry;
    const key = JSON.stringify([variant, prefs.window, prefs.tray, retry]);
    const desktop = JSON.stringify([variant, prefs.manageDesktop, prefs.desktop, retry]);
    if (key !== iconKey) {
      iconKey = key;
      iconQueue = iconQueue.then(async () => {
        if (key !== iconKey) return;
        try { await api.definirIconeFenetre(variant, prefs.window, prefs.tray); if (key === iconKey) iconStatus = "updated"; }
        catch (e) { if (key === iconKey) iconStatus = String(e); void api.logError(`seasonal icon: ${String(e)}`).catch(() => {}); }
      });
    }
    if (desktop !== desktopKey) {
      desktopKey = desktop;
      desktopQueue = desktopQueue.then(async () => {
        if (desktop !== desktopKey) return;
        try { const result = await api.syncChristmasDesktop(prefs.manageDesktop, prefs.desktop, variant === "sombre"); if (desktop === desktopKey) desktopIconStatus = result; }
        catch (e) { if (desktop === desktopKey) desktopIconStatus = String(e); void api.logError(`seasonal desktop: ${String(e)}`).catch(() => {}); }
      });
    }
  });
  let startupMirror = $state(false);
  let erreur = $state<string | null>(null);
  type NomVue = "tirage" | "bibliotheque" | "backlog" | "statistiques" | "recherche" | "options";
  const ORDRE_VUES: NomVue[] = ["tirage", "bibliotheque", "backlog", "statistiques", "recherche", "options"];
  let vue = $state<NomVue>("tirage");
  let librarySort = $state<CollectionSort>("az");
  let backlogSort = $state<CollectionSort>("az");
  // Sens de navigation (+1 vers la droite, -1 vers la gauche) — sert à faire
  // arriver la nouvelle vue du bon côté avec la transition "glissement".
  let sensNavigation = $state(1);

  function allerVue(cible: NomVue) {
    if (cible === vue || drawPending || tirageEnCours || compositeActive() || updateHandoffReserved()) return;
    sensNavigation = ORDRE_VUES.indexOf(cible) > ORDRE_VUES.indexOf(vue) ? 1 : -1;
    if (canvasEl) stopParticles(canvasEl);
    justTire = false;
    if (cible !== "options") focusUpdates = 0;
    // A pending platform read belongs to the view that initiated it.
    platformRequest++;
    drawPlatformRequest = null;
    vue = cible;
  }

  /** Un onglet masqué (Options → Apparence) disparaît de la navigation.
   * "tirage" et "options" ne sont jamais masquables — le type
   * OngletMasquable les exclut déjà, ce test est juste la lecture inverse. */
  function estMasque(onglet: string): boolean {
    return config.ongletsMasques.includes(onglet as OngletMasquable);
  }

  // Filet de sécurité : si l'utilisateur masque l'onglet sur lequel il se
  // trouve (possible depuis Options, qui reste toujours accessible), on le
  // ramène sur Tirage plutôt que de le laisser sur une vue devenue
  // inatteignable par la navigation.
  $effect(() => {
    if (estMasque(vue)) allerVue("tirage");
  });
  let justTire = $state(false); // déclenche le halo lumineux du reveal
  let tirageEnCours = $state(false); // pendant l'animation de tirage
  let remainingMs = $state(0); // recalculé chaque seconde depuis session.endsAt (jamais gardé tel quel)
  // Recreated only when the absolute session deadline changes, not on each tick.
  $effect(() => {
    if (loading) return;
    const endsAt = session.endsAt;
    return untrack(() => startSessionClock({ endsAt, document, window,
      onTick: value => { remainingMs = value; },
      onFinish: () => {
        const channels = notificationChannels(config, "session");
        if (channels.internal || channels.windows) {
          const nomPlateforme = platforms.find(p => p.id === session.platformId)?.nom;
          const nomJeu = sessionGameName(session, library, historique);
          const detail = [nomJeu, nomPlateforme].filter(Boolean).join(" · ");
          const message = tr(config.langue, "Session terminée", "Session finished") + (detail ? ` : ${detail}` : "");
          void notifierFinSession(message);
        }
      },
    }));
  });

  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let animContainerEl = $state<HTMLDivElement | null>(null);
  type ConfirmationRequest = { message: string; resolve: (v: boolean) => void };
  let dialogConfirmation = $state.raw<ConfirmationRequest | null>(null);
  let toastMessage = $state<string | null>(null);
  let toastType = $state<"session" | "succes" | "warning" | "test">("session");
  const toastLifetime = createToastLifetime(() => closeToast());
  function closeToast() {
    toastLifetime.clear();
    toastMessage = null;
  }
  function showToast(message: string, type: "session" | "succes" | "warning" | "test") {
    // Optional feedback must never hide an active safety warning.
    if (!canReplaceToast(toastMessage === null ? null : toastType, type)) return;
    toastType = type;
    toastMessage = message;
    toastLifetime.start(type === "warning" ? 10000 : 6000);
  }
  let ticTimeout: ReturnType<typeof setTimeout> | null = null;
  // Filtres de tirage — volontairement NON persistés : ce sont des réglages
  // "de séance" (ce soir je veux un RPG court), pas une préférence durable.
  let filtres = $state<FiltresTirage>({ ...FILTRES_VIDES });
  let panneauFiltresOuvert = $state(false);
  let filterTrigger = $state<HTMLButtonElement>();
  function closeDrawFilters() {
    panneauFiltresOuvert = false;
    filterTrigger?.focus({ preventScroll: true });
  }
  // Identifiants du lot courant uniquement ; les fiches restent dans library.
  let drawnIds = $state<string[]>([]);
  const drawAlternatives = $derived(resolveDrawAlternatives(library, session, drawnIds));

  // Tags réellement présents dans la bibliothèque active — proposer des tags
  // qui n'existent pas donnerait des filtres qui ne matchent jamais.
  const tagsDisponibles = $derived.by(() => {
    if (!library) return [];
    const tous = new Set<string>();
    for (const j of library.jeux) {
      for (const t of j.tags.split(",").map((x) => x.trim()).filter(Boolean)) tous.add(t);
    }
    return [...tous].sort((a, b) => a.localeCompare(b, "fr")).slice(0, 30);
  });

  // Taille du pool après filtres — retour immédiat pendant qu'on ajuste.
  const poolFiltreCount = $derived(library ? compterFiltres(library, filtres) : 0);

  // Roulette russe : le tirage est verrouillé tant qu'une session chronométrée
  // court encore. Sans chrono actif, rien à verrouiller (sinon on bloquerait
  // l'app pour de bon).
  const verrouRouletteRusse = $derived(config.rouletteRusse && remainingMs > 0);

  // --- Récap d'accueil (v25) ------------------------------------------------
  // --- Menu contextuel de la vue Tirage (clic droit) ------------------------
  let menuAccueil = $state<{ x: number; y: number; actions: ActionMenu[] } | null>(null);

  function ouvrirMenuAccueil(e: MouseEvent) {
    // Ne pas capturer le clic droit sur un champ de saisie : l'utilisateur
    // s'attend au menu natif (copier/coller) à cet endroit précis.
    const cible = e.target as HTMLElement | null;
    if (cible && (cible.tagName === "INPUT" || cible.tagName === "TEXTAREA" || cible.isContentEditable)) return;
    e.preventDefault();
    menuAccueil = {
      x: e.clientX,
      y: e.clientY,
      actions: [
        {
          label: manualWaiting ? tr(config.langue, "Arrêter le tirage", "Stop draw") : verrouRouletteRusse
            ? tr(config.langue, "Tirage verrouillé (roulette russe)", "Draw locked (Russian roulette)")
            : tr(config.langue, "Lancer un tirage", "Start a draw"),
          icone: Dices,
          action: () => {
            if (manualWaiting) stopManualDraw();
            else if (drawState === "ready") void lancerTirage();
          },
        },
        {
          label: panneauFiltresOuvert
            ? tr(config.langue, "Masquer les filtres", "Hide draw filters")
            : tr(config.langue, "Filtres de tirage…", "Draw filters…"),
          icone: SlidersHorizontal,
          action: () => { if (!manualWaiting) panneauFiltresOuvert = !panneauFiltresOuvert; },
        },
        {
          label: config.afficherRecap
            ? tr(config.langue, "Masquer le récap", "Hide summary")
            : tr(config.langue, "Afficher le récap", "Show summary"),
          icone: LayoutGrid,
          separateurAvant: true,
          action: () => void majConfig({ ...config, afficherRecap: !config.afficherRecap }),
        },
        { label: tr(config.langue, "Ouvrir les options", "Open settings"), icone: Settings, action: () => allerVue("options") },
      ],
    };
  }

  function blocRecapMasque(id: string): boolean {
    return config.blocsRecapMasques.includes(id);
  }
  // Si l'utilisateur masque TOUS les blocs, on n'affiche pas un bandeau vide.
  const recapVisible = $derived(
    config.afficherRecap && config.blocsRecapMasques.length < BLOCS_RECAP.length
  );
  const recapCounts = $derived(compterRecap(library?.jeux ?? []));
  const nbEnCours = $derived(recapCounts.enCours);
  const nbTermines = $derived(recapCounts.termines);
  // Dernier tirage tous supports confondus (l'historique n'est pas filtré par
  // plateforme) — formaté en relatif, plus parlant qu'une date brute.
  const dernierTirageTexte = $derived.by(() => {
    const derniere = historique.entrees.at(-1);
    if (!derniere) return null;
    const ecoule = Date.now() - new Date(derniere.drawnAt).getTime();
    const jours = Math.floor(ecoule / 86_400_000);
    const heures = Math.floor(ecoule / 3_600_000);
    const minutes = Math.floor(ecoule / 60_000);
    let quand: string;
    if (jours >= 2) quand = config.langue === "en" ? `${jours} days ago` : `il y a ${jours} jours`;
    else if (jours === 1) quand = tr(config.langue, "hier", "yesterday");
    else if (heures >= 1) quand = config.langue === "en" ? `${heures}h ago` : `il y a ${heures} h`;
    else if (minutes >= 1) quand = config.langue === "en" ? `${minutes} min ago` : `il y a ${minutes} min`;
    else quand = tr(config.langue, "à l'instant", "just now");
    return `${derniere.nom} — ${quand}`;
  });
  let historique = $state<Historique>(EMPTY_HISTORIQUE);
  let badges = $state<Badges>(EMPTY_BADGES);
  let jeuOuvertId = $state<string | null>(null);

  /** Remplace le dialogue natif du système (fond blanc système, impossible à
   * styler — cf. le même problème déjà rencontré avec le <select> natif) par
   * une confirmation maison qui respecte le thème actif. */
  function canPrepareUpdate(): boolean {
    return !compositeActive() && !loading && !downloadBusy($updateDownloadState) && vue === "options" && !drawPending && !tirageEnCours && remainingMs <= 0 && !jeuOuvertId && !dialogConfirmation;
  }

  function confirmer(message: string): Promise<boolean> {
    if (dialogConfirmation) return Promise.resolve(false);
    return new Promise((resolve) => {
      dialogConfirmation = { message, resolve };
    });
  }
  function repondreDialogue(valeur: boolean, request = dialogConfirmation) {
    if (!request || request !== dialogConfirmation) return;
    dialogConfirmation = null;
    request.resolve(valeur);
  }

  // Physique de ressort réelle (pas une transition CSS) : le reveal
  // "rebondit" légèrement au-delà de sa taille finale avant de s'y stabiliser.

  const jeuTire = $derived(
    library && library.platformId === session.platformId && session.gameId ? library.jeux.find((j) => j.id === session.gameId) ?? null : null
  );
  const poolRestant = $derived(recapCounts.restants);
  const poolTotal = $derived(library?.jeux.length ?? 0);
  const poolPct = $derived(poolTotal > 0 ? Math.round((poolRestant / poolTotal) * 100) : 0);
  const phase = $derived(countdownPhase(remainingMs, (session.goalMinutes ?? objectifEnMinutes(config.objectifParDefaut)) * 60_000));
  // Part de temps restante (0-100) — alimente la barre de progression du
  // chrono, bornée pour éviter tout débordement visuel si l'horloge dérive.
  const pctTempsRestant = $derived.by(() => {
    const total = (session.goalMinutes ?? objectifEnMinutes(config.objectifParDefaut)) * 60_000;
    return remainingPercent(remainingMs, total);
  });
  const jeuOuvert = $derived(library?.jeux.find((j) => j.id === jeuOuvertId) ?? null);

  /** Local audiovisual accents follow the internal delivery channel. */
  async function notifierFinSession(message: string) {
    const channels = notificationChannels(config, "session");
    if (channels.internal) {
      if (config.sonsActifs && !document.hidden) jouerSon("finSession", config.volumeSons);
      if (canvasEl && !document.hidden && !drawPending && !particlesRunning(canvasEl)) void revealEffects.ondeChoc(canvasEl, 1000);
      showToast(message, "session");
    }
    const epoch = sessionNoticeEpoch;
    if (channels.windows) void notifyWindowsBestEffort(() => notificationChannels(config, "session").windows && epoch === sessionNoticeEpoch, "GameDraw", message);
  }

  // --- Raccourcis clavier (v25) --------------------------------------------
  // Volontairement limités à des touches qui ne servent à rien d'autre ici,
  // et TOUJOURS ignorés quand le focus est dans un champ de saisie : sinon
  // taper "3" dans un nom de jeu changerait d'onglet.
  function estDansUnChamp(cible: EventTarget | null): boolean {
    const el = cible as HTMLElement | null;
    if (!el) return false;
    const tag = el.tagName;
    return tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT" || el.isContentEditable;
  }

  function gererRaccourci(e: KeyboardEvent) {
    // Le choix de langue du premier lancement est modal : aucun raccourci de
    // l'application ne doit agir derrière la fenêtre.
    if (e.defaultPrevented || e.repeat || e.isComposing || e.keyCode === 229 || loading || dialogConfirmation || afficherChoixLanguePremierLancement || afficherChoixMisesAJourPremierLancement) return;
    // Never dispatch app shortcuts behind a modal or an open custom menu.
    if (document.querySelector('dialog[open], [aria-modal="true"], [role="menu"], [data-dropdown-menu]:not([hidden])')) return;

    // Échap ferme la fiche ouverte — utile même depuis un champ, c'est le
    // seul cas où on ne filtre pas la saisie.
    if (e.key === "Escape" && jeuOuvertId) {
      jeuOuvertId = null;
      return;
    }
    if (e.key === "Escape" && vue === "tirage" && !manualWaiting && !e.ctrlKey && !e.altKey && !e.metaKey && e.target instanceof Element && e.target.closest(".zone-filtres") && panneauFiltresOuvert) {
      e.preventDefault();
      closeDrawFilters();
      return;
    }
    if (estDansUnChamp(e.target) || e.ctrlKey || e.altKey || e.metaKey) return;
    // Escape cancels only the pending manual reveal, never an in-flight save.
    if (e.key === "Escape" && vue === "tirage" && manualWaiting) {
      e.preventDefault();
      cancelManualDraw();
      return;
    }
    if (e.target instanceof Element && e.target.closest('button, a[href], [role="button"], [role="switch"], [role="option"], [role="menuitem"]')) return;

    // Espace = lancer un tirage (le geste principal de l'app).
    if (e.code === "Space" && vue === "tirage") {
      e.preventDefault(); // sinon la page défile
      if (manualWaiting) stopManualDraw();
      else if (drawState === "ready") {
        void lancerTirage();
      }
      return;
    }

    // 1-6 = navigation directe, en sautant les onglets masqués pour que la
    // numérotation corresponde à ce qui est RÉELLEMENT affiché.
    const n = Number(e.key);
    if (Number.isInteger(n) && n >= 1 && n <= 9) {
      const visibles = ORDRE_VUES.filter((v) => v === "tirage" || v === "options" || !estMasque(v));
      const cible = visibles[n - 1];
      if (cible) allerVue(cible);
    }
  }

  const requestClose = createCloseGuard({
    busy: () => loading || drawPending || tirageEnCours || updateHandoffReserved() || compositeActive() || downloadBusy($updateDownloadState) || Boolean(dialogConfirmation),
    inspect: closePersistenceStatus,
    sessionActive: () => remainingMs > 0,
    confirm: (recovery, sessionActive) => confirmer(recovery && sessionActive
      ? tr(config.langue, "Certaines écritures ont échoué ou une récupération est nécessaire, et une session chronométrée est encore active. Quitter malgré ces risques ? Les journaux seront conservés.", "Some saves failed or recovery is needed, and a timed session is still active. Exit despite these risks? Journals will be preserved.")
      : recovery
      ? tr(config.langue, "Certaines écritures ont échoué ou une récupération est nécessaire. Quitter malgré le risque de perdre les changements non enregistrés ? Les journaux seront conservés.", "Some saves failed or recovery is needed. Quit despite the risk of losing unsaved changes? Journals will be preserved.")
      : sessionActive ? tr(config.langue, "Une session chronométrée est encore active. Quitter quand même GameDraw ?", "A timed session is still active. Exit GameDraw anyway?") : ""),
    finish: finishWindowClose,
    blocked: (reason, error) => {
      showToast(reason === "busy"
        ? manualWaiting
          ? tr(config.langue, "Arrête ou annule le tirage avant de fermer GameDraw.", "Stop or cancel the draw before closing GameDraw.")
          : tr(config.langue, "Une opération est en cours. Réessaie de fermer après sa fin.", "An operation is running. Try closing again when it finishes.")
        : `${tr(config.langue, "Fermeture refusée", "Close refused")} : ${String(error)}`, "warning");
    },
  });

  onMount(() => {
    let disposed = false;
    let earlyClose = false;
    const notifyEarlyClose = () => showToast(tr(config.langue,
      "GameDraw démarrait encore. Réessaie de fermer maintenant.",
      "GameDraw was still starting. Try closing again now."), "warning");
    const bridge = createCloseListener({
      listen: async handler => listen<boolean>("gamedraw:close-request", event => handler(event.payload)),
      register: registerCloseListener,
      request: quit => { void requestClose(quit); },
      early: () => { if (loading) earlyClose = true; else notifyEarlyClose(); },
      error: error => { void api.logError(`close listener: ${String(error)}`).catch(() => {}); },
    });
    const retryCloseListener = () => { void bridge.refresh(); };
    window.addEventListener("focus", retryCloseListener);
    // Register the listener before local initialization; never replay an early exit.
    void bridge.refresh().then(async () => {
      if (disposed) return;
      await initialize();
      if (!disposed && earlyClose) notifyEarlyClose();
    });
    return () => {
      disposed = true;
      window.removeEventListener("focus", retryCloseListener);
      bridge.dispose();
      drawDisposed = true;
      manualGate?.dispose();
      toastLifetime.clear();
      if (ticTimeout) clearTimeout(ticTimeout);
      if (canvasEl) stopParticles(canvasEl);
      if (animContainerEl) clearAnimationNodes(animContainerEl);
      if (dialogConfirmation) repondreDialogue(false);
    };
  });

  async function initialize() {
    try {
      // Ne pas déduire le premier lancement du contenu de config.json : une
      // ancienne installation possède déjà une langue migrée en v29. On teste
      // donc l'existence réelle du fichier AVANT loadConfig().
      let configExistait = true;
      try {
        configExistait = await api.configExists();
      } catch (e) {
        // Une impossibilité de sonder le fichier ne doit pas bloquer l'app :
        // on considère prudemment qu'il existe et on journalise seulement.
        void api.logError(`config_exists: ${String(e)}`).catch(() => {});
      }

      config = await api.loadConfig();
      if (!config.updatesConsentAnswered) {
        // Même après une réinstallation ou une migration, une config conservée
        // ne permet pas de déduire une réponse au consentement.
        afficherChoixMisesAJourPremierLancement = true;
        config = { ...config, updatesAutoCheck: false };
      }
      if (!configExistait) {
        langueSystemeDetectee = detecterLangueSysteme();
        // Le premier lancement ne vérifie JAMAIS GitHub avant un accord explicite.
        // Les installations existantes conservent leur préférence.
        config = { ...config, langue: langueSystemeDetectee, updatesAutoCheck: false, updatesConsentAnswered: false };
        afficherChoixLanguePremierLancement = true;
      }
      applyTheme(config.theme);
      applyDensite(config.densite);
      applyMaterial(config.material);
      applyMaterialOverrides(config.materialOverrides);
      applyMaterialFinish(config.materialFinish);
      // Q01: Rust already initializes the native icon. The queued effect above
      // reconciles it once after loading, without blocking local data reads.

      platforms = await api.listPlatforms();
      if (platforms.length === 0) {
        platforms = [
          { id: "pc", nom: "PC", actif: true },
          { id: "switch", nom: "Switch", actif: false },
        ];
        await api.savePlatforms(platforms);
      }
      if (shouldCheckLegacySwitch(platforms)) {
        try {
          const adjusted = hideLegacyEmptySwitch(platforms, await api.loadGames("switch"));
          if (adjusted) { await api.savePlatforms(adjusted); platforms = adjusted; }
        } catch (e) { void api.logError(`legacy platform visibility: ${String(e)}`).catch(() => {}); }
      }
      selectedPlatformId = visiblePlatforms(platforms)[0]?.id ?? null;

      session = await api.loadSession();
      if (selectedPlatformId) {
        library = await api.loadGames(selectedPlatformId);
      }
      historique = await api.loadHistorique();
      badges = await api.loadBadges();

      // Recalcule immédiatement (pas d'attente d'1s) depuis la date de fin
      // absolue rechargée du disque — c'est ce qui permet au compte à
      // rebours de "reprendre" correctement après une fermeture complète.
      remainingMs = computeRemainingMs(session.endsAt);
      // Do not start optional network work before local data has loaded.
      void checkUpdatesAtStartup(config);

    } catch (e) {
      erreur = String(e);
      void api.logError(`onMount: ${erreur}`).catch(() => {});
    } finally {
      loading = false;
      if (!erreur) startupMirror = true;
      // Confirmer le PREMIER affichage réel, pas seulement la réussite de la compilation Rust.
      // requestAnimationFrame attend que Svelte ait affiché la vue ou le message d'erreur.
      requestAnimationFrame(() => {
        if (document.querySelector("#app main")) {
          window.dispatchEvent(new Event("gamedraw:ready"));
        } else {
          window.dispatchEvent(new CustomEvent("gamedraw:fatal", {
            detail: "Le chargement a terminé, mais aucune vue Svelte n'est visible."
          }));
        }
      });
    }

  }

  let platformRequest = 0;
  async function changerPlateforme(id: string) {
    if (drawPending || tirageEnCours || compositeActive() || updateHandoffReserved()) return;
    const request = ++platformRequest;
    const next = await api.loadGames(id);
    if (request !== platformRequest || drawPending || tirageEnCours || compositeActive() || updateHandoffReserved()) return;
    // Never pair a new platform ID with the previous platform's in-memory games.
    selectedPlatformId = id;
    justTire = false;
    library = next;
  }

  async function setPlatformVisibility(id: string, enabled: boolean) {
    if (platformVisibilityBusy || drawPending || tirageEnCours || compositeActive() || updateHandoffReserved()) return;
    const plan = planPlatformVisibility(platforms, id, enabled, selectedPlatformId);
    if (!plan) return;
    platformVisibilityBusy = true;
    platformRequest++;
    drawPlatformRequest = null;
    try {
      await withComposite(async () => {
        // Read the replacement before saving visibility, so a failed load cannot strand the UI.
        const next = plan.selected === selectedPlatformId ? library : await api.loadGames(plan.selected);
        if (!next || next.platformId !== plan.selected) throw new Error("Platform unavailable");
        const chosen = plan.platforms.map(p => p.id === id ? {...p, visibilityChosen: true} : p);
        await api.savePlatforms(chosen);
        platforms = chosen;
        selectedPlatformId = plan.selected;
        library = next;
        justTire = false;
      });
    } catch (e) {
      showToast(tr(config.langue, "Impossible de modifier les plateformes. Réessaie.", "Could not change platforms. Please retry."), "warning");
      void api.logError(String(e)).catch(() => {});
    } finally { platformVisibilityBusy = false; }
  }

  // The draw rail owns only its latest pending platform request. The search
  // path retains its existing error handling and selection semantics.
  let drawPlatformRequest = $state<number | null>(null);
  async function selectDrawPlatform(id: string) {
    if (drawPending || tirageEnCours || compositeActive() || updateHandoffReserved()) return;
    const request = platformRequest + 1;
    drawPlatformRequest = request;
    try {
      await changerPlateforme(id);
    } catch (e) {
      if (request === platformRequest && vue === "tirage") {
        showToast(tr(config.langue, "Impossible de charger cette plateforme. Réessaie.", "Could not load this platform. Please try again."), "warning");
        void api.logError(String(e)).catch(() => {});
      }
    } finally {
      if (drawPlatformRequest === request) drawPlatformRequest = null;
    }
  }

  async function changerTheme(theme: ThemeName) {
    try { await majConfig({ ...config, theme }); }
    catch (e) {
      void api.logError(`theme: ${String(e)}`).catch(() => {});
      if (config.theme === theme) showToast(tr(config.langue, "Enregistrement du thème non confirmé. Change de thème puis réessaie.", "Theme save not confirmed. Switch themes and try again."), "warning");
    }
  }

  /** Callback partagé avec BibliothequeView : la bibliothèque doit rester en
   * phase avec la vue Tirage (pool restant, etc.), donc l'état vit ici et
   * pas dans le composant enfant. */
  async function majBibliotheque(lib: GameLibrary, durableFirst = false) {
    if (lib.platformId !== selectedPlatformId) throw new Error("La plateforme a changé ; sauvegarde refusée.");
    if (durableFirst) {
      await api.saveGames(lib);
      if (lib.platformId !== selectedPlatformId) throw new Error("La plateforme a changé après la sauvegarde.");
      library = lib;
    } else {
      library = lib;
      await api.saveGames(lib);
    }
    void verifierNouveauxBadges().catch(e => { void api.logError(String(e)).catch(() => {}); });
  }

  // Called within the import reservation, after the native JSON commit.
  // No second save of a potentially stale snapshot.
  function accepterBibliothequeImportee(lib: GameLibrary) {
    if (lib.platformId !== selectedPlatformId) throw new Error("La plateforme a changé ; redémarre GameDraw.");
    library = lib;
  }
  function terminerImportBibliotheque() {
    void verifierNouveauxBadges().catch(e => { void api.logError(String(e)).catch(() => {}); });
  }

  /** Importe les listes fournies dans les bonnes bibliothèques, y compris
   * depuis le .exe final. Pas de remplacement : les doublons sont ignorés.
   * Chaque plateforme est sauvegardée avant de passer à la suivante.
   */
  async function importerPacksInclus(id: PackInclusId): Promise<{ ajoutes: number; ignores: number }> {
    return withComposite(async () => {
    if (!availableIncludedPacks(platforms).includes(id)) throw new Error(tr(config.langue, "Catalogue masqué : active sa plateforme dans Mes plateformes.", "Hidden catalog: enable its platform in My platforms."));
    let ajoutes = 0;
    let ignores = 0;
    for (const pack of packsAImporter(id)) {
      const plateforme = platforms.find((p) => p.id === pack.plateforme);
      if (!plateforme) throw new Error(`Bibliothèque ${pack.plateforme} introuvable`);
      const existante = plateforme.id === selectedPlatformId && library
        ? library
        : await api.loadGames(plateforme.id);
      const resultat = importerLignes(existante, pack.lignes);
      const totalAjoutes = resultat.library.jeux.length - existante.jeux.length;
      if (totalAjoutes > 0) await api.saveGames(resultat.library);
      if (plateforme.id === selectedPlatformId && totalAjoutes > 0) {
        library = resultat.library;
      }
      ajoutes += totalAjoutes;
      ignores += resultat.ignores;
    }
    return { ajoutes, ignores };
    });
  }

  async function majConfig(cfg: AppConfig) {
    // Journal d'usage (v26) : mémorise les thèmes essayés pour le succès
    // "Esthète". Fait ici plutôt que dans le sélecteur de thème, pour
    // couvrir tous les chemins de changement (Options, en-tête, import...).
    if (cfg.theme && !cfg.themesEssayes.includes(cfg.theme)) {
      cfg = { ...cfg, themesEssayes: [...cfg.themesEssayes, cfg.theme] };
    }
    const previous = config;
    const oldConsent = startupConsentKeys(previous), newConsent = startupConsentKeys(cfg);
    if (oldConsent.check !== newConsent.check) startupCheckEpoch++;
    if (oldConsent.check !== newConsent.check || !cfg.updatesAutoCheck) availableUpdate = null;
    if (oldConsent.download !== newConsent.download) startupDownloadEpoch++;
    if (notificationChannels(previous, "session").windows !== notificationChannels(cfg, "session").windows) sessionNoticeEpoch++;
    if (notificationChannels(previous, "succes").windows !== notificationChannels(cfg, "succes").windows) badgeNoticeEpoch++;
    if (notificationChannels(previous, "update").windows !== notificationChannels(cfg, "update").windows) updateNoticeEpoch++;
    if ((toastType === "session" || toastType === "succes") && !notificationChannels(cfg, toastType).internal) closeToast();
    if (previous.drawDefaultManualStop !== cfg.drawDefaultManualStop) manualDrawOverride = null;
    config = cfg;
    if (previous.theme !== cfg.theme) applyTheme(cfg.theme);
    if (previous.densite !== cfg.densite) applyDensite(cfg.densite);
    if (previous.material !== cfg.material) applyMaterial(cfg.material);
    if (previous.materialOverrides !== cfg.materialOverrides) applyMaterialOverrides(cfg.materialOverrides);
    if (previous.materialFinish !== cfg.materialFinish) applyMaterialFinish(cfg.materialFinish);
    // Queue the snapshot before any asynchronous icon work: rapid theme changes
    // must not save an older configuration after a newer one.
    await api.saveConfig(cfg);
    // Seasonal icon synchronization is owned by the root effect above.
  }

  async function choisirLanguePremierLancement(langue: LangueApp, theme: ThemeName) {
    erreurChoixLangue = null;
    try {
      await majConfig({ ...config, langue, theme, updatesAutoCheck: false, updatesConsentAnswered: false });
      afficherChoixLanguePremierLancement = false;
      afficherChoixMisesAJourPremierLancement = true;
    } catch (e) {
      erreurChoixLangue = langue === "en"
        ? `Unable to save the language choice: ${String(e)}`
        : `Impossible d’enregistrer le choix de langue : ${String(e)}`;
      void api.logError(`premier_lancement_langue: ${String(e)}`);
    }
  }

  async function choisirMisesAJourPremierLancement(activer: boolean) {
    erreurChoixMisesAJour = null;
    try {
      const updated = { ...config, updatesAutoCheck: activer, updatesConsentAnswered: true };
      await majConfig(updated);
      afficherChoixMisesAJourPremierLancement = false;
      if (activer) void checkUpdatesAtStartup(updated);
    } catch (e) {
      erreurChoixMisesAJour = String(e);
      void api.logError(`premier_lancement_mises_a_jour: ${String(e)}`).catch(() => {});
    }
  }

  /** Fiche du jeu — partagée entre Bibliothèque, Backlog et Recherche
   * globale (une seule instance rendue au niveau racine, pas une par vue). */
  async function sauvegarderPatchFiche(gameId: string, patch: Partial<GameLibrary["jeux"][number]>, platformId = selectedPlatformId) {
    if (!library || library.platformId !== platformId || !library.jeux.some(j => j.id === gameId))
      throw new Error("La fiche ou la plateforme a changé ; aucune autre fiche n’a été modifiée.");
    await majBibliotheque(modifierJeu(library, gameId, patch));
  }

  function supprimerJeuFiche(gameId: string) {
    if (!library) return;
    void majBibliotheque(supprimerJeu(library, gameId));
    jeuOuvertId = null;
  }

  /** Ouvre la fiche d'un jeu — si le résultat vient d'une autre plateforme
   * que celle actuellement active (Recherche globale), on bascule dessus
   * d'abord : un seul jeu de données chargé à la fois, cohérent avec le
   * reste de l'architecture (pas de bibliothèques multiples en mémoire). */
  async function ouvrirJeuFiche(platformId: string, gameId: string) {
    if (vue !== "recherche" || drawPending || tirageEnCours || compositeActive() || updateHandoffReserved()) return;
    // The same-platform path must invalidate an older cross-platform read too.
    const request = platformRequest + 1;
    try {
      if (platformId !== selectedPlatformId) await changerPlateforme(platformId);
      else platformRequest++;
      if (request !== platformRequest || vue !== "recherche" || drawPending || tirageEnCours || compositeActive() || updateHandoffReserved()) return;
      if (selectedPlatformId === platformId && library?.jeux.some(j => j.id === gameId)) jeuOuvertId = gameId;
    } catch (e) {
      if (request !== platformRequest || vue !== "recherche") return;
      showToast(tr(config.langue, "Impossible d’ouvrir cette fiche. Réessaie.", "Could not open this game. Please try again."), "warning");
      void api.logError(String(e)).catch(() => {});
    }
  }

  async function effacerHistorique() {
    const confirme = await confirmer(tr(config.langue, "Effacer tout l'historique des tirages ? Cette action est irréversible.", "Delete the entire draw history? This action cannot be undone."));
    if (!confirme) return;
    historique = { ...EMPTY_HISTORIQUE, schemaVersion: historique.schemaVersion };
    await api.saveHistorique(historique);
  }

  async function majBadges(b: Badges) {
    const known = new Set(badges.debloquees.map(entry => entry.id));
    const nouveaux = b.debloquees.filter(entry => !known.has(entry.id)).map(entry => entry.id);
    const badgeCanvas = canvasEl;
    const badgeSession = session.drawnAt;
    badges = b;
    await api.saveBadges(b);
    const premier = highestCollectionBadge(nouveaux) ?? BADGE_DEFINITIONS.find((d) => d.id === nouveaux[0]);
    const channels = notificationChannels(config, "succes");
    if (premier && (channels.internal || channels.windows)) {
      const palierTxt = premier.palier ? ` (${LABELS_PALIER[premier.palier]})` : "";
      const message = `🏆 ${tr(config.langue, "Succès débloqué", "Achievement unlocked")} : ${premier.label}${palierTxt}`;
      if (channels.internal) showToast(message, "succes");

      const epoch = badgeNoticeEpoch;
      if (channels.windows) void notifyWindowsBestEffort(() => notificationChannels(config, "succes").windows && epoch === badgeNoticeEpoch, "GameDraw", message);

      // Do not replace an active draw effect, or schedule a stale one later.
      if (channels.internal && !document.hidden && canvasEl && canvasEl === badgeCanvas && session.drawnAt === badgeSession && !drawPending && !particlesRunning(canvasEl)) {
        void revealEffects.feuxArtifice(canvasEl, 1400);
      }
      if (channels.internal && config.sonsActifs && !drawPending && !document.hidden) jouerSon("succes", config.volumeSons);
    }
  }

  /** Vérification légère (bibliothèque de la plateforme active + historique
   * déjà en mémoire, pas de rechargement des autres plateformes) après un
   * tirage. Les succès "collection"/"explorateur" qui ont besoin de
   * TOUTES les plateformes se rattrapent à l'ouverture de l'onglet Succès. */
  async function verifierNouveauxBadges() {
    if (!library) return;
    const nbStatutsPerso = config.statuts.filter((s) => !s.integre).length;
    const sansAntiRepetition = !config.eviterRepetitions && historique.entrees.length > 0;
    const stats = calculerStatsPourBadges(historique, [library], nbStatutsPerso, sansAntiRepetition, {
      nbBadgesDebloques: badgeProgress(BADGE_DEFINITIONS, new Set(badges.debloquees.map(b => b.id))).count,
      nbThemesEssayes: config.themesEssayes.length,
      aUtiliseTirageMultiple: config.aUtiliseTirageMultiple,
      aUtiliseRouletteRusse: config.aUtiliseRouletteRusse,
      aUtiliseFiltres: config.aUtiliseFiltres,
    });
    const nouveaux = nouveauxBadges(badgesDebloquables(stats), badges.debloquees.map((b) => b.id));
    if (nouveaux.length === 0) return;
    const maintenant = new Date().toISOString();
    await majBadges({
      ...badges,
      debloquees: [...badges.debloquees, ...nouveaux.map((id) => ({ id, dateDebloquee: maintenant }))],
    });

  }

  let drawPending = $state(false);
  let drawSaving = $state(false);
  let manualWaiting = $state(false);
  let drawCancelled = $state(false);
  let drawButtonEl: HTMLButtonElement | undefined = $state();
  let manualMotion = $state(false);
  let manualGate: ReturnType<typeof createManualDrawGate> | null = null;
  let drawDisposed = false;
  // While waiting, only a single CSS transform can animate. The wait itself
  // never completes on visibility changes or motion preference changes.
  $effect(() => {
    if (!manualWaiting || config.fxPerformanceProfile === "eco") { manualMotion = false; return; }
    return observeChristmasVisibility(document, visible => { manualMotion = visible; });
  });
  function stopManualDraw() {
    if (!manualWaiting || !manualGate || !manualGate.stop()) return;
    manualWaiting = false;
  }
  function cancelManualDraw() {
    if (!manualWaiting || !manualGate || !manualGate.dispose()) return;
    manualWaiting = false;
  }
  function activateDrawButton() {
    if (manualWaiting) stopManualDraw();
    else void lancerTirage();
  }
  function manualDrawSelected() { return manualDrawOverride ?? (config.drawDefaultManualStop === true); }
  function setManualDraw(enabled: boolean) {
    if (drawPending || tirageEnCours || compositeActive() || updateHandoffReserved() || manualDrawSelected() === enabled) return;
    drawCancelled = false;
    manualDrawOverride = enabled;
  }
  const drawState = $derived(drawAvailability({
    platform: !!selectedPlatformId && !!library, platformLoading: drawPlatformRequest !== null,
    busy: drawPending || tirageEnCours, locked: verrouRouletteRusse, total: poolTotal, eligible: poolFiltreCount,
  }));
  async function lancerTirage() {
    if (drawState !== "ready" || drawDisposed || !selectedPlatformId || !library || !animContainerEl || compositeActive() || updateHandoffReserved()) return;
    if (persistenceStatus().sealed) {
      erreur = tr(config.langue, "Redémarre GameDraw avant un nouveau tirage.", "Restart GameDraw before another draw.");
      return;
    }
    drawPending = true;
    drawCancelled = false;
    const platformAtRequest = selectedPlatformId;
    erreur = null;
    const filtersWereOpen = panneauFiltresOuvert;
    let cancelledByUser = false;
    try {
      // Avertissement si une session chronométrée est encore active — le
      // tirage lui-même reste réel et déterminé juste après, seule la
      // confirmation est demandée en amont.
      if (remainingMs > 0 && config.avertirAvantNouveauTirage) {
        const confirme = await confirmer(tr(config.langue, "Une session est encore en cours. Lancer un nouveau tirage quand même ?", "A session is still active. Start a new draw anyway?"));
        if (!confirme) return;
      }

      if (drawDisposed || selectedPlatformId !== platformAtRequest || !animContainerEl || compositeActive() || updateHandoffReserved()) return;
      // Filtres appliqués AVANT le tirage (v24) : le pool est restreint, le
      // tirage reste un vrai hasard sur ce sous-ensemble.
      const poolFiltre = appliquerFiltres(library, filtres);
      if (poolFiltre.jeux.length === 0) {
        erreur = tr(config.langue, "Aucun jeu ne correspond aux filtres de tirage — assouplis-les dans le panneau Filtres.", "No games match the draw filters — adjust them in the Filters panel.");
        return;
      }

      // Résultat déjà déterminé AVANT toute animation (le tirage est réel,
      // pas mis en scène après coup) — seul l'affichage est différé.
      const nb = Math.max(1, config.nombreTirages);
      const multi = drawMultiple(poolFiltre, nb, config.eviterRepetitions);
      if (!multi) return;

      // drawMultiple travaille sur le pool FILTRÉ : il faut reporter les
      // dejaFait sur la bibliothèque complète, sinon les jeux exclus par les
      // filtres perdraient leur état.
      const majParId = new Map(multi.library.jeux.map((j) => [j.id, j]));
      const libraryComplete: GameLibrary = {
        ...library,
        jeux: library.jeux.map((j) => majParId.get(j.id) ?? (multi.cycleReset ? { ...j, dejaFait: false } : j)),
      };
      const result = { game: multi.games[0], library: libraryComplete, cycleReset: multi.cycleReset };
      const nextMultiple = multi.games.length > 1 ? multi.games.map(game => game.id) : [];

      // Journal d'usage (v26) — écrit une seule fois par fonctionnalité, et
      // seulement si la valeur change réellement (évite une écriture disque
      // à chaque tirage).
      const usageMaj: Partial<AppConfig> = {};
      if (multi.games.length > 1 && !config.aUtiliseTirageMultiple) usageMaj.aUtiliseTirageMultiple = true;
      if (config.rouletteRusse && !config.aUtiliseRouletteRusse) usageMaj.aUtiliseRouletteRusse = true;
      if (filtresActifs(filtres) && !config.aUtiliseFiltres) usageMaj.aUtiliseFiltres = true;

      const manual = manualDrawSelected();
      if (manual) panneauFiltresOuvert = false;
      platformRequest++;
      tirageEnCours = true;
      justTire = false;
      if (canvasEl) stopParticles(canvasEl);
      const drawContainer = animContainerEl;
      clearAnimationNodes(drawContainer);

      // Tics rythmés pendant l'animation — cadence qui ralentit
      // progressivement, comme une roue qui s'arrête. Nettoyé dans tous les
      // cas via le finally plus bas.
      if (!manual && config.sonsActifs && !prefersReducedMotion()) {
        let delaiTic = 90;
        const tic = () => {
          if (document.hidden || !drawContainer.isConnected || prefersReducedMotion()) { ticTimeout = null; return; }
          jouerSon("tic", config.volumeSons * 0.5);
          delaiTic = Math.min(delaiTic * 1.13, 380);
          ticTimeout = setTimeout(tic, delaiTic);
        };
        ticTimeout = setTimeout(tic, delaiTic);
      }
      if (manual) {
        const gate = createManualDrawGate();
        manualGate = gate;
        manualWaiting = true;
        const reveal = await gate.promise;
        manualWaiting = false;
        manualGate = null;
        if (!reveal || drawDisposed) {
          if (!reveal && !drawDisposed) {
            cancelledByUser = true;
            panneauFiltresOuvert = filtersWereOpen;
            drawCancelled = true;
          }
          return;
        }
      } else try {
        if (!prefersReducedMotion()) await drawAnimations[config.animationStyle]({
          container: drawContainer,
          duration: config.animationDurationMs,
          winner: result.game.nom,
          sample: document.hidden ? [] : sampleNames(result.library, 8, result.game.id),
        });
      } catch (e) {
        // Presentation failure must not discard an already selected result.
        void api.logError(`animation tirage: ${String(e)}`).catch(() => {});
      }
      clearAnimationNodes(drawContainer);
      if (ticTimeout) { clearTimeout(ticTimeout); ticTimeout = null; }

      if (drawDisposed) return;
      const objectifMinutes = objectifEnMinutes(config.objectifParDefaut);
      const nextSession: DrawSession = {
        schemaVersion: SCHEMA_VERSION,
        platformId: platformAtRequest,
        gameId: result.game.id,
        drawnAt: new Date().toISOString(),
        goalMinutes: objectifMinutes,
        endsAt: computeEndsAt(objectifMinutes),
      };
      const nextHistorique: Historique = {
        ...historique,
        entrees: [
          ...historique.entrees,
          {
            platformId: platformAtRequest,
            gameId: result.game.id,
            nom: result.game.nom,
            drawnAt: nextSession.drawnAt!,
            goalMinutes: objectifMinutes,
          },
        ].slice(-Math.max(1, config.nombreHistorique)),
      };
      // Publish the result only after the native transaction has completed.
      drawSaving = true;
      await api.commitDraw(result.library, nextSession, nextHistorique);
      drawSaving = false;
      library = result.library;
      session = nextSession;
      historique = nextHistorique;
      drawnIds = nextMultiple;
      if (Object.keys(usageMaj).length > 0) void majConfig({ ...config, ...usageMaj }).catch(e => { void api.logError(String(e)).catch(() => {}); });
      remainingMs = computeRemainingMs(session.endsAt);
      void verifierNouveauxBadges().catch(e => { void api.logError(String(e)).catch(() => {}); });

      // Measure the actual result panel, not the preceding animation container.
      if (animContainerEl) clearAnimationNodes(animContainerEl);
      tirageEnCours = false;
      await tick();
      justTire = !prefersReducedMotion() && !document.hidden;
      // Only decorative layers animate; the cover stays still.
      try {
        if (canvasEl && justTire) void revealEffects[christmasReveal(config.revealEffect, config.christmas)](canvasEl, config.revealDurationMs)
          .catch(e => { void api.logError(`effet révélation: ${String(e)}`).catch(() => {}); });
        if (config.sonsActifs && !document.hidden) jouerSon("revelation", config.volumeSons);
      } catch (e) {
        void api.logError(`effet révélation: ${String(e)}`).catch(() => {});
      }
    } catch (e) {
      erreur = String(e);
      void api.logError(`lancerTirage: ${erreur}`).catch(() => {});
    } finally {
      // Arrêt des tics dans TOUS les cas (succès, erreur, pool vide) —
      // sinon ils continueraient indéfiniment après le tirage.
      if (ticTimeout) {
        clearTimeout(ticTimeout);
        ticTimeout = null;
      }
      if (animContainerEl) clearAnimationNodes(animContainerEl);
      manualGate?.dispose();
      manualGate = null;
      manualWaiting = false;
      drawSaving = false;
      tirageEnCours = false;
      drawPending = false;
      if (cancelledByUser && !drawDisposed) {
        await tick();
        if (!drawPending && !drawDisposed) drawButtonEl?.focus();
      }
    }
  }
</script>

<svelte:window onkeydown={gererRaccourci} />

<!-- Une seule barre haute : thème GameDraw + navigation + contrôles natifs.
     La zone brand / l'espace libre restent déplaçables en mode frameless. -->
<div class="window-chrome" class:seasonal-chrome={seasonalEnabled} data-tauri-drag-region use:motionHeader>
  <span class="header-sheen-clip" aria-hidden="true"><span class="header-sheen" data-header-sheen></span></span>
  <div class="brand" data-tauri-drag-region>
    <span class="brand-logo" data-tauri-drag-region aria-hidden="true"><svg class="brand-crystal" viewBox="0 0 36 36" fill="none"><path d="M4 13V9a5 5 0 0 1 5-5h7M32 23v4a5 5 0 0 1-5 5h-7" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" opacity=".8"/><path d="M8 28 28 8" stroke="currentColor" stroke-width=".8" opacity=".14"/></svg><Gamepad2 class="brand-glyph" size={21} strokeWidth={1.9} />{#if seasonalEnabled}<svg class="brand-santa-hat" viewBox="0 0 42 27" fill="none" aria-hidden="true">
      <defs>
        <linearGradient id="gdVelvet" x2=".8" y2="1"><stop stop-color="#ff7965"/><stop offset=".46" stop-color="#e33142"/><stop offset="1" stop-color="#90142e"/></linearGradient>
        <linearGradient id="gdFur" x2="0" y2="1"><stop stop-color="#fff"/><stop offset=".6" stop-color="#fff6e8"/><stop offset="1" stop-color="#dbbec0"/></linearGradient>
      </defs>
      <path d="M4 17Q12 -1 26 2Q35 3 38 15L33 17Q30 11 26 11L28 19Z" fill="url(#gdVelvet)" stroke="#891934" stroke-width=".8"/>
      <path d="M11 12Q16 5 23 5" stroke="#ffa999" stroke-linecap="round" stroke-width="1.6"/>
      <path d="M20 15Q26 12 26 7Q25 12 33 15L27 12L28 17Z" fill="#89152f"/>
      <path d="M4 15Q13 11 27 15C32 16 31 24 26 23Q15 20 5 23C0 24 -1 17 4 15Z" fill="url(#gdFur)" stroke="#b48b89" stroke-width=".8"/>
      <circle cx="36" cy="17" r="5" fill="url(#gdFur)" stroke="#bc9996" stroke-width=".8"/>
    </svg>{/if}</span>
    <h1 data-tauri-drag-region>GameDraw</h1>
  </div>
  <div class="window-navigation">
    {#if !loading}
      <nav class="onglets" use:motionNavigation aria-label={tr(config.langue, "Navigation principale", "Main navigation")}>
          <span class="nav-motion-rail" data-nav-rail aria-hidden="true"></span>
          <button class="onglet" class:active={vue === "tirage"} aria-current={vue === "tirage" ? "page" : undefined} onclick={() => allerVue("tirage")}><Dices size={15} aria-hidden="true"/><span>{tr(config.langue, "Tirage", "Draw")}</span></button>
          {#if !estMasque("bibliotheque")}
            <button class="onglet" class:active={vue === "bibliotheque"} aria-current={vue === "bibliotheque" ? "page" : undefined} onclick={() => allerVue("bibliotheque")}>
              <LibraryBig size={15} aria-hidden="true"/><span>{tr(config.langue, "Bibliothèque", "Library")}</span>
            </button>
          {/if}
          {#if !estMasque("backlog")}
            <button class="onglet" class:active={vue === "backlog"} aria-current={vue === "backlog" ? "page" : undefined} onclick={() => allerVue("backlog")}><LayoutGrid size={15} aria-hidden="true"/><span>Backlog</span></button>
          {/if}
          {#if !estMasque("statistiques")}
            <button class="onglet" class:active={vue === "statistiques"} aria-current={vue === "statistiques" ? "page" : undefined} onclick={() => allerVue("statistiques")}>
              <Activity size={15} aria-hidden="true"/><span>{tr(config.langue, "Stats", "Stats")}</span>
            </button>
          {/if}
          {#if !estMasque("recherche")}
            <button class="onglet" class:active={vue === "recherche"} aria-current={vue === "recherche" ? "page" : undefined} onclick={() => allerVue("recherche")}>
              <Search size={15} aria-hidden="true"/><span>{tr(config.langue, "Recherche", "Search")}</span>
            </button>
          {/if}
          <button class="onglet" class:active={vue === "options"} aria-current={vue === "options" ? "page" : undefined} onclick={() => allerVue("options")}>
            <Settings size={15} aria-hidden="true"/><span>{tr(config.langue, "Options", "Settings")}</span>
          </button>
      </nav>
      {#if config.afficherSelecteurTheme}
        <ThemePicker langue={config.langue} value={config.theme} onChange={changerTheme} />
      {/if}
    {/if}
  </div>
  <div class="window-drag-space" data-tauri-drag-region aria-hidden="true"></div>
  <WindowControls onRequestClose={() => void requestClose()} langue={config.langue} />
</div>

{#if startupMirror}
  <div class="startup-mirror" aria-hidden="true" onanimationend={() => (startupMirror = false)}></div>
{/if}
<main>
  {#if greeting}
    <section class="gd-seasonal-greeting" class:festive={greeting === "christmas" && seasonalVisible} class:new-year={greeting === "new-year"} aria-label={greeting === "christmas" ? tr(config.langue,"Joyeux Noël","Merry Christmas") : tr(config.langue,"Bonne année","Happy New Year")}>
      <svg viewBox="0 0 70 70" width="58" height="58" aria-hidden="true" fill="none">
        <circle cx="35" cy="35" r="29" stroke="currentColor" stroke-opacity=".25"/>
        <circle cx="35" cy="35" r="23" stroke="currentColor" stroke-opacity=".45" stroke-dasharray="1 5"/>
        <path d="M35 10V60M13.3 22.5L56.7 47.5M13.3 47.5L56.7 22.5M29 15L35 21L41 15M29 55L35 49L41 55M14 30L23 28L21 19M56 40L47 42L49 51M14 40L23 42L21 51M56 30L47 28L49 19" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
        <circle cx="35" cy="35" r="3" fill="currentColor"/>
      </svg>
      <div><p>{greeting === "christmas" ? tr(config.langue,"25 DÉCEMBRE · GAME DRAW","DECEMBER 25 · GAME DRAW") : `${tr(config.langue,"1ER JANVIER","JANUARY 1")} · ${seasonalDate.getFullYear()}`}</p><h2>{greeting === "christmas" ? tr(config.langue,"Joyeux Noël !","Merry Christmas!") : `${tr(config.langue,"Bonne année","Happy New Year")} ${seasonalDate.getFullYear()} !`}</h2><span>{tr(config.langue,"De beaux moments de jeu t’attendent.","Wonderful gaming moments await.")}</span></div>
      <svg viewBox="0 0 60 60" width="48" height="48" aria-hidden="true" fill="none"><path d="M30 4Q30 30 56 30Q30 30 30 56Q30 30 4 30Q30 30 30 4Z" stroke="currentColor" stroke-width="1.3"/><path d="M47 3V19M39 11H55M12 43V55M6 49H18" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/></svg>
    </section>
  {/if}
  {#if seasonalEnabled && (christmas.garland || christmas.tree || christmas.santa !== "off")}
    <ChristmasDecor settings={christmas} profile={config.fxPerformanceProfile} visible={seasonalVisible} layer="ribbon" />
  {/if}
  {#if !loading && availableUpdate && config.updatesAutoCheck && notificationChannels(config, "update").internal}
    <UpdateNotification
      release={availableUpdate}
      currentVersion={APP_VERSION}
      langue={config.langue}
      onDetails={async () => {
        allerVue("options");
        if (vue !== "options") return;
        const request = ++focusUpdates;
        await tick();
        // Repeated clicks reopen the existing updates category. Do not scroll
        // a different view if navigation changed while Svelte was updating.
        if (vue === "options" && focusUpdates === request) {
          document.getElementById("gamedraw-update-download")?.scrollIntoView({ behavior: motionScrollBehavior(), block: "center" });
        }
      }}
      onDismiss={() => (availableUpdate = null)}
    />
  {/if}
  {#if loading}
    <p class="etat">{tr(config.langue, "Chargement…", "Loading…")}</p>
  {:else}
    <div class="rule" class:seasonal-rule={seasonalEnabled}></div>

    <!-- Keyed views replay the finite WAAPI entrance; it cancels on input,
         reduced-motion changes, visibility changes and destruction. -->
    {#if config.transitionOnglets === "aucune"}
      <div class="vue-fondu">
        {@render contenuVue()}
      </div>
    {:else if config.transitionOnglets === "fondu"}
      {#key vue}
        <div class="vue-fondu" use:motionView={0}>
          {@render contenuVue()}
        </div>
      {/key}
    {:else}
      {#key vue}
        <div class="vue-fondu" use:motionView={sensNavigation}>
          {@render contenuVue()}
        </div>
      {/key}
    {/if}
  {/if}
</main>
{#if !loading && !jeuOuvertId && !dialogConfirmation && !toastMessage && !afficherChoixLanguePremierLancement && !afficherChoixMisesAJourPremierLancement}
  <BackToTop langue={config.langue} />
{/if}

<!-- Viewport snow must be a sibling of main and the sticky header: main creates
     its own stacking context. This layer never captures pointer input. -->
{#if seasonalEnabled && christmas.snow}
  <ChristmasDecor settings={christmas} profile={config.fxPerformanceProfile} visible={seasonalVisible} layer="snow" />
{/if}

{#if afficherChoixLanguePremierLancement && !loading}
  <LanguageSetupDialog
    detectedLang={langueSystemeDetectee}
    currentLang={config.langue}
    currentTheme={config.theme}
    errorMessage={erreurChoixLangue}
    onChoose={choisirLanguePremierLancement}
  />
{/if}
{#if afficherChoixMisesAJourPremierLancement && !afficherChoixLanguePremierLancement && !loading}
  <UpdatesFirstRunDialog langue={config.langue} errorMessage={erreurChoixMisesAJour} onChoose={choisirMisesAJourPremierLancement}/>
{/if}

{#snippet contenuVue()}
    {#if vue === "tirage"}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="zone-accueil" oncontextmenu={ouvrirMenuAccueil}>
    <!-- Récap d'accueil (v25) : l'état du backlog en un coup d'oeil, en haut
         de l'onglet d'arrivée plutôt qu'en 7e onglet — l'info doit venir à
         l'utilisateur, pas l'inverse. Masqué pendant un tirage pour ne pas
         voler la vedette à l'animation. -->
    {#if !tirageEnCours && recapVisible}
      <section class="recap" transition:fade={{ duration: motionDuration(180) }}>
        {#if !blocRecapMasque("poolRestant")}
          <div class="bloc-recap">
            <p class="valeur-recap">{poolRestant}</p>
            <p class="label-recap">{tr(config.langue, "à découvrir", "to discover")}</p>
          </div>
        {/if}
        {#if !blocRecapMasque("enCours")}
          <div class="bloc-recap">
            <p class="valeur-recap">{nbEnCours}</p>
            <p class="label-recap">{tr(config.langue, "en cours", "in progress")}</p>
          </div>
        {/if}
        {#if !blocRecapMasque("termines")}
          <div class="bloc-recap">
            <p class="valeur-recap">{nbTermines}</p>
            <p class="label-recap">{tr(config.langue, "terminés", "completed")}</p>
          </div>
        {/if}
        {#if !blocRecapMasque("tirages")}
          <div class="bloc-recap">
            <p class="valeur-recap">{historique.entrees.length}</p>
            <p class="label-recap">{tr(config.langue, "tirages", "draws")}</p>
          </div>
        {/if}
        {#if dernierTirageTexte && !blocRecapMasque("dernierTirage")}
          <p class="dernier-tirage">{tr(config.langue, "Dernier tirage", "Last draw")} : {dernierTirageTexte}</p>
        {/if}
      </section>
    {/if}

    <div class="stage">
      <section class="rail glass" aria-busy={drawPlatformRequest !== null}>
        {#if activePlatforms.length > 1}
        <div class="draw-rail-heading">
          <span class="draw-rail-icon" aria-hidden="true"><Gamepad2 size={18} strokeWidth={1.8} /></span>
          <div><p class="eyebrow">{tr(config.langue, "Plateforme", "Platform")}</p></div>
        </div>
        <div class="chips">
          {#each activePlatforms as p}
            <button
              class="chip"
              class:active={p.id === selectedPlatformId}
              aria-pressed={p.id === selectedPlatformId}
              disabled={drawPending || tirageEnCours}
              onclick={() => selectDrawPlatform(p.id)}
            >
              {#if p.id === selectedPlatformId}<Check size={14} aria-hidden="true" />{/if}
              {p.nom}
            </button>
          {/each}
        </div>

        {/if}
        {#if library}
          <div class="draw-pool-heading">
            <p class="eyebrow pool-label">{tr(config.langue, "Pool restant", "Remaining pool")}</p>
            <p class="pool-count mono">{poolRestant} / {poolTotal}</p>
          </div>
          <div class="pool-bar" role="progressbar" aria-label={tr(config.langue, "Pool restant", "Remaining pool")} aria-valuenow={poolPct} aria-valuetext={`${poolRestant} / ${poolTotal}`}>
            <div class="pool-fill" style="width: {poolPct}%"></div>
          </div>
        {/if}
      </section>

      <section
        class="reveal glass"
        class:flash={justTire}
        data-result-material={resultMaterial}
      >
        <div class="reveal-sheen" aria-hidden="true"></div>
        <canvas class="burst" aria-hidden="true" bind:this={canvasEl} width="1" height="1" data-gd-fx-profile={config.fxPerformanceProfile ?? "classic"}></canvas>
        <div class="anim-container" class:hidden={!tirageEnCours || manualWaiting} bind:this={animContainerEl}></div>
        {#if manualWaiting}
          <div class="manual-draw-wheel" aria-hidden="true">
            <svg viewBox="0 0 96 96" fill="none">
              <circle cx="48" cy="48" r="44" stroke="currentColor" stroke-opacity=".22" stroke-dasharray="2 5" />
              <g class="manual-draw-rotor" class:running={manualMotion}>
                <circle cx="48" cy="48" r="35" stroke="currentColor" stroke-opacity=".22" stroke-width="9" stroke-dasharray="24 3.49" />
                <path d="M48 13a35 35 0 0 1 32.34 21.6" stroke="currentColor" stroke-width="9" stroke-linecap="round" />
                <circle cx="48" cy="13" r="3" fill="currentColor" />
              </g>
              <circle cx="48" cy="48" r="24" stroke="currentColor" stroke-opacity=".32" />
              <path d="m42 37 17 5-5 17-17-5z" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" />
              <circle cx="43" cy="46" r="1.8" fill="currentColor"/><circle cx="52" cy="49" r="1.8" fill="currentColor"/>
              <path d="m44 1 4 9 4-9" fill="currentColor" />
            </svg>
          </div>
        {/if}
        {#if tirageEnCours}
          <p class="eyebrow" role="status">{drawSaving ? tr(config.langue, "Enregistrement du tirage…", "Saving draw…") : manualWaiting ? tr(config.langue, "À toi d’arrêter le tirage !", "Stop the draw whenever you’re ready!") : tr(config.langue, "Tirage en cours…", "Drawing…")}</p>
        {:else if jeuTire}
          <p class="eyebrow reveal-label">
            <svg class="result-seal" viewBox="0 0 24 24" fill="none" aria-hidden="true" use:drawResultMotion={justTire}>
              <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-opacity=".25" stroke-width="1.5" />
              <circle data-result-ring cx="12" cy="12" r="9" pathLength="1" stroke="currentColor" stroke-width="1.5" stroke-dasharray="1" stroke-linecap="round" transform="rotate(-90 12 12)" />
              <path d="m8 12 2.5 2.5L16 9" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
            {tr(config.langue, "Résultat du tirage", "Draw result")}
          </p>
          <div class="result-layout" class:has-cover={config.afficherCoverResultat && !!jeuTire.cover}>
          {#if config.afficherCoverResultat && jeuTire.cover}
            <!-- Jaquette du jeu tiré (v27) — cliquable pour ouvrir la fiche,
                 puisque c'est le geste naturel qu'on tente en la voyant. -->
            <button class="cover-resultat" onclick={() => (jeuOuvertId = jeuTire.id)} title={tr(config.langue, "Ouvrir la fiche", "Open game details")}>
              <CoverImage path={jeuTire.cover} alt={jeuTire.nom} variant="result" ambient={resultMaterial !== "soft-touch" && resultMaterial !== "velvet" && (config.fxPerformanceProfile === "premium" || config.fxPerformanceProfile === "ultra")} finish="preference" />
            </button>
          {/if}
          <div class="result-body">
          <p class="nom-jeu" role="status">{jeuTire.nom}</p>
          <div class="result-actions">
            <button type="button" class="draw-details" onclick={() => (jeuOuvertId = jeuTire.id)}>
              {tr(config.langue, "Ouvrir la fiche", "Open game details")}
              <svg viewBox="0 0 16 16" fill="none" aria-hidden="true"><path d="m6 4 4 4-4 4" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" /></svg>
            </button>
          </div>
          {#if drawAlternatives.length > 0}
            <!-- The first game alone owns the session; alternatives open details. -->
            <div class="autres-tires">
              <div class="alternatives-heading">
                <p class="eyebrow">{tr(config.langue, "Aussi tirés", "Also drawn")}</p>
                <span class="alternatives-count">{drawAlternatives.length}</span>
              </div>
              <div class="liste-autres">
                {#each drawAlternatives as { game, position } (game.id)}
                  <button type="button" class="autre-tire" onclick={() => (jeuOuvertId = game.id)}>
                    <span class="alternative-rank" aria-hidden="true">{String(position).padStart(2, "0")}</span>
                    <span class="alternative-name">{game.nom}</span>
                    <svg class="alternative-arrow" viewBox="0 0 16 16" fill="none" aria-hidden="true"><path d="m6 4 4 4-4 4" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" /></svg>
                  </button>
                {/each}
              </div>
            </div>
          {/if}
          {#if session.endsAt}
            <p class="countdown mono" role="timer" aria-label={tr(config.langue, "Temps restant", "Time remaining")} class:attention={phase === "attention"} class:urgent={phase === "urgent"} class:termine={phase === "termine"}>
              <span class="chrono-medallion" aria-hidden="true"><Timer size={16} strokeWidth={2.2} /></span>
              <span>{phase === "termine" ? tr(config.langue, "Session terminée", "Session finished") : formatDuration(remainingMs)}</span>
              {#if phase === "attention"}<span class="chrono-phase attention-label">{tr(config.langue, "Dernière moitié", "Second half")}</span>{/if}
              {#if phase === "urgent"}<span class="chrono-phase">{tr(config.langue, "Fin proche", "Ending soon")}</span>{/if}
            </p>
            <!-- Mise en scène du temps qui passe (v28) : plusieurs styles au
                 choix, tous alimentés par le même pctTempsRestant. -->
            {#if config.styleChrono === "bombe"}
              <div class="chrono-bombe" aria-hidden="true" class:urgent={phase === "urgent"} class:termine={phase === "termine"}>
                <div class="meche-piste">
                  <div class="meche-restante" style="width: {pctTempsRestant}%"></div>
                  {#if phase !== "termine"}
                    <span class="etincelle-meche" style="left: {pctTempsRestant}%"></span>
                  {/if}
                </div>
                <svg class="icone-bombe" viewBox="0 0 32 32" fill="none" aria-hidden="true">
                  {#if phase === "termine"}
                    <path d="m16 2 3 8 8-4-3 9 7 3-9 3 2 8-8-5-6 6 1-9-9-3 9-4-2-8 7 4Z" fill="currentColor" opacity=".20" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>
                    <path d="m12 16 3 3 5-6" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
                  {:else}
                    <circle cx="14" cy="19" r="10" fill="currentColor" fill-opacity=".16" stroke="currentColor" stroke-width="1.7"/>
                    <path d="M9 15a6 6 0 0 1 4-2M19 11l2-4 4 2-2 4M23 7l2-3 3 1" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>
                  {/if}
                </svg>
              </div>
            {:else if config.styleChrono === "sablier"}
              <div class="chrono-sablier" aria-hidden="true" class:urgent={phase === "urgent"} class:termine={phase === "termine"}>
                <div class="verre-sablier">
                  <div class="sable" style="height: {pctTempsRestant}%"></div>
                </div>
                <svg class="icone-sablier" viewBox="0 0 32 32" fill="none" aria-hidden="true">
                  <path d="M7 3h18M7 29h18M10 3v5c0 4 3 6 6 8-3 2-6 4-6 8v5M22 3v5c0 4-3 6-6 8 3 2 6 4 6 8v5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>
                  <path d="m12 26 4-5 4 5Z" fill="currentColor" opacity=".65"/>
                </svg>
              </div>
            {:else if config.styleChrono === "segments"}
              <div class="chrono-segments" aria-hidden="true" class:urgent={phase === "urgent"}>
                {#each Array(20) as _, i}
                  <!-- Segments allumés proportionnellement au temps restant :
                       le dernier s'éteint pile à zéro, avec remplissage partiel. -->
                  <div class="segment" class:eteint={segmentPercent(pctTempsRestant, i) === 0} style={`--segment-fill: ${segmentPercent(pctTempsRestant, i)}%`}></div>
                {/each}
              </div>
            {:else if config.styleChrono !== "aucun"}
              <div
                class="barre-chrono"
                aria-hidden="true"
                class:attention={phase === "attention"}
                class:urgent={phase === "urgent"}
                class:termine={phase === "termine"}
                class:arc-en-ciel={config.styleChrono === "arcEnCiel"}
                class:defilant={config.styleChrono === "defilant"}
              >
                <div class="remplissage-chrono" style="width: {pctTempsRestant}%"></div>
              </div>
            {/if}
          {/if}

          </div>
          </div>
        {:else if poolTotal === 0}
          <p class="eyebrow">{tr(config.langue, "Pool vide", "Empty pool")}</p>
          <p class="placeholder">
            {tr(config.langue, "Aucun jeu dans cette plateforme.", "No games on this platform.")}<br />{tr(config.langue, "Ajoute-en depuis l'onglet", "Add some from the")}
            <button class="lien-biblio" onclick={() => allerVue("bibliotheque")}>{tr(config.langue, "Bibliothèque", "Library")}</button>.
          </p>
        {:else}
          <div class="draw-wait-emblem" aria-hidden="true">
            <svg class="draw-wait-orbit" viewBox="0 0 80 80" fill="none"><circle cx="40" cy="40" r="34" stroke="currentColor" opacity=".17" stroke-dasharray="3 5"/><circle cx="40" cy="40" r="27" stroke="currentColor" opacity=".33"/><path d="M40 1v9M40 70v9M1 40h9M70 40h9" stroke="currentColor" opacity=".5" stroke-linecap="round"/></svg>
            <span><Dices size={27} strokeWidth={1.7} /></span>
          </div>
          <p class="eyebrow">{tr(config.langue, "En attente", "Waiting")}</p>
          <p class="placeholder">{tr(config.langue, "Lance un tirage pour révéler un jeu.", "Start a draw to reveal a game.")}</p>
        {/if}
      </section>
    </div>

    <div class="zone-filtres">
      <div class="draw-tools">
      <button class="btn-filtres" bind:this={filterTrigger} type="button" class:actif={filtresActifs(filtres)} aria-expanded={panneauFiltresOuvert} aria-controls={panneauFiltresOuvert ? "draw-filters" : undefined} disabled={manualWaiting} onclick={() => (panneauFiltresOuvert = !panneauFiltresOuvert)}>
        <span class="filter-trigger-icon"><SlidersHorizontal size={16} strokeWidth={2} aria-hidden="true" /></span>
        <span>{tr(config.langue, "Filtres", "Filters")}</span>
        {#if filtresActifs(filtres)}
          <span class="filter-active-label"><Check size={12} aria-hidden="true"/>{tr(config.langue, "Actifs", "Active")}</span>
          {#if library && drawPlatformRequest === null && !panneauFiltresOuvert}
            <span class="filter-eligible-label"><span class="mono">{poolFiltreCount} / {poolTotal}</span> {tr(config.langue, "éligibles", "eligible")}</span>
          {/if}
        {/if}
        <ChevronDown size={16} class="filter-chevron" aria-hidden="true"/>
      </button>

      </div>
      {#if panneauFiltresOuvert}
        <div id="draw-filters" class="panneau-filtres" transition:fly={{ y: -8, duration: motionDuration(160) }}>
          <header class="filter-heading">
            <span class="filter-emblem gd-emblem" aria-hidden="true"><SlidersHorizontal size={20} strokeWidth={1.8}/></span>
            <div class="filter-heading-copy"><strong>{tr(config.langue, "Affiner le tirage", "Refine the draw")}</strong></div>
            <button type="button" class="gd-dialog-close" onclick={closeDrawFilters} aria-label={tr(config.langue, "Replier les filtres", "Collapse filters")} title={tr(config.langue, "Replier les filtres", "Collapse filters")}><X size={18} aria-hidden="true"/></button>
          </header>
          <p class="aide-filtres">
            {tr(config.langue, "Restreint le pool avant le tirage. Non conservé au redémarrage — c'est un réglage de séance, pas une préférence.", "Restricts the pool before drawing. It is not kept after restart — this is a session setting, not a preference.")}
          </p>
          <label class="ligne-filtre">
            <input type="checkbox" checked={filtres.exclureTermines} onchange={(e) => (filtres = { ...filtres, exclureTermines: e.currentTarget.checked })} />
            {tr(config.langue, "Exclure les jeux terminés et abandonnés", "Exclude completed and abandoned games")}
          </label>
          <label class="ligne-filtre">
            <input type="checkbox" checked={filtres.seulementEnvie} onchange={(e) => (filtres = { ...filtres, seulementEnvie: e.currentTarget.checked })} />
            {tr(config.langue, "Seulement les jeux « envie de faire »", "Only games marked as want to play")}
          </label>

          <p class="eyebrow">{tr(config.langue, "Statuts", "Statuses")}</p>
          <div class="chips-filtre">
            {#each config.statuts.filter((s) => s.visible) as s}
              <button
                class="chip-filtre"
                class:active={filtres.statuts.includes(s.id)}
                aria-pressed={filtres.statuts.includes(s.id)}
                onclick={() => (filtres = { ...filtres, statuts: filtres.statuts.includes(s.id) ? filtres.statuts.filter((x) => x !== s.id) : [...filtres.statuts, s.id] })}
              >
                {#if filtres.statuts.includes(s.id)}<Check size={13} aria-hidden="true"/>{/if}<span>{labelStatut(config.langue, s.id, s.label, s.integre)}</span>
              </button>
            {/each}
          </div>

          {#if tagsDisponibles.length > 0}
            <p class="eyebrow">Tags</p>
            <div class="chips-filtre">
              {#each tagsDisponibles as t}
                <button
                  class="chip-filtre"
                  class:active={filtres.tags.includes(t)}
                  aria-pressed={filtres.tags.includes(t)}
                  onclick={() => (filtres = { ...filtres, tags: filtres.tags.includes(t) ? filtres.tags.filter((x) => x !== t) : [...filtres.tags, t] })}
                >
                  {#if filtres.tags.includes(t)}<Check size={13} aria-hidden="true"/>{/if}<span>{t}</span>
                </button>
              {/each}
            </div>
          {/if}

          <div class="pied-filtres">
            <span class="compte-filtre" role="status"><strong class="mono">{poolFiltreCount}</strong><span>{config.langue === "en" ? `eligible game${poolFiltreCount !== 1 ? "s" : ""}` : `jeu${poolFiltreCount > 1 ? "x" : ""} éligible${poolFiltreCount > 1 ? "s" : ""}`}</span></span>
            {#if filtresActifs(filtres)}
              <button class="btn-reset-filtres" onclick={() => (filtres = { ...FILTRES_VIDES })}>{tr(config.langue, "Tout effacer", "Clear all")}</button>
            {/if}
          </div>
        </div>
      {/if}
    </div>

    <button
      type="button"
      class="tirer gd-glossy-primary"
      bind:this={drawButtonEl}
      onclick={activateDrawButton}
      onkeydown={e => { if (e.repeat && (e.key === "Enter" || e.code === "Space")) e.preventDefault(); }}
      disabled={drawState !== "ready" && !manualWaiting}
      title={!manualWaiting && verrouRouletteRusse ? tr(config.langue, "Mode roulette russe : termine la session en cours avant de retirer", "Russian roulette mode: finish the current session before drawing again") : ""}
    >
      {#if manualWaiting}
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" aria-hidden="true"><rect x="5" y="5" width="14" height="14" rx="3" stroke="currentColor" stroke-width="2"/><rect x="9" y="9" width="6" height="6" rx="1" fill="currentColor"/></svg>
        {tr(config.langue, "Arrêter le tirage", "Stop draw")}
      {:else}
        <Dices size={20} strokeWidth={2.2} class={tirageEnCours && !manualDrawSelected() ? "spin" : ""} />
      {#if tirageEnCours}
        {drawSaving ? tr(config.langue, "Enregistrement…", "Saving…") : tr(config.langue, "Tirage…", "Drawing…")}
      {:else if verrouRouletteRusse}
        {tr(config.langue, "Session en cours (roulette russe)", "Session in progress (Russian roulette)")}
      {:else if config.nombreTirages > 1}
        {config.langue === "en" ? `Draw ${config.nombreTirages} games` : `Tirer ${config.nombreTirages} jeux`}
      {:else}
        {tr(config.langue, "Lancer le tirage", "Start draw")}
      {/if}
      {/if}
    </button>
    {#if manualWaiting}
      <div class="draw-manual-actions">
        <button type="button" class="draw-cancel" onclick={cancelManualDraw}>{tr(config.langue, "Annuler le tirage", "Cancel draw")}</button>
        <p class="draw-mode-hint">{tr(config.langue, "Annuler ne change ni l’historique ni la session précédente.", "Cancel leaves your history and previous session unchanged.")}</p>
      </div>
    {:else if drawCancelled && !tirageEnCours}
      <p class="draw-mode-hint" role="status">{tr(config.langue, "Tirage annulé. Aucun résultat enregistré.", "Draw cancelled. No result saved.")}</p>
    {:else if manualDrawSelected() && !tirageEnCours}
      <p class="draw-mode-hint">{tr(config.langue, "Lance le tirage, puis arrête-le quand tu veux.", "Start the draw, then stop it whenever you want.")}</p>
    {/if}

    {#if drawState === "filtered" || drawState === "platform-loading"}
      <p class="draw-availability" role="status">
        {drawState === "filtered" ? tr(config.langue, "Aucun jeu ne correspond aux filtres actuels.", "No games match the current filters.") : tr(config.langue, "Chargement de la plateforme…", "Loading platform…")}
        {#if drawState === "filtered"}<button type="button" class="draw-details" onclick={() => (panneauFiltresOuvert = true)}>{tr(config.langue, "Modifier les filtres", "Edit filters")}</button>{/if}
      </p>
    {/if}
    {#if erreur}
      <p class="erreur" role="alert">{erreur}</p>
    {/if}
    </div>
    {:else if vue === "bibliotheque"}
      <BibliothequeView
        sortOrder={librarySort}
        onSortChange={value => librarySort = value}
        platformId={selectedPlatformId}
        platforms={platforms}
        visiblePlatforms={activePlatforms}
        platformVisibilityBusy={platformVisibilityBusy}
        onPlatformVisibility={setPlatformVisibility}
        library={library}
        config={config}
        {confirmer}
        onLibraryChange={majBibliotheque}
        onLibraryImported={accepterBibliothequeImportee}
        onImportFinished={terminerImportBibliotheque}
        onImporterPacksInclus={importerPacksInclus}
        onConfigChange={majConfig}
        onPlatformChange={changerPlateforme}
        onOuvrirJeu={(gameId) => (jeuOuvertId = gameId)}
      />
    {:else if vue === "backlog"}
      <BacklogView
        sortOrder={backlogSort}
        onSortChange={value => backlogSort = value}
        platformId={selectedPlatformId}
        platforms={activePlatforms}
        library={library}
        historique={historique}
        config={config}
        onPlatformChange={changerPlateforme}
        onOuvrirJeu={(gameId) => (jeuOuvertId = gameId)}
      />
    {:else if vue === "statistiques"}
      <StatistiquesView
        platformId={selectedPlatformId}
        platforms={platforms}
        visiblePlatforms={activePlatforms}
        library={library}
        historique={historique}
        badges={badges}
        config={config}
        onPlatformChange={changerPlateforme}
        onBadgesChange={majBadges}
        onConfigChange={majConfig}
      />
    {:else if vue === "recherche"}
      <RechercheGlobaleView platforms={activePlatforms} onOuvrirJeu={ouvrirJeuFiche} />
    {:else if vue === "options"}
      <OptionsView {desktopIconStatus} {iconStatus} onRetryIcons={() => { iconRetry++; }} config={config} historique={historique} {confirmer} {canPrepareUpdate} onConfigChange={majConfig} onEffacerHistorique={effacerHistorique} openUpdates={focusUpdates} discoveredUpdate={availableUpdate} onNotificationPreview={(message) => showToast(message, "test")} />
    {/if}
{/snippet}

{#if menuAccueil}
  <MenuContextuel x={menuAccueil.x} y={menuAccueil.y} actions={menuAccueil.actions} onClose={() => (menuAccueil = null)} />
{/if}

{#if jeuOuvert && selectedPlatformId}
  <FicheJeu
    game={jeuOuvert}
    platformId={selectedPlatformId}
    config={config}
    {confirmer}
    onSave={async (patch, target) => {
      try { await sauvegarderPatchFiche(target.gameId, patch, target.platformId); }
      catch (e) { erreur = String(e); void api.logError(String(e)).catch(() => {}); throw e; }
    }}
    onDelete={() => supprimerJeuFiche(jeuOuvert.id)}
    onClose={() => (jeuOuvertId = null)}
    onConfigChange={majConfig}
  />
{/if}

{#if dialogConfirmation}
  {#each [dialogConfirmation] as request (request)}
    <ConfirmDialog
      message={request.message}
      onConfirm={() => repondreDialogue(true, request)}
      onCancel={() => repondreDialogue(false, request)}
    />
  {/each}
{/if}

{#if toastMessage}
  <Toast message={toastMessage} type={toastType} onClose={closeToast} onPause={toastLifetime.pause} />
{/if}

<style>
  .gd-seasonal-greeting{display:flex;align-items:center;justify-content:center;gap:clamp(12px,3vw,34px);padding:16px 18px;margin-block:0 12px;border:1px solid color-mix(in srgb,#bd9b58 55%,var(--border));border-radius:16px;text-align:center;color:var(--text);background:radial-gradient(ellipse at 50% 0%,color-mix(in srgb,#d9ba78 19%,transparent),transparent 72%),linear-gradient(115deg,color-mix(in srgb,#41775f 14%,var(--card)),var(--card));box-shadow:inset 0 1px color-mix(in srgb,#e4c78d 32%,transparent)}
  .gd-seasonal-greeting:where(:not(.new-year)){background:radial-gradient(ellipse at 50% 0%,color-mix(in srgb,#edbd65 22%,transparent),transparent 68%),linear-gradient(112deg,color-mix(in srgb,#16805b 24%,var(--card)),var(--card) 47%,color-mix(in srgb,#bc3647 17%,var(--card)))}
  @media(prefers-reduced-motion:no-preference) and (forced-colors:none){
    .gd-seasonal-greeting.festive svg{animation:holidayGlow 5s ease-in-out infinite alternate}
    .gd-seasonal-greeting.festive svg:last-child{animation-delay:-5s}
    @keyframes holidayGlow{from{opacity:.68;transform:rotate(-6deg)}to{opacity:1;transform:rotate(6deg) scale(1.06)}}
  }
  .gd-seasonal-greeting.new-year{background:radial-gradient(ellipse at 50% 0%,color-mix(in srgb,#b3cde5 23%,transparent),transparent 75%),var(--card)}
  .gd-seasonal-greeting svg{color:#bd9b58;flex:none}.gd-seasonal-greeting p{font-size:.65rem;letter-spacing:.18em;margin:0 0 4px;font-weight:650}.gd-seasonal-greeting h2{font-size:clamp(1.3rem,3vw,2.1rem);letter-spacing:-.035em;margin:0 0 4px;line-height:1.13}.gd-seasonal-greeting span{font-size:.8rem;opacity:.78}
  @media(max-width:450px){.gd-seasonal-greeting svg:last-child{display:none}.gd-seasonal-greeting svg:first-child{width:36px}}
  @media(forced-colors:active){.gd-seasonal-greeting{background:Canvas;color:CanvasText;border:1px solid CanvasText}.gd-seasonal-greeting svg{color:CanvasText}}

  main {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    /* A03 : la fenêtre agrandie doit libérer toute sa largeur. La densité
       pilote les espacements, et non le nombre de pixels disponibles. */
    width: 100%;
    min-width: 0;
    margin: 0 auto;
    padding: var(--space-3) min(var(--space-4), 4vw);
    position: relative;
    z-index: 1;
  }

  /* Enveloppe du fondu entre onglets — reprend le layout flex de <main>
     pour que l'espacement des vues reste identique malgré ce niveau en
     plus. Nom vérifié unique dans tout le projet avant usage (cf. le bug
     de collision .carte, JOURNAL-DEV.md). */
  /* Conteneur de la vue Tirage — sert de cible au clic droit et reprend le
     layout flex pour ne pas casser l'espacement existant. */
  .zone-accueil {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .vue-fondu {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .startup-mirror {
    position: fixed; inset: 0; z-index: 220; pointer-events: none; overflow: hidden;
    background: linear-gradient(112deg, transparent 37%, rgba(255,255,255,.035) 44%, color-mix(in srgb,var(--accent) 15%,transparent) 49%, rgba(255,255,255,.18) 50%, rgba(255,255,255,.035) 53%, transparent 62%);
    animation: startup-mirror-sweep 1400ms cubic-bezier(.42,0,.58,1) both;
  }
  @keyframes startup-mirror-sweep {
    0% { transform: translateX(-105%); opacity: 0; }
    18% { opacity: 1; }
    83% { opacity: .8; }
    100% { transform: translateX(105%); opacity: 0; }
  }
  @media (prefers-reduced-motion: reduce) { .startup-mirror { visibility: hidden; animation-duration: 1ms; } }
  .window-chrome {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    position: sticky;
    top: 0;
    z-index: 210;
    min-height: 48px;
    width: 100%;
    padding: 0 10px 0 20px;
    background: radial-gradient(ellipse at 9% 0%, color-mix(in srgb,var(--accent) 11%,transparent), transparent 58%),
      var(--gd-material-panel, linear-gradient(165deg, var(--studio-top,var(--card)), var(--bg) 86%));
    box-shadow: var(--gd-material-depth, inset 0 1px 0 color-mix(in srgb, var(--text) 15%, transparent), 0 4px 14px color-mix(in srgb, var(--bg) 26%, transparent));
    border-bottom: 1px solid color-mix(in srgb, var(--border) 65%, transparent);
    user-select: none;
    -webkit-user-select: none;
  }

  /* T2C6 Living Header: clipped decorative layer only; menus and drag remain free. */
  .header-sheen-clip { position: absolute; inset: 0; overflow: hidden; pointer-events: none; z-index: 0; }
  .header-sheen { position: absolute; inset: 0; opacity: 0; pointer-events: none;
    background: linear-gradient(112deg, transparent 30%, color-mix(in srgb, var(--accent) 9%, transparent) 44%, color-mix(in srgb, var(--text) 15%, transparent) 49%, color-mix(in srgb,var(--accent) 7%,transparent) 53%, transparent 67%); }
  .brand, .window-navigation, .window-drag-space { position: relative; z-index: 1; }
  @media (prefers-reduced-motion: reduce) { .header-sheen { visibility: hidden; } }

  .brand {
    display: flex;
    flex: 0 0 auto;
    align-items: center;
    gap: var(--space-2);
    min-height: 48px;
  }
  .brand-logo { position:relative; display:inline-grid; place-items:center; flex:none; width:36px; height:36px; border-radius:11px; pointer-events:none;
    color:var(--studio-ink,var(--accent)); border:1px solid color-mix(in srgb,var(--accent) 45%,var(--border));
    background:var(--gd-material-panel,linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--input))));
    box-shadow:var(--gd-material-depth,inset 0 1px color-mix(in srgb,var(--text) 15%,transparent),0 2px 6px color-mix(in srgb,var(--bg) 35%,transparent)); }
  .brand-crystal { position:absolute; inset:0; width:100%; height:100%; pointer-events:none; }
  .brand-logo :global(.brand-glyph) { position:relative; }
  .brand-santa-hat { position:absolute; width:99%; height:auto; top:-24%; right:-10%; pointer-events:none; transform:rotate(11deg); filter:drop-shadow(0 1px 1px #35101c45); }
  .seasonal-chrome { border-bottom-color:color-mix(in srgb,#9eb99d 35%,var(--border)); }
  .seasonal-chrome .brand-logo { border-color:color-mix(in srgb,#d9ba78 60%,var(--border)); }
  .brand h1 { pointer-events: none; }
  @media(forced-colors:active) { .brand-santa-hat { display:none; } }
  .window-drag-space { flex: 1 1 8px; align-self: stretch; min-width: 8px; }
  .window-navigation { display: flex; align-items: center; gap: var(--space-2); min-width: 0; max-width: 100%; }
  .window-navigation :global(.gd-dropdown.compact) { flex: 0 1 auto; max-width:190px; min-width: 0; }
  @media (min-width: 1001px) {
    .window-navigation { margin-inline:auto; }
    .window-drag-space { flex:0 1 36px; }
  }
  @media (max-width: 1000px) {
    .window-chrome { flex-wrap: wrap; row-gap: 0; }
    .window-navigation { order: 3; flex: 0 0 100%; justify-content: center; padding-bottom: 7px; }
    .window-drag-space { order: 1; }
    .window-chrome :global(.window-controls) { order: 2; }
  }
  @media (max-width: 600px) {
    .window-navigation { flex-wrap: wrap; gap: 6px; }
    .window-navigation :global(.gd-dropdown.compact) { flex: 0 1 auto; }
    .window-chrome { padding-left: 10px; column-gap: 6px; }
    .onglets { width: 100%; justify-content: flex-start; }
    .onglets::-webkit-scrollbar { display: none; }
    .brand-logo { width:32px; height:32px; }
    .brand h1 { font-size:1.25rem; }
    .window-navigation .onglet { padding-inline:9px; }
  }

  h1 {
    font-size: 1.5rem;
    font-weight: 700;
    letter-spacing: 0.02em;
    margin: 0;
    color: var(--text);
  }

  .rule {
    height: 2px;
    background: linear-gradient(90deg, var(--accent), transparent 70%);
    margin-top: calc(var(--space-4) * -1 + var(--space-2));
  }

  .seasonal-rule { height:1px; opacity:.42; }

  .onglets {
    position: relative;
    display: flex;
    gap: 4px;
    min-width: 0;
    max-width: 100%;
    overflow-x: auto;
    scrollbar-width: none;
    background: var(--gd-material-panel,linear-gradient(175deg,var(--studio-bottom,var(--input)),color-mix(in srgb,var(--card) 65%,var(--input))));
    border: 1px solid var(--border);
    box-shadow: inset 0 1px 3px color-mix(in srgb,var(--bg) 30%,transparent);
    border-radius: var(--radius-sm);
    padding: 3px 3px 6px;
  }
  .nav-motion-rail {
    position: absolute;
    pointer-events: none;
    z-index: 1;
    bottom: 1px;
    left: 0;
    width: 28px;
    height: 3px;
    border-radius: 3px;
    background: var(--accent);
    box-shadow: 0 0 5px color-mix(in srgb, var(--accent) 45%, transparent);
    transform: translateX(var(--rail-x, 0px));
    opacity: 0;
  }
  .nav-motion-rail:global([data-ready="true"]) { opacity: 1; transition: transform 150ms cubic-bezier(.2,.8,.2,1); }
  @media (prefers-reduced-motion: reduce) { .nav-motion-rail:global([data-ready="true"]) { transition: none; } }
  .onglet {
    display:inline-flex; align-items:center; justify-content:center; gap:6px; min-height:30px;
    white-space: nowrap;
    flex: 0 0 auto;
    background: transparent;
    border: none;
    color: var(--studio-muted,var(--muted));
    font-family: var(--font-display);
    font-weight: 700;
    font-size: 0.85rem;
    padding: 5px 12px;
    border-radius: 7px;
    cursor: pointer;
    transition: background-color 0.12s ease, color 0.12s ease;
    position: relative;
  }
  /* T8V: decorative hover/press is limited to fine hover-capable pointers. */
  @media (hover: hover) and (pointer: fine) {
    .onglet:not(.active):hover { background: color-mix(in srgb,var(--accent) 9%,transparent); color: var(--text); }
    .onglet:active { box-shadow: inset 0 1px 3px color-mix(in srgb,var(--bg) 26%,transparent); }
  }
  .onglet[aria-current="page"] { font-weight: 700; }
  :global(:root[data-gd-navigation-eco="on"]) .nav-motion-rail:global([data-ready="true"]),
  :global(:root[data-gd-navigation-eco="on"]) .onglet { transition:none; }
  :global(:root[data-gd-navigation-eco="on"]) .header-sheen { visibility:hidden; }
  .onglet:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }
  .onglet.active {
    background: var(--accent);
    color: var(--on-accent);
    box-shadow: inset 0 1px 0 rgba(255,255,255,.25), inset 0 -1px 0 rgba(0,0,0,.13), 0 2px 8px color-mix(in srgb, var(--glow) 30%, transparent);
  }

  @media (prefers-reduced-motion: reduce) { .onglet { transition:none; } .onglet:active { transform:none; } }
  @media (forced-colors: active) {
    .header-sheen-clip,.brand-crystal,.nav-motion-rail { display:none; }
    .onglet { transition:none; }
    .onglet:active { transform:none; }
    .window-chrome,.brand-logo,.onglets { border-color:CanvasText; box-shadow:none; }
    .onglet.active { background:Highlight; color:HighlightText; outline:1px solid Highlight; box-shadow:none; forced-color-adjust:none; }
    .onglet:focus-visible { outline:2px solid Highlight; outline-offset:-2px; }
    .onglet.active:focus-visible { outline-color:HighlightText; }
  }

  .lien-biblio {
    background: transparent;
    border: none;
    color: var(--accent);
    font-family: inherit;
    font-size: inherit;
    text-decoration: underline;
    cursor: pointer;
    padding: 0;
  }

  .stage {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-3);
  }

  .rail {
    min-width: 0;
    padding: var(--space-3);
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    background-image: var(--gd-material-panel, linear-gradient(155deg, var(--studio-top, var(--card)), var(--studio-bottom, var(--input))));
    backdrop-filter: none; -webkit-backdrop-filter: none;
  }
  .draw-rail-heading { display:flex; align-items:center; gap:10px; min-width:0; margin-bottom:4px; }
  .draw-rail-heading > div { min-width:0; }
  .draw-rail-icon { display:grid; place-items:center; flex:none; width:38px; height:38px; border:1px solid var(--border); border-radius:12px; color:var(--studio-ink,var(--accent)); background:linear-gradient(145deg,var(--card),var(--input)); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 10%,transparent); }
  .draw-pool-heading { display:flex; flex-wrap:wrap; align-items:baseline; justify-content:space-between; gap:4px 8px; margin-top:var(--space-2); }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .chip {
    min-width: 0;
    max-width: 100%;
    overflow-wrap: anywhere;
    background: color-mix(in srgb, var(--input) 80%, transparent);
    color: var(--studio-muted, var(--muted));
    border: 1px solid var(--border);
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 0.95rem;
    letter-spacing: 0.02em;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-sm);
    transition: transform 160ms ease, background-color 160ms ease, color 160ms ease, border-color 160ms ease;
  }

  @media (hover:hover) and (pointer:fine) { .chip:not(:disabled):hover { transform: translateY(-1px); border-color:var(--studio-outline,var(--accent)); } }
  .chip:focus-visible { outline:2px solid var(--studio-outline,var(--accent)); outline-offset:2px; }
  .chip:disabled { cursor:default; }

  .chip.active {
    background: var(--accent);
    color: var(--on-accent);
    border-color: var(--accent);
    box-shadow: 0 4px 18px color-mix(in srgb, var(--accent) 45%, transparent);
  }

  .pool-label { margin:0; }

  .pool-bar {
    height: 9px;
    background: var(--studio-bottom, var(--input));
    border: 1px solid var(--border);
    border-radius: 999px;
    overflow: hidden;
  }

  .pool-fill {
    height: 100%;
    background: linear-gradient(90deg, var(--accent), var(--success));
    border-radius: 999px;
    transition: width 350ms ease-out;
  }

  .pool-count {
    color: var(--studio-muted,var(--muted));
    font-size: 0.85rem;
    margin: 0;
  }

  .reveal {
    min-width: 0;
    padding: var(--space-4);
    min-height: 190px;
    /* Halo radial discret derrière le résultat : donne de la profondeur
       sans masquer le canvas d'effets qui se superpose. */
    background-image: radial-gradient(
      ellipse at 50% 40%,
      color-mix(in srgb, var(--accent) 9%, transparent),
      transparent 65%
    ), var(--gd-material-panel, linear-gradient(155deg, var(--studio-top,var(--card)), var(--studio-bottom,var(--input))));
    backdrop-filter: none; -webkit-backdrop-filter: none;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    gap: var(--space-2);
    position: relative;
    overflow: hidden;
  }

  .reveal-sheen {
    position: absolute;
    inset: 0;
    pointer-events: none;
    border-radius: inherit;
    opacity: 0;
    background: radial-gradient(ellipse at 50% 35%, color-mix(in srgb, var(--accent) 23%, transparent), transparent 68%);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent) 65%, transparent);
  }
  .reveal.flash .reveal-sheen { animation: reveal-satin 760ms cubic-bezier(.2,.8,.2,1) both; }
  @keyframes reveal-satin {
    0% { opacity: 0; transform: scale(.96); }
    28% { opacity: 1; }
    100% { opacity: 0; transform: scale(1); }
  }
  @media (prefers-reduced-motion: reduce) { .reveal.flash .reveal-sheen { animation: none; } }

  .burst {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }

  .anim-container {
    min-width: 0;
    max-width: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    min-height: 90px;
  }
  .anim-container.hidden {
    display: none;
  }

  /* Jaquette du jeu tiré — taille contenue pour ne pas repousser le nom et
     le chrono hors de la zone visible sur une petite fenêtre. */
  .cover-resultat {
    background: none;
    border: none;
    padding: 0;
    cursor: pointer;
    line-height: 0;
    margin-bottom: 10px;
    border-radius: var(--radius-sm);
    transition: box-shadow 180ms ease-out;
  }
  .cover-resultat:hover {
    box-shadow: 0 0 0 2px var(--studio-outline, var(--accent));
  }
  .cover-resultat:focus-visible {
    outline: 2px solid var(--studio-outline, var(--accent));
    outline-offset: 4px;
  }
  .reveal-label {
    position: relative;
    display:inline-flex; align-items:center; justify-content:center; gap:6px;
    color: var(--studio-ink, var(--text));
    background: linear-gradient(155deg,var(--studio-top,var(--card)),color-mix(in srgb,var(--card) 90%,var(--accent)));
    border: 1px solid var(--border);
    border-radius: 999px;
    padding: 4px 12px;
    max-width: 100%;
    overflow-wrap: anywhere;
  }
  .result-seal { width:20px; height:20px; flex:none; }
  .draw-wait-emblem { width:72px; height:72px; display:grid; place-items:center; position:relative; color:var(--studio-ink,var(--accent)); }
  .draw-wait-emblem > svg { position:absolute; inset:0; width:100%; height:100%; }
  .draw-wait-emblem > span { display:grid; place-items:center; width:44px; height:44px; border-radius:14px; border:1px solid var(--border); background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--input))); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 12%,transparent),0 4px 10px color-mix(in srgb,var(--accent) 12%,transparent); }
  .draw-details { display:inline-flex; align-items:center; justify-content:center; gap:4px; max-width:100%; padding:6px 10px; min-height:34px; border:1px solid var(--border); border-radius:var(--radius-sm); background:var(--studio-bottom,var(--input)); color:var(--studio-ink,var(--text)); font:inherit; font-size:.8rem; cursor:pointer; overflow-wrap:anywhere; }
  .draw-details:hover { border-color:var(--studio-outline,var(--accent)); }
  .draw-details:focus-visible { outline:2px solid var(--studio-outline,var(--accent)); outline-offset:2px; }
  .draw-details > svg { width:16px; height:16px; flex:none; transition:transform 150ms ease; }
  @media (hover:hover) and (pointer:fine) { .draw-details:hover > svg { transform:translateX(2px); } }
  .draw-availability { display:flex; flex-wrap:wrap; justify-content:center; align-items:center; gap:6px 10px; margin:0; color:var(--studio-muted,var(--muted)); text-align:center; font-size:.8rem; overflow-wrap:anywhere; }
  @media (prefers-reduced-motion: reduce) { .draw-details > svg { transition:none; transform:none; } .chip:not(:disabled):hover { transform:none; } }
  @media (forced-colors: active) { .draw-wait-emblem,.draw-rail-icon,.draw-details { color:CanvasText; } .draw-details,.draw-rail-icon { border-color:CanvasText; } .chip.active { forced-color-adjust:none; background:Highlight; color:HighlightText; border-color:Highlight; } }
  /* Relief sur le CONTENEUR : la bordure ne doit pas rétrécir/masquer l'image. */
  .cover-resultat :global(.gamedraw-cover-image) {
    object-fit: contain; /* contrat partagé : jamais de recadrage */
  }
  .cover-resultat :global(.gamedraw-cover-frame) {
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.35), 0 0 18px color-mix(in srgb, var(--accent) 25%, transparent);
  }

  .nom-jeu {
    font-family: var(--font-display);
    /* Taille fluide : un titre court reste imposant, un titre à rallonge
       (« The Legend of Zelda: Tears of the Kingdom ») ne déborde plus. */
    font-size: clamp(1.35rem, 5vw, 2.1rem);
    font-weight: 700;
    margin: 0;
    line-height: 1.15;
    max-width: 100%;
    overflow-wrap: break-word;
    position: relative;
    color: var(--studio-text, var(--text));
    overflow-wrap: anywhere;
  }
  /* A finite highlight below the title, never on the glyphs or cover. */
  .nom-jeu::after {
    content: "";
    position: absolute;
    inset: auto 8% -4px;
    height: 2px;
    border-radius: 99px;
    background: linear-gradient(90deg, transparent, var(--accent), transparent);
    transform: scaleX(.3);
    opacity: 0;
    pointer-events: none;
  }
  .reveal.flash .nom-jeu::after { animation: reveal-title-line 760ms ease-out both; }
  @keyframes reveal-title-line {
    0% { opacity: 0; transform: scaleX(.3); }
    35% { opacity: .9; transform: scaleX(1); }
    100% { opacity: 0; transform: scaleX(1); }
  }
  @media (prefers-reduced-motion: reduce) {
    .reveal.flash .nom-jeu::after { animation: none; }
    .cover-resultat { transition: none; }
  }
  @media (forced-colors: active) {
    .reveal-label { color: CanvasText; background: Canvas; border-color: CanvasText; }
    .nom-jeu { color: CanvasText; }
    .reveal-sheen, .nom-jeu::after { display: none; }
  }

  .countdown {
    display: flex; align-items: center; justify-content: center; flex-wrap: wrap; gap: 8px;
    min-width: 0; max-width: 100%; padding: 7px 14px; margin: 8px 0 0;
    border: 1px solid var(--border); border-radius: 999px;
    background: linear-gradient(160deg, var(--studio-top, var(--card)), var(--studio-bottom, var(--input)));
    color: var(--studio-text, var(--text)); font-size: clamp(.85rem, 2.4vw, 1.15rem);
    font-weight: 700; font-variant-numeric: tabular-nums; overflow-wrap: anywhere;
    box-shadow: inset 0 1px color-mix(in srgb, var(--text) 9%, transparent);
  }
  .countdown :global(svg) { flex: none; color: var(--studio-ink, var(--accent)); }
  .chrono-phase { font-family: var(--font-body); font-size:.68rem; padding:2px 6px; border:1px solid var(--danger); border-radius:999px; color:var(--studio-danger-ink,var(--text)); }
  .countdown.attention { border-color: var(--warning); }
  .countdown.urgent { border-color: var(--danger); animation: chrono-arrival 600ms ease-out 2; }
  .countdown.termine { color: var(--studio-muted, var(--muted)); }
  .countdown.attention :global(svg) { color: var(--warning); }
  .countdown.urgent :global(svg) { color: var(--danger); }
  @keyframes chrono-arrival { 50% { transform: scale(1.025); } }

  /* Barre de progression du chrono — le temps restant devient lisible d'un
     coup d'oeil. Change de couleur avec la phase, comme le texte. */
  /* Tirage multiple — les jeux sortis en plus du résultat principal. */
  .autres-tires {
    margin-top: 8px;
    min-width: 0;
    max-width: 100%;
  }
  .alternatives-heading {
    display:flex; align-items:center; justify-content:center; gap:8px; margin-bottom:8px;
  }
  .alternatives-heading .eyebrow { margin:0; }
  .alternatives-count {
    display:grid; place-items:center; min-width:24px; min-height:24px; padding:2px 6px;
    border:1px solid var(--border); border-radius:999px; font-size:.75rem;
    font-variant-numeric:tabular-nums; color:var(--text); background:var(--input);
  }
  .liste-autres {
    display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,180px),1fr)); gap:8px;
  }
  .autre-tire {
    min-width: 0;
    max-width: 100%;
    overflow-wrap: anywhere;
    background: color-mix(in srgb, var(--input) 80%, transparent);
    color: var(--studio-muted, var(--muted));
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    display:grid; grid-template-columns:auto minmax(0,1fr) 16px; align-items:center; gap:8px;
    padding: 7px 10px;
    font-family: var(--font-body);
    font-size: 0.85rem;
    cursor: pointer;
    transition: color 0.15s ease, border-color 0.15s ease;
  }
  .autre-tire:hover {
    color: var(--text);
    border-color: var(--accent);
  }

  /* Panneau de filtres de tirage. */
  /* Récap d'accueil — bandeau compact, volontairement discret : il informe
     sans concurrencer visuellement la zone de tirage juste en dessous. */
  .recap {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: center;
    gap: var(--space-4);
    padding: var(--space-3);
    border-radius: var(--radius);
    border: 1px solid color-mix(in srgb, var(--border) 60%, transparent);
    background: color-mix(in srgb, var(--card) 45%, transparent);
  }
  .bloc-recap {
    text-align: center;
    min-width: 62px;
  }
  .valeur-recap {
    font-family: var(--font-display);
    font-weight: 700;
    font-size: 1.5rem;
    color: var(--accent);
    margin: 0;
    line-height: 1;
  }
  .label-recap {
    color: var(--muted);
    font-size: 0.72rem;
    margin: 3px 0 0;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }
  .dernier-tirage {
    width: 100%;
    text-align: center;
    color: var(--muted);
    font-size: 0.76rem;
    margin: 0;
    padding-top: 6px;
    border-top: 1px solid color-mix(in srgb, var(--border) 40%, transparent);
  }

  /* T8G — crystal filter controls: solid satin, visible selection, no idle motion. */
  .zone-filtres { display:flex; flex-direction:column; gap:9px; align-items:center; min-width:0; }
  .btn-filtres { display:flex; align-items:center; justify-content:center; flex-wrap:wrap; gap:8px; max-width:100%; min-height:40px; padding:6px 12px; color:var(--studio-text,var(--text)); background:linear-gradient(155deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--input))); border:1px solid var(--border); border-radius:12px; font-size:.82rem; box-shadow:inset 0 1px color-mix(in srgb,var(--text) 12%,transparent),0 3px 8px var(--studio-shadow); transition:border-color 140ms ease; }
  .filter-trigger-icon { display:grid; place-items:center; color:var(--studio-ink,var(--accent)); }
  .filter-active-label { display:inline-flex; align-items:center; gap:3px; font-size:.72rem; color:var(--studio-text,var(--text)); border:1px solid var(--studio-outline,var(--accent)); border-radius:999px; padding:2px 6px; }
  .filter-eligible-label { font-size:.72rem; color:var(--studio-text,var(--text)); overflow-wrap:anywhere; }
  .filter-eligible-label .mono { font-weight:600; }
  .btn-filtres :global(.filter-chevron) { flex:none; transition:transform 160ms var(--ui-ease); }
  .btn-filtres[aria-expanded="true"] :global(.filter-chevron) { transform:rotate(180deg); }
  .btn-filtres:hover,.btn-filtres.actif,.btn-filtres[aria-expanded="true"] { border-color:var(--studio-outline,var(--accent)); }
  .panneau-filtres { width:100%; max-width:480px; min-width:0; display:flex; flex-direction:column; gap:10px; padding:12px; border-radius:var(--radius); border:1px solid var(--border); background:linear-gradient(155deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 10%,transparent),0 5px 15px var(--studio-shadow); }
  .filter-heading { display:flex; align-items:center; gap:8px; padding:4px 2px; min-width:0; }
  .filter-emblem { width:32px; height:32px; flex:none; display:grid; place-items:center; position:relative; border:1px solid var(--studio-outline,var(--accent)); border-radius:12px; color:var(--studio-ink,var(--accent)); background:var(--studio-top,var(--card)); }
  .filter-heading-copy { flex:1; min-width:0; overflow-wrap:anywhere; color:var(--studio-text,var(--text)); }
  .filter-heading-copy strong { font-family:var(--font-display); font-size:1.04rem; }
  .aide-filtres { color:var(--studio-muted,var(--muted)); font-size:.76rem; margin:0; overflow-wrap:anywhere; }
  .ligne-filtre { display:flex; align-items:center; gap:9px; min-height:38px; padding:6px 9px; border:1px solid var(--border); border-radius:9px; background:var(--input); color:var(--studio-text,var(--text)); font-size:.82rem; cursor:pointer; overflow-wrap:anywhere; }
  .ligne-filtre input { flex:none; margin:0; width:16px; height:16px; accent-color:var(--accent); }
  .ligne-filtre:focus-within { border-color:var(--studio-outline,var(--accent)); }
  .chips-filtre { display:flex; flex-wrap:wrap; gap:6px; min-width:0; }
  .chip-filtre { display:inline-flex; align-items:center; gap:5px; max-width:100%; min-width:0; min-height:32px; padding:5px 10px; background:var(--input); color:var(--studio-muted,var(--muted)); border:1px solid var(--border); border-radius:9px; font-size:.77rem; transition:border-color 140ms ease; }
  .chip-filtre span { min-width:0; overflow-wrap:anywhere; text-align:left; }
  .chip-filtre :global(svg) { flex:none; }
  .chip-filtre:hover { border-color:var(--studio-outline,var(--accent)); }
  .chip-filtre.active { background:var(--studio-top,var(--card)); color:var(--studio-text,var(--text)); border-color:var(--studio-outline,var(--accent)); box-shadow:inset 0 -2px var(--studio-outline,var(--accent)); }
  .pied-filtres { display:flex; align-items:center; flex-wrap:wrap; justify-content:space-between; gap:8px; padding:8px; background:var(--input); border:1px solid var(--border); border-radius:10px; }
  .compte-filtre { display:flex; align-items:center; gap:7px; color:var(--studio-muted,var(--muted)); font-size:.76rem; min-width:0; overflow-wrap:anywhere; }
  .compte-filtre strong { font-size:1.1rem; color:var(--studio-ink,var(--accent)); }
  .btn-reset-filtres { background:var(--studio-top,var(--card)); border:1px solid var(--border); border-radius:8px; color:var(--studio-danger-ink,var(--danger)); font-size:.76rem; min-height:32px; padding:5px 9px; }
  .btn-reset-filtres:hover { border-color:var(--studio-danger-ink,var(--danger)); }
  @media (prefers-reduced-motion:reduce),(forced-colors:active) { .btn-filtres,.chip-filtre,.btn-filtres :global(.filter-chevron) { transition:none; } }
  @media (forced-colors:active) { .panneau-filtres,.filter-heading,.filter-emblem,.ligne-filtre,.pied-filtres,.btn-filtres,.btn-reset-filtres,.chip-filtre { border-color:ButtonText; box-shadow:none; } .chip-filtre.active,.btn-filtres.actif { border-color:Highlight; } .chip-filtre.active { forced-color-adjust:none; background:Highlight; color:HighlightText; } .filter-active-label { border-color:Highlight; } }

  /* Chronomètre : une seule définition par piste, effet fini et chiffres stables. */
  .barre-chrono, .chrono-segments, .chrono-bombe {
    width: 100%; max-width: 240px; margin: 8px auto 0; min-width: 0;
  }
  .barre-chrono, .meche-piste {
    height: 9px; border: 1px solid var(--border); border-radius: 999px;
    background: var(--studio-bottom, var(--input));
    box-shadow: inset 0 1px 3px color-mix(in srgb, var(--darkbg) 45%, transparent);
  }
  .barre-chrono { overflow: hidden; }
  .remplissage-chrono, .meche-restante {
    height: 100%; border-radius: 999px;
    background: linear-gradient(180deg, color-mix(in srgb, var(--accent) 78%, white), var(--accent));
    transition: width 350ms linear;
  }
  .barre-chrono.attention .remplissage-chrono { background: var(--warning); }
  .barre-chrono.urgent { border-color: var(--danger); }
  .barre-chrono.urgent .remplissage-chrono { background: var(--danger); }
  .barre-chrono.arc-en-ciel .remplissage-chrono { background: linear-gradient(90deg, #FF3B5C, #FF9F1C, #FFE066, #4ECDC4, #4D96FF, #9B5DE5); }
  .barre-chrono.defilant .remplissage-chrono {
    background-image: repeating-linear-gradient(-45deg, transparent 0 7px, #ffffff35 7px 14px);
    background-color: var(--accent); background-size: 20px 100%;
    animation: defilement-chrono 700ms linear 3;
  }
  .barre-chrono.defilant.attention .remplissage-chrono { background-color: var(--warning); }
  .barre-chrono.defilant.urgent .remplissage-chrono { background-color: var(--danger); }
  @keyframes defilement-chrono { to { background-position: 20px 0; } }
  .barre-chrono.termine .remplissage-chrono { animation: none; transition: none; }
  .chrono-bombe { display: flex; align-items: center; gap: 9px; }
  .meche-piste { position: relative; flex: 1; height: 7px; }
  .meche-restante { background: linear-gradient(90deg, #a77740, #f1b85e); }
  .chrono-bombe.urgent .meche-restante { background: linear-gradient(90deg, #a77740, #ff7043); }
  .etincelle-meche { position: absolute; top: 50%; width: 9px; height: 9px; border-radius: 50%; background: #ffe4a0; border: 1px solid #e29b45; box-shadow: 0 0 7px #f0ad55; transform: translate(-50%, -50%); transition: left 350ms linear; pointer-events: none; }
  .icone-bombe, .icone-sablier { width: 30px; height: 30px; flex: none; color: var(--studio-ink, var(--accent)); }
  .chrono-bombe.urgent .icone-bombe, .chrono-sablier.urgent .icone-sablier { color: var(--danger); }
  .chrono-bombe.termine .icone-bombe { animation: chrono-arrival 450ms ease-out 1; }
  .chrono-sablier { display: flex; align-items: center; justify-content: center; gap: 9px; margin: 8px auto 0; }
  .verre-sablier { position: relative; width: 48px; height: 28px; border: 1px solid var(--border); border-radius: 5px; background: var(--studio-bottom, var(--input)); display: flex; align-items: flex-end; overflow: hidden; }
  .sable { width: 100%; background: linear-gradient(180deg, #ffd58a, #c48b37); transition: height 350ms linear; }
  .verre-sablier::after { content: ""; position: absolute; inset: 3px; border: 1px solid color-mix(in srgb, var(--text) 12%, transparent); border-radius: 3px; pointer-events: none; }
  .chrono-sablier.termine .verre-sablier::after { animation: none; opacity: 0; }
  .chrono-segments { display: flex; gap: 3px; }
  .segment { flex: 1; min-width: 0; height: 10px; border-radius: 3px; border: 1px solid var(--border); background: linear-gradient(90deg, var(--accent) var(--segment-fill), var(--studio-bottom, var(--input)) var(--segment-fill)); }
  .segment.eteint { background: var(--studio-bottom, var(--input)); }
  .chrono-segments.urgent .segment:not(.eteint) { background: linear-gradient(90deg, var(--danger) var(--segment-fill), var(--studio-bottom, var(--input)) var(--segment-fill)); }
  @media (prefers-reduced-motion: reduce) {
    :global(.spin), .chip, .pool-fill, .countdown.urgent, .chrono-bombe.termine .icone-bombe,
    .barre-chrono .remplissage-chrono, .barre-chrono.defilant .remplissage-chrono,
    .meche-restante, .etincelle-meche, .sable { animation: none; transition: none; }
  }
  @media (forced-colors: active) {
    .countdown { color: CanvasText; background: Canvas; border-color: CanvasText; }
    .barre-chrono .remplissage-chrono, .barre-chrono.arc-en-ciel .remplissage-chrono, .barre-chrono.defilant .remplissage-chrono, .barre-chrono.urgent .remplissage-chrono, .barre-chrono.attention .remplissage-chrono, .chrono-bombe.urgent .meche-restante, .meche-restante, .sable { forced-color-adjust: none; background: Highlight; }
    .segment { forced-color-adjust: none; border-color: CanvasText; background: linear-gradient(90deg, Highlight var(--segment-fill), Canvas var(--segment-fill)); }
    .segment.eteint { background: Canvas; }
    .chrono-segments.urgent .segment:not(.eteint) { background: linear-gradient(90deg, Highlight var(--segment-fill), Canvas var(--segment-fill)); }
    .countdown.urgent, .barre-chrono.defilant .remplissage-chrono, .chrono-bombe.termine .icone-bombe { animation: none; }
  }

  :global(.spin) {
    animation: spin 0.6s linear infinite;
  }
  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  .placeholder {
    color: var(--muted);
    font-size: 0.9rem;
    margin: 0;
    max-width: 32ch;
  }

  .draw-tools { display:flex; flex-wrap:wrap; justify-content:center; align-items:center; gap:10px; width:100%; min-width:0; }
  .draw-mode-hint { margin:0; text-align:center; font-size:.8rem; color:var(--studio-muted,var(--muted)); overflow-wrap:anywhere; }
  .draw-manual-actions { display:grid; justify-items:center; gap:6px; min-width:0; max-width:100%; }
  .draw-cancel { min-height:36px; max-width:100%; padding:6px 16px; border:1px solid var(--studio-outline,var(--border)); border-radius:var(--radius-sm); background:transparent; color:var(--studio-text,var(--text)); font:inherit; font-size:.82rem; font-weight:600; overflow-wrap:anywhere; cursor:pointer; }
  .draw-cancel:hover { border-color:var(--accent); color:var(--accent); }
  .draw-cancel:focus-visible { outline:2px solid var(--accent); outline-offset:2px; }
  @media (forced-colors: active) { .draw-cancel { border-color:ButtonText; color:ButtonText; } }
  .manual-draw-wheel { width:104px; max-width:100%; aspect-ratio:1; display:grid; place-items:center; color:var(--studio-ink,var(--accent)); }
  .manual-draw-wheel svg { width:100%; height:100%; }
  .manual-draw-rotor { transform-origin:48px 48px; }
  .manual-draw-rotor.running { animation:manual-draw-turn 1.65s linear infinite; }
  @keyframes manual-draw-turn { to { transform:rotate(360deg); } }
  @media (prefers-reduced-motion: reduce), (forced-colors: active) { .manual-draw-rotor.running { animation:none; } }
  @media (forced-colors: active) { .manual-draw-wheel { color:CanvasText; } }

  .tirer {
    font-family: var(--font-display);
    font-weight: 700;
    font-size: 1.15rem;
    letter-spacing: 0.02em;
    padding: var(--space-3);
    border-radius: var(--radius-sm);
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
  }

  .etat {
    color: var(--muted);
    text-align: center;
    font-family: var(--font-body);
  }

  .erreur {
    color: var(--danger);
    text-align: center;
  }

  @media (min-width: 480px) {
    .stage {
      grid-template-columns: minmax(0, 1fr) minmax(0, 1.4fr);
      align-items: stretch;
    }
  }

  @media (min-width: 1100px) {
    .stage { grid-template-columns: minmax(0, min(34%, 420px)) minmax(0, 1fr); }
    .reveal { min-height: 270px; }
  }

  /* T8N — Crystal Draw & Session. Static facets; no extra timer or loop. */
  .rail, .reveal {
    border-color:var(--studio-outline,var(--border));
    box-shadow:var(--gd-material-depth,inset 0 1px color-mix(in srgb,var(--text) 13%,transparent), inset 0 -1px color-mix(in srgb,var(--text) 7%,transparent),0 4px 12px var(--studio-shadow,transparent));
  }
  .draw-rail-icon, .draw-wait-emblem > span, .chrono-medallion {
    border-color:var(--studio-outline,var(--border));
    background:linear-gradient(155deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--input)));
    box-shadow:inset 0 1px color-mix(in srgb,var(--text) 18%,transparent),0 3px 8px var(--studio-shadow,transparent);
  }
  .chip { display:inline-flex; align-items:center; justify-content:center; gap:5px; min-height:36px; border-color:var(--studio-outline,var(--border)); background:linear-gradient(155deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--input))); }
  .chip :global(svg) { flex:none; }
  .chip.active { background:var(--accent); color:var(--on-accent); border-color:var(--studio-outline,var(--border)); box-shadow:inset 0 1px #ffffff35,0 3px 8px var(--studio-shadow,transparent); }
  .chip:disabled { opacity:1; border-style:dashed; }
  .pool-bar, .barre-chrono { height:12px; border-color:var(--studio-outline,var(--border)); box-shadow:inset 0 2px 3px var(--studio-shadow,transparent); }
  .pool-fill { box-shadow:inset 0 1px #ffffff55; }
  .reveal::before { content:""; position:absolute; inset:5px; border:1px solid color-mix(in srgb,var(--studio-outline,var(--border)) 32%,transparent); border-radius:calc(var(--radius) - 4px); pointer-events:none; }
  .reveal-label { background:linear-gradient(155deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--input))); border-color:var(--studio-outline,var(--border)); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 12%,transparent); }
  .draw-wait-orbit { transition:transform 240ms ease-out; }
  @media (hover:hover) and (pointer:fine) { .draw-wait-emblem:hover .draw-wait-orbit { transform:rotate(12deg); } }
  .draw-details, .autre-tire { background:linear-gradient(155deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--input))); color:var(--studio-text,var(--text)); border-color:var(--studio-outline,var(--border)); min-height:34px; box-shadow:inset 0 1px color-mix(in srgb,var(--text) 9%,transparent); }
  .draw-details:focus-visible, .autre-tire:focus-visible, .lien-biblio:focus-visible { outline:2px solid var(--studio-outline,var(--accent)); outline-offset:2px; }
  .cover-resultat { max-width:100%; }
  .countdown { border-color:var(--studio-outline,var(--border)); border-radius:14px; padding:6px 12px; gap:8px; box-shadow:inset 0 1px color-mix(in srgb,var(--text) 14%,transparent),0 3px 9px var(--studio-shadow,transparent); }
  .chrono-medallion { display:grid; place-items:center; flex:none; width:30px; height:30px; border:1px solid var(--studio-outline,var(--border)); border-radius:10px; }
  .chrono-phase { overflow-wrap:anywhere; max-width:100%; }
  .chrono-phase.attention-label { color:var(--studio-text,var(--text)); border-color:var(--warning); }
  .countdown.attention { border-color:var(--warning); }
  .countdown.urgent { border-color:var(--danger); }
  .countdown.termine { border-style:dashed; }
  .countdown.attention :global(svg), .countdown.urgent :global(svg) { color:var(--studio-ink,var(--accent)); }
  .remplissage-chrono, .meche-restante, .sable { box-shadow:inset 0 1px #ffffff55; }
  .meche-piste, .verre-sablier, .segment { border-color:var(--studio-outline,var(--border)); }
  .segment { height:12px; }
  .placeholder { color:var(--studio-muted,var(--muted)); overflow-wrap:anywhere; }
  @media (prefers-reduced-motion:reduce),(forced-colors:active) {
    .chip:not(:disabled):hover, .draw-details:hover > svg, .draw-wait-emblem:hover .draw-wait-orbit { transform:none; }
    .chip,.draw-details > svg,.draw-wait-orbit,.autre-tire,.cover-resultat,.pool-fill,.remplissage-chrono,.meche-restante,.etincelle-meche,.sable { transition:none; }
    .reveal.flash .reveal-sheen,.reveal.flash .nom-jeu::after { animation:none; }
  }
  @media (forced-colors:active) {
    .rail,.reveal,.draw-rail-icon,.draw-wait-emblem > span,.chrono-medallion,.reveal-label,.draw-details,.autre-tire,.countdown,.countdown.attention,.countdown.urgent,.countdown.termine,.pool-bar,.barre-chrono,.meche-piste,.verre-sablier { background:Canvas; color:CanvasText; border-color:CanvasText; box-shadow:none; }
    .chip:not(.active) { background:ButtonFace; color:ButtonText; border-color:ButtonText; }
    .chip.active { forced-color-adjust:none; background:Highlight; color:HighlightText; border-color:Highlight; box-shadow:none; }
    .chip:disabled:not(.active) { color:GrayText; border-color:GrayText; }
    .chrono-phase,.chrono-phase.attention-label { color:CanvasText; border-color:CanvasText; }
    .pool-fill { forced-color-adjust:none; background:Highlight; box-shadow:none; }
    .remplissage-chrono,.meche-restante,.sable,.etincelle-meche { box-shadow:none; }
    .reveal::before { display:none; }
    .draw-details:focus-visible,.autre-tire:focus-visible,.lien-biblio:focus-visible,.chip:focus-visible,.cover-resultat:focus-visible { outline-color:Highlight; }
  }

  /* B07 — enrich the existing finite sheen; no new animation or DOM layer. */
  @media (forced-colors:none) {
    .reveal[data-result-material]:not([data-result-material="classic"]) .reveal-label {
      background:var(--gd-material-panel, var(--card));
      box-shadow:inset 0 1px color-mix(in srgb,var(--text) 12%,transparent);
    }
    .reveal[data-result-material]:where(:not([data-result-material="classic"]):not([data-result-material="soft-touch"]):not([data-result-material="velvet"])) .reveal-sheen {
      background: linear-gradient(122deg,transparent 23%,color-mix(in srgb,var(--accent) 10%,transparent) 43%,color-mix(in srgb,var(--text) 11%,transparent) 45%,transparent 47%), radial-gradient(ellipse at 50% 30%,color-mix(in srgb,var(--accent) 24%,transparent),transparent 68%);
      box-shadow:inset 0 0 0 1px color-mix(in srgb,var(--accent) 60%,transparent),inset 0 0 0 4px color-mix(in srgb,var(--accent) 13%,transparent);
    }
    .reveal[data-result-material="soft-touch"] .reveal-sheen { animation:none; background:none; box-shadow:none; }
    .reveal[data-result-material="soft-touch"] .nom-jeu::after { display:none; }
    .reveal[data-result-material="velvet"] .reveal-sheen { animation:none; background:none; box-shadow:none; }
    .reveal[data-result-material="velvet"] .nom-jeu::after { display:none; }
  }

  /* A07 — cinematic result. Keep a single cover and a single result DOM;
     compact windows stack, wide windows show the artwork alongside details. */
  .result-layout, .result-body {
    display:flex; flex-direction:column; align-items:center; justify-content:center;
    min-width:0; max-width:100%; width:100%; gap:var(--space-2);
  }
  .result-layout { position:relative; }
  .result-body > * { min-width:0; max-width:100%; }
  .result-layout .cover-resultat { flex:none; margin:0; max-width:100%; }
  .result-layout .cover-resultat :global(.gamedraw-cover-frame.result) {
    width:min(144px, 42vw); height:auto; aspect-ratio:11 / 15;
    background:var(--gd-material-panel,linear-gradient(150deg,var(--studio-top,var(--card)),var(--input)));
  }
  @media(forced-colors:none) {
    .reveal[data-result-material]:not([data-result-material="classic"]) .result-layout .cover-resultat :global(.gamedraw-cover-frame.result) { border:1px solid var(--studio-outline,var(--border)); box-shadow:var(--gd-material-depth,none); }
  }
  .result-layout .cover-resultat :global(.gamedraw-cover-placeholder) { width:110px; height:150px; }
  .result-actions { display:flex; flex-wrap:wrap; justify-content:center; align-items:center; gap:8px; }
  .result-actions .draw-details { min-height:40px; }
  .result-body .nom-jeu { text-wrap:balance; max-inline-size:34ch; }
  .result-actions .draw-details { max-width:100%; white-space:normal; overflow-wrap:anywhere; }
  .result-body .autres-tires { width:100%; }
  .result-body .autre-tire { text-align:start; min-height:44px; }
  .alternative-rank {
    display:grid; place-items:center; min-width:28px; min-height:28px; padding:2px 4px;
    border:1px solid var(--border); border-radius:7px; color:var(--studio-text,var(--text));
    background:var(--input); font-size:.72rem; font-variant-numeric:tabular-nums;
  }
  .alternative-name { min-width:0; overflow-wrap:anywhere; }
  .alternative-arrow { width:16px; height:16px; }
  @media (forced-colors:active) {
    .alternative-rank,.alternatives-count { border-color:CanvasText; color:CanvasText; background:Canvas; }
  }
  @media (min-width:1250px) and (min-height:540px) {
    .result-layout.has-cover {
      display:grid; grid-template-columns:minmax(0, min(34%, 220px)) minmax(0, 1fr);
      align-items:center; justify-items:center; gap:clamp(16px,2vw,32px);
      width:100%; max-width:100%; padding:8px 0;
    }
    .result-layout.has-cover .cover-resultat { width:100%; }
    .result-layout.has-cover .cover-resultat :global(.gamedraw-cover-frame.result) {
      width:100%; height:auto; aspect-ratio:11 / 15; max-width:220px; margin-inline:auto;
    }
    .result-body .nom-jeu { font-size:clamp(1.35rem,2.1vw,2.4rem); }
    .result-body .barre-chrono, .result-body .chrono-segments, .result-body .chrono-bombe { max-width:380px; }
  }
  @media (forced-colors:active) {
    .result-layout .cover-resultat :global(.gamedraw-cover-frame) { box-shadow:none; border-color:CanvasText; }
  }


  /* B08 — material-specific optics on the existing finite sheen only.
     Classic and Soft Touch remain unchanged; no extra animated layer. */
  @media (forced-colors:none) {
    .reveal[data-result-material="liquid"] .reveal-sheen { background:linear-gradient(116deg,transparent 18%,color-mix(in srgb,var(--accent) 13%,transparent) 37%,color-mix(in srgb,var(--text) 17%,transparent) 41%,transparent 46% 61%,color-mix(in srgb,var(--accent) 9%,transparent) 62%,transparent 66%),radial-gradient(ellipse at 35% 12%,color-mix(in srgb,var(--accent) 24%,transparent),transparent 72%); }
    .reveal[data-result-material="crystal"] .reveal-sheen { background:linear-gradient(124deg,transparent 24%,color-mix(in srgb,var(--accent) 14%,transparent) 43%,color-mix(in srgb,var(--text) 14%,transparent) 44%,transparent 45% 68%,color-mix(in srgb,var(--accent) 12%,transparent) 69%,transparent 71%),radial-gradient(ellipse at 50% 30%,color-mix(in srgb,var(--accent) 25%,transparent),transparent 68%); }
    .reveal[data-result-material="satin"] .reveal-sheen { background:linear-gradient(155deg,color-mix(in srgb,var(--text) 9%,transparent),transparent 60%),radial-gradient(ellipse at 50% 20%,color-mix(in srgb,var(--accent) 15%,transparent),transparent 75%); box-shadow:inset 0 0 0 1px color-mix(in srgb,var(--accent) 35%,transparent); }
    .reveal[data-result-material="titanium"] .reveal-sheen { background:linear-gradient(98deg,transparent 34%,color-mix(in srgb,var(--text) 10%,transparent) 48%,transparent 52%),radial-gradient(ellipse at 50% 35%,color-mix(in srgb,var(--accent) 13%,transparent),transparent 68%); }
    .reveal[data-result-material="obsidian"] .reveal-sheen { background:linear-gradient(132deg,transparent 35%,color-mix(in srgb,var(--accent) 9%,transparent) 48%,transparent 52%),radial-gradient(ellipse at 50% 28%,color-mix(in srgb,var(--accent) 13%,transparent),transparent 65%); box-shadow:inset 0 0 0 1px color-mix(in srgb,var(--accent) 40%,transparent); }
    .reveal[data-result-material="frosted"] .reveal-sheen { background:linear-gradient(165deg,color-mix(in srgb,var(--text) 10%,transparent),transparent 75%),radial-gradient(ellipse at 50% 12%,color-mix(in srgb,var(--accent) 20%,transparent),transparent 85%); }
    .reveal[data-result-material="pearl"] .reveal-sheen { background:linear-gradient(120deg,transparent 20%,color-mix(in srgb,var(--text) 13%,transparent) 43%,transparent 51% 67%,color-mix(in srgb,var(--accent) 10%,transparent) 74%,transparent 83%); }
    .reveal[data-result-material="ember"] .reveal-sheen { background:radial-gradient(ellipse at 80% 100%,color-mix(in srgb,var(--accent) 22%,transparent),transparent 72%); }
  }

  /* B11 — optical session instruments. Reuse the effective draw material,
     existing DOM and finish tokens. No moving sheen on the timer. */
  @media (forced-colors:none) {
    .reveal[data-result-material="liquid"] { --gd-chrono-optic:linear-gradient(125deg,var(--gd-finish-top,var(--studio-top,var(--card))) 0%,var(--card) 37%,var(--studio-bottom,var(--input)) 39%,var(--card) 75%,var(--gd-finish-top,var(--studio-top,var(--card)))); }
    .reveal[data-result-material="crystal"] { --gd-chrono-optic:linear-gradient(145deg,var(--gd-finish-top,var(--studio-top,var(--card))) 0%,var(--card) 44%,var(--studio-bottom,var(--input)) 46%,var(--card) 100%); }
    .reveal[data-result-material="satin"] { --gd-chrono-optic:linear-gradient(168deg,var(--gd-finish-top,var(--studio-top,var(--card))),var(--card) 55%,var(--studio-bottom,var(--input))); }
    .reveal[data-result-material="titanium"] { --gd-chrono-optic:repeating-linear-gradient(0deg,var(--card) 0 2px,color-mix(in srgb,var(--card) 80%,var(--gd-finish-top,var(--studio-top,var(--card)))) 2px 4px); }
    .reveal[data-result-material="obsidian"] { --gd-chrono-optic:linear-gradient(160deg,var(--card),var(--studio-bottom,var(--input)) 65%,var(--card)); }
    .reveal[data-result-material="frosted"] { --gd-chrono-optic:radial-gradient(ellipse at 18% 0%,var(--gd-finish-top,var(--studio-top,var(--card))),var(--card) 65%,var(--studio-bottom,var(--input))); }
    .reveal[data-result-material="velvet"] { --gd-chrono-optic:radial-gradient(ellipse at 50% 4%,var(--gd-finish-top,var(--studio-top,var(--card))),var(--card) 53%,var(--gd-finish-bottom,var(--studio-bottom,var(--card))) 100%); }
    .reveal[data-result-material="pearl"] { --gd-chrono-optic:radial-gradient(ellipse at 12% 0%,var(--gd-finish-top,var(--studio-top,var(--card))),transparent 65%),linear-gradient(155deg,var(--card) 12%,var(--gd-finish-bottom,var(--studio-bottom,var(--card))) 50%,var(--gd-finish-top,var(--studio-top,var(--card))) 74%,var(--card)); }
    .reveal[data-result-material="ember"] { --gd-chrono-optic:radial-gradient(ellipse at 85% 100%,var(--gd-finish-top,var(--studio-top,var(--card))),transparent 70%),linear-gradient(168deg,var(--gd-finish-bottom,var(--studio-bottom,var(--card))),var(--card) 48%,var(--gd-finish-bottom,var(--studio-bottom,var(--card)))); }
    .reveal[data-result-material]:not([data-result-material="classic"]) :is(.countdown,.chrono-medallion) {
      background:var(--gd-chrono-optic,var(--card));
      box-shadow:inset 0 1px var(--gd-finish-edge,var(--border)),inset 0 -1px var(--gd-finish-bottom,var(--studio-bottom,var(--input)));
    }
    .reveal[data-result-material]:not([data-result-material="classic"]) :is(.barre-chrono,.meche-piste,.verre-sablier) {
      background:var(--gd-chrono-optic,var(--card));
      box-shadow:inset 0 1px 2px var(--gd-finish-shadow,var(--studio-shadow,transparent));
    }
    .reveal[data-result-material]:not([data-result-material="classic"]) :is(.remplissage-chrono,.meche-restante,.sable,.segment:not(.eteint)) {
      box-shadow:inset 0 1px var(--gd-finish-edge,#ffffff55);
    }
    .reveal[data-result-material="soft-touch"] :is(.countdown,.chrono-medallion,.barre-chrono,.meche-piste,.verre-sablier,.remplissage-chrono,.meche-restante,.sable,.segment) { box-shadow:none; }
    .reveal[data-result-material="soft-touch"] .barre-chrono.defilant .remplissage-chrono { animation:none; }
  }

  /* Q77 — compact vertical rhythm on laptop work areas; scrolling remains available. */
  .window-navigation :global(.gd-dropdown.iconOnly) { flex:0 0 36px; width:36px; }
  @media (min-width:800px) and (max-height:850px) {
    main,.vue-fondu,.zone-accueil { gap:clamp(10px,1.7vh,16px); }
    .recap { gap:clamp(10px,1.7vh,16px); padding:12px; }
    .reveal { min-height:220px; padding:16px; }
    .tirer { min-height:48px; padding:10px 16px; }
  }
  @media (min-width:800px) and (max-height:680px) {
    .reveal { min-height:190px; padding:12px; }
    .recap { padding:9px; }
  }
</style>
