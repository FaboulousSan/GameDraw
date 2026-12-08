<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { prefersReducedMotion, motionView } from "./ui-motion";
  import { dataModal } from "./data-modal.mjs";
  import { drawResultMotion } from "./theme-motion.mjs";
  import { settingsNavMotion } from "./theme-motion.mjs";
  import { createSettingsSaveTracker } from "./settings-save";
  import { Bell, Dices, Link2, Palette, Play, Trash2, Plus, X, Tags, Eye, EyeOff, Database, Download, Upload, Loader2, Info, Languages, ShieldAlert, CheckCircle2, DoorOpen } from "@lucide/svelte";
  import { save, open } from "@tauri-apps/plugin-dialog";
  import { jouerSon, SON_LABELS, SON_ORDER } from "./sons";
  import { ONGLETS_MASQUABLES, BLOCS_RECAP, STYLES_CHRONO, type OngletMasquable } from "./types";
  import type { AppConfig, Historique, ObjectifSession, UniteDuree } from "./types";
  import { objectifEnMinutes, formaterObjectif } from "./types";
  import { ANIMATION_FAMILLES, ANIMATION_STYLE_LABELS, drawAnimations, clearAnimationNodes } from "./animations/animations";
  import { EFFECT_FAMILLES, REVEAL_EFFECT_LABELS, revealEffects } from "./effects/effects";
  import { ajouterStatut, supprimerStatut, basculerVisibiliteStatut, modifierCouleurStatut } from "./statuts";
  import { api, persistenceStatus } from "./api";
  import NotificationPreferences from "./NotificationPreferences.svelte";
  import { tr, labelStatut } from "./i18n";
  import MotionDropdown from "./MotionDropdown.svelte";
  import ThemeStudio from "./ThemeStudio.svelte";
  import GithubUpdatesView from "./GithubUpdatesView.svelte";
  import type { RecoveryReport, RecoveryProblem } from "./recovery-report";
  import type { GithubRelease } from "./api";
  import { APP_NAME, APP_VERSION, APP_CREATOR, APP_COPYRIGHT, APP_COPYRIGHT_EN } from "./app-meta";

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
  } = $props();

  type Categorie = "notifications" | "tirage" | "connexion" | "apparence" | "statuts" | "donnees" | "misesajour" | "apropos";
  // svelte-ignore state_referenced_locally
  let categorie = $state<Categorie>(openUpdates ? "misesajour" : "tirage");
  const categories = [
    { id: "tirage", icon: Dices, fr: "Tirage", en: "Draw", descFr: "Animations, sons et objectifs de session.", descEn: "Animations, sounds and session goals." },
    { id: "notifications", icon: Bell, fr: "Notifications", en: "Notifications", descFr: "Canaux GameDraw et Windows, tests et autorisations.", descEn: "GameDraw and Windows channels, tests and permissions." },
    { id: "connexion", icon: Link2, fr: "Connexion", en: "Connections", descFr: "Services externes et sources de jaquettes.", descEn: "External services and cover sources." },
    { id: "apparence", icon: Palette, fr: "Apparence", en: "Appearance", descFr: "Thèmes, transitions et personnalisation visuelle.", descEn: "Themes, transitions and visual customization." },
    { id: "statuts", icon: Tags, fr: "Statuts", en: "Statuses", descFr: "Catégories, couleurs et visibilité des statuts.", descEn: "Categories, colors and status visibility." },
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
  onDestroy(() => { disposed = true; saveTracker.dispose(); dataRequestEpoch++; steamGridTestEpoch++; });
  function choisirCategorie(next: Categorie) {
    if (categorie === next) return;
    if (categorie === "donnees") dataRequestEpoch++;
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
  let diagnostic = $state<RecoveryReport | null>(null);
  let diagnosticError = $state("");
  let diagnosticPage = $state(0);
  let diagnosticTime = $state("");
  const diagnosticPageSize = 20;
  async function analyserJaquettes() {
    if (disposed || recoveryRequired || diagnosticEnCours || sauvegardeEnCours || restaurationEnCours || suppressionEnCours || confirmationSuppression || restaurationTerminee || suppressionTerminee) return;
    diagnosticEnCours = true;
    diagnostic = null;
    diagnosticError = "";
    diagnosticPage = 0;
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
    if (!confirmationSuppression || disposed || recoveryRequired || diagnosticEnCours || saisieSuppression.trim().toUpperCase() !== "SUPPRIMER" || suppressionEnCours || sauvegardeEnCours || restaurationEnCours) return;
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
  let previewEnCours = $state(false);
  let previewErreur = $state(false);
  function signalerErreurApercu() { if (!disposed && categorie === "tirage") previewErreur = true; }
  let previewContainerEl = $state<HTMLDivElement | null>(null);
  let previewCanvasEl = $state<HTMLCanvasElement | null>(null);

  const NOMS_DEMO = ["Hadès", "Celeste", "Baldur's Gate 3", "Disco Elysium", "Outer Wilds", "Slay the Spire"];

  async function apercuAnimationTirage() {
    if (!previewContainerEl || previewEnCours) return;
    previewErreur = false;
    previewEnCours = true;
    clearAnimationNodes(previewContainerEl);
    const gagnant = NOMS_DEMO[Math.floor(Math.random() * NOMS_DEMO.length)];
    const echantillon = NOMS_DEMO.filter((n) => n !== gagnant);
    const container = previewContainerEl;
    try { if (!prefersReducedMotion()) await drawAnimations[config.animationStyle]({
      container,
      duration: config.animationDurationMs,
      winner: gagnant,
      sample: echantillon,
    }); } catch { signalerErreurApercu(); } finally { clearAnimationNodes(container); previewEnCours = false; }
  }

  /** Sélectionne un style ET le joue tout de suite — un seul geste au lieu
   * de "choisir dans une liste puis cliquer Aperçu". La config est mise à
   * jour d'abord, mais l'aperçu utilise la valeur locale : `config` est une
   * prop, sa mise à jour ne se reflète pas immédiatement dans ce scope. */
  function basculerOnglet(id: OngletMasquable) {
    const masque = config.ongletsMasques.includes(id);
    onConfigChange({
      ...config,
      ongletsMasques: masque ? config.ongletsMasques.filter((x) => x !== id) : [...config.ongletsMasques, id],
    });
  }

  async function choisirEtApercuAnimation(style: AppConfig["animationStyle"]) {
    if (previewEnCours) return;
    onConfigChange({ ...config, animationStyle: style });
    if (!previewContainerEl) return;
    previewErreur = false;
    previewEnCours = true;
    clearAnimationNodes(previewContainerEl);
    const gagnant = NOMS_DEMO[Math.floor(Math.random() * NOMS_DEMO.length)];
    const container = previewContainerEl;
    try { if (!prefersReducedMotion()) await drawAnimations[style]({
      container,
      duration: config.animationDurationMs,
      winner: gagnant,
      sample: NOMS_DEMO.filter((n) => n !== gagnant),
    }); } catch { signalerErreurApercu(); } finally { clearAnimationNodes(container); previewEnCours = false; }
  }

  async function choisirEtApercuEffet(effet: AppConfig["revealEffect"]) {
    if (previewEnCours) return;
    onConfigChange({ ...config, revealEffect: effet });
    if (!previewCanvasEl) return;
    previewErreur = false;
    previewEnCours = true;
    try { await revealEffects[effet](previewCanvasEl, config.revealDurationMs); }
    catch { signalerErreurApercu(); } finally { previewEnCours = false; }
  }

  async function apercuEffetRevelation() {
    if (!previewCanvasEl || previewEnCours) return;
    previewErreur = false;
    previewEnCours = true;
    // Vraie durée respectée (v22) — le moteur peut désormais réellement
    // ralentir un effet, pas seulement le tronquer (cf. JOURNAL-DEV.md).
    try { await revealEffects[config.revealEffect](previewCanvasEl, config.revealDurationMs); }
    catch { signalerErreurApercu(); } finally { previewEnCours = false; }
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
    if (diagnosticEnCours || sauvegardeEnCours || restaurationEnCours || suppressionEnCours) return;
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

  async function restaurerSauvegarde() {
    if (disposed || categorie !== "donnees" || recoveryRequired || restaurationTerminee || suppressionTerminee || confirmationSuppression) return;
    if (diagnosticEnCours || sauvegardeEnCours || restaurationEnCours || suppressionEnCours) return;
    diagnostic = null;
    const epoch = dataRequestEpoch;
    messageDonnees = null;
    dataMessageKind = "restore"; dataMessageError = false;
    restaurationEnCours = true;
    const password = motDePasseImport;
    try {
      const source = await open({ multiple: false, filters: [{ name: "Archive GameDraw", extensions: ["zip"] }] });
      if (!source || Array.isArray(source) || disposed || epoch !== dataRequestEpoch) return;
      const confirme = await confirmer(
        tr(config.langue, "Restaurer cette sauvegarde va REMPLACER les données actuelles après vérification complète du ZIP. Une copie de récupération sera conservée. Ferme puis relance GameDraw après succès. Continuer ?", "Restoring this backup will REPLACE current data after ZIP validation. A recovery copy will be kept. Close and reopen GameDraw after success. Continue?")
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
      <button type="button" class="item-sidebar" class:active={categorie === item.id} aria-current={categorie === item.id ? "page" : undefined} aria-controls="settings-content" onclick={() => choisirCategorie(item.id)}>
        <span class="settings-nav-edge" aria-hidden="true"><span data-settings-sheen></span></span>
        <span class="settings-nav-icon" aria-hidden="true"><item.icon size={16} strokeWidth={2}/></span>
        <span class="settings-nav-label">{tr(config.langue, item.fr, item.en)}</span>
        <svg class="settings-nav-chevron" aria-hidden="true" viewBox="0 0 12 16" fill="none"><path d="m4 4 4 4-4 4" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></svg>
      </button>
    {/each}
  </nav>

  <div class="contenu" id="settings-content">
    <header class="settings-hero">
      {#key categorie}
        <div class="settings-hero-copy" use:categoryHeadingMotion={config.transitionOnglets}>
          <span class="settings-hero-emblem" aria-hidden="true">
            <svg class="settings-orbit" viewBox="0 0 54 54" fill="none"><rect x="2" y="2" width="50" height="50" rx="15" stroke="currentColor" stroke-opacity=".42" stroke-dasharray="3 5"/><path d="M17 2h20a15 15 0 0 1 15 15" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg>
            <selectedCategory.icon size={24} strokeWidth={1.8}/>
          </span>
          <div class="settings-hero-text"><p class="eyebrow">GameDraw · {tr(config.langue, "Options", "Settings")}</p><h2>{tr(config.langue, selectedCategory.fr, selectedCategory.en)}</h2><p>{tr(config.langue, selectedCategory.descFr, selectedCategory.descEn)}</p></div>
        </div>
      {/key}
      <div class="settings-save-status" class:save-error={saveStatus === "error"} aria-busy={saveStatus === "saving"}>
        <span class="settings-save-icon" aria-hidden="true">{#if saveStatus === "error"}<ShieldAlert size={16}/>{:else if saveStatus === "saving"}<Loader2 size={16}/>{:else if saveStatus === "saved"}<CheckCircle2 size={16}/>{:else}<Database size={16}/>{/if}</span>
        <span role="status">{#if saveStatus === "error"}{tr(config.langue, "Enregistrement non confirmé", "Save not confirmed")}{:else if saveStatus === "saving"}{tr(config.langue, "Enregistrement…", "Saving…")}{:else if saveStatus === "saved"}{tr(config.langue, "Réglages enregistrés", "Settings saved")}{:else}{tr(config.langue, "Configuration locale", "Local configuration")}{/if}</span>
        {#if saveStatus === "error"}<button type="button" class="settings-save-retry" onclick={retryConfigSave}>{tr(config.langue, "Réenregistrer", "Save again")}</button>{/if}
      </div>
    </header>
    {#if categorie === "tirage"}
      <div class="carte-reglage">
        <p class="eyebrow">{tr(config.langue, "Raccourcis clavier", "Keyboard shortcuts")}</p>
        <div class="liste-raccourcis">
          <div class="ligne-raccourci"><kbd>{tr(config.langue, "Espace", "Space")}</kbd><span>{tr(config.langue, "Lancer un tirage", "Start a draw")}</span></div>
          <div class="ligne-raccourci"><kbd>1</kbd>–<kbd>6</kbd><span>{tr(config.langue, "Aller à un onglet", "Go to a tab")}</span></div>
          <div class="ligne-raccourci"><kbd>{tr(config.langue, "Échap", "Esc")}</kbd><span>{tr(config.langue, "Fermer une fiche", "Close game details")}</span></div>
          <div class="ligne-raccourci"><kbd>{tr(config.langue, "Clic droit", "Right click")}</kbd><span>{tr(config.langue, "Menu contextuel", "Context menu")}</span></div>
        </div>
        <p class="aide">{tr(config.langue, "Sans effet pendant une saisie de texte.", "Disabled while typing in a text field.")}</p>

        <div class="motion-studio">
        <div class="motion-section-head"><p class="eyebrow">{tr(config.langue, "Style d’animation", "Draw animation style")}</p><span class="motion-current">{ANIMATION_STYLE_LABELS[config.animationStyle]}</span></div>
        <p class="aide">{tr(config.langue, "Clique pour choisir et prévisualiser aussitôt. Regroupés par famille.", "Click to select and preview immediately. Grouped by family.")}</p>
        <div class="motion-family-grid">
        {#each ANIMATION_FAMILLES as fam}
          <div class="famille motion-family">
            <p class="titre-famille"><span>{fam.titre}</span><span class="motion-family-count">{fam.styles.length}</span></p>
            <div class="galerie motion-gallery">
              {#each fam.styles as s}
                <button
                  class="vignette"
                  class:active={config.animationStyle === s} aria-pressed={config.animationStyle === s}
                  disabled={previewEnCours}
                  onclick={() => choisirEtApercuAnimation(s)}
                >
                  <span class="motion-choice-label">{ANIMATION_STYLE_LABELS[s]}</span><svg class="motion-choice-check" viewBox="0 0 16 16" width="16" height="16" fill="none" aria-hidden="true"><path d="m3 8 3 3 7-7" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>
                </button>
              {/each}
            </div>
          </div>
        {/each}
        </div>

        <div class="motion-section-head"><p class="eyebrow">{tr(config.langue, "Effet de révélation", "Reveal effect")}</p><span class="motion-current">{REVEAL_EFFECT_LABELS[config.revealEffect]}</span></div>
        <p class="aide">{tr(config.langue, "Idem : un clic choisit et lance l’aperçu.", "Same here: one click selects and starts the preview.")}</p>
        <div class="motion-family-grid">
        {#each EFFECT_FAMILLES as fam}
          <div class="famille motion-family">
            <p class="titre-famille"><span>{fam.titre}</span><span class="motion-family-count">{fam.effets.length}</span></p>
            <div class="galerie motion-gallery">
              {#each fam.effets as ef}
                <button
                  class="vignette"
                  class:active={config.revealEffect === ef} aria-pressed={config.revealEffect === ef}
                  disabled={previewEnCours}
                  onclick={() => choisirEtApercuEffet(ef)}
                >
                  <span class="motion-choice-label">{REVEAL_EFFECT_LABELS[ef]}</span><svg class="motion-choice-check" viewBox="0 0 16 16" width="16" height="16" fill="none" aria-hidden="true"><path d="m3 8 3 3 7-7" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>
                </button>
              {/each}
            </div>
          </div>
        {/each}
        </div>

        <div class="zone-apercu">
          <div class="preview-head">
            <div class="preview-heading"><span class="motion-emblem" aria-hidden="true"><svg class="motion-orbit" viewBox="0 0 40 40" fill="none"><circle cx="20" cy="20" r="17" stroke="currentColor" stroke-opacity=".5" stroke-dasharray="3 4"/><path d="M20 3a17 17 0 0 1 17 17" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/></svg><Dices size={19} strokeWidth={2}/></span><span>{tr(config.langue, "Studio d’animation", "Animation studio")}</span></div>
            <span class="preview-status" class:running={previewEnCours} role="status" class:preview-failed={previewErreur && !previewEnCours}>{previewEnCours ? tr(config.langue, "En cours", "Playing") : previewErreur ? tr(config.langue, "Indisponible", "Unavailable") : tr(config.langue, "Prêt", "Ready")}</span>
          </div>
          <div class="scene-apercu" bind:this={previewContainerEl}>
            {#if !previewEnCours}
              <div class="preview-idle" aria-hidden="true"><Dices size={28} strokeWidth={1.5}/><span>{tr(config.langue, "Choisis un effet ou lance un aperçu", "Choose an effect or start a preview")}</span></div>
            {/if}
            <canvas class="canvas-apercu" aria-hidden="true" bind:this={previewCanvasEl}></canvas>
          </div>
          {#if previewErreur}<p class="aide motion-preview-error">{tr(config.langue, "Aperçu indisponible. Réessaie.", "Preview unavailable. Try again.")}</p>{/if}
          <div class="boutons-apercu">
            <button class="btn-apercu" onclick={apercuAnimationTirage} disabled={previewEnCours}>
              <Play size={15} strokeWidth={2.2} />
              {previewEnCours ? tr(config.langue, "En cours…", "Previewing…") : tr(config.langue, "Aperçu du tirage", "Draw preview")}
            </button>
            <button class="btn-apercu secondaire" onclick={apercuEffetRevelation} disabled={previewEnCours}>
              <Play size={15} strokeWidth={2.2} />
              {previewEnCours ? tr(config.langue, "En cours…", "Previewing…") : tr(config.langue, "Aperçu de la révélation", "Reveal preview")}
            </button>
          </div>
        </div>
        </div>
      </div>

      <div class="carte-reglage">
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
          Sons courts synthétisés par l'app (aucun fichier audio) : tics pendant le tirage,
          révélation du jeu, déblocage d'un succès, fin de session.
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
    {:else if categorie === "notifications"}
      <NotificationPreferences {config} onConfigChange={saveStudioConfig} {saveStatus} {confirmer} onPreview={onNotificationPreview}/>
    {:else if categorie === "connexion"}
      <div class="carte-reglage">
        <p class="eyebrow">{tr(config.langue, "Clé API RAWG", "RAWG API key")}</p>
        <input type="text" placeholder="Clé API RAWG" value={config.rawgApiKey} onchange={(e) => onConfigChange({ ...config, rawgApiKey: e.currentTarget.value })} />
        <p class="aide">{tr(config.langue, "Utilisée dans la Fiche du jeu pour la recherche automatique de jaquette.", "Used in the game details view for automatic cover searches.")}</p>
      </div>
      <div class="carte-reglage">
        <p class="eyebrow">{tr(config.langue, "Clé API Steam", "Steam API key")}</p>
        <input type="text" placeholder="Clé API Steam" value={config.steamApiKey} onchange={(e) => onConfigChange({ ...config, steamApiKey: e.currentTarget.value })} />
        <p class="eyebrow">SteamID64</p>
        <input type="text" placeholder="SteamID64" value={config.steamId64} onchange={(e) => onConfigChange({ ...config, steamId64: e.currentTarget.value })} />
        <p class="aide">{tr(config.langue, "Utilisées dans Bibliothèque → Importer → Depuis Steam.", "Used in Library → Import → From Steam.")}</p>
      </div>
      <div class="carte-reglage">
        <p class="eyebrow">{tr(config.langue, "SteamGridDB · clé API (facultative)", "SteamGridDB · API key (optional)")}</p>
        <div style="display:flex; gap:8px; align-items:center;">
          <input type={steamGridKeyVisible ? "text" : "password"} placeholder={tr(config.langue,"Coller uniquement la clé personnelle", "Paste your personal key only")} bind:value={steamGridDraft} oninput={invaliderTestSteamGridDB} onchange={() => { onConfigChange({ ...config, steamgriddbApiKey: steamGridDraft.trim() }); }} autocomplete="off" spellcheck="false" />
          <button class="btn-sgdb-action" type="button" onclick={() => (steamGridKeyVisible = !steamGridKeyVisible)} aria-label={steamGridKeyVisible ? tr(config.langue,"Masquer la clé", "Hide key") : tr(config.langue,"Afficher la clé", "Show key")}>
            {#if steamGridKeyVisible}<EyeOff size={15}/>{:else}<Eye size={15}/>{/if}
          </button>
        </div>
        <button class="btn-sgdb-action" onclick={testerSteamGridDB} disabled={steamGridTesting || !steamGridDraft.trim()}>
          {#if steamGridTesting}<Loader2 size={15}/>{:else}<Link2 size={15}/>{/if}
          {tr(config.langue, "Tester la connexion SteamGridDB", "Test SteamGridDB connection")}
        </button>
        {#if steamGridTestMessage}<p class="aide" role="status" style:color={steamGridTestOk ? "var(--success)" : "var(--danger)"}>{steamGridTestMessage}</p>{/if}
        <p class="aide">{tr(config.langue,
          "Avec clé : recherches intégrées, choix du jeu, galerie de jaquettes portrait/paysage/carré et aperçu. Sans clé : ouvre le site dans le navigateur puis importe une image locale ou une URL dans l'atelier. La clé Steam Web API ne convient pas.",
          "With a key: in-app game search, portrait/landscape/square artwork galleries and previews. Without a key: browse the website, then import a local image or direct URL in the studio. A Steam Web API key will not work.")}</p>
        <p class="aide">{tr(config.langue,"Récupérer une clé : steamgriddb.com/profile/preferences/api", "Get a key: steamgriddb.com/profile/preferences/api")}</p>
      </div>
      <div class="carte-reglage">
        <p class="eyebrow">{tr(config.langue, "Sources de recherche automatique de jaquette actives", "Enabled automatic cover search sources")}</p>
        <p class="aide">{tr(config.langue, "Désactive une source pour ne plus la voir proposée dans la Fiche du jeu.", "Disable a source to hide it from the game details view.")}</p>
        <div class="ligne-toggle">
          <span>Steam (aucune clé)</span>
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
      </div>
    {:else if categorie === "apparence"}
      <div class="carte-reglage">
        <ThemeStudio value={config.theme} langue={config.langue} onChange={theme => saveStudioConfig({ ...config, theme })} {saveStatus} />
      </div>
      <div class="carte-reglage">
        <p class="eyebrow">{tr(config.langue, "Densité d’affichage", "Display density")}</p>
        <MotionDropdown id="density-list" label={tr(config.langue, "Densité d’affichage", "Display density")} value={config.densite}
          items={[
          { value: "compact", label: tr(config.langue, "Compact", "Compact") },
          { value: "normal", label: tr(config.langue, "Normal", "Normal") },
          { value: "confortable", label: tr(config.langue, "Confortable", "Comfortable") },
          { value: "spacieux", label: tr(config.langue, "Spacieux (zone élargie)", "Spacious (wider area)") }
          ]} onChange={v => onConfigChange({ ...config, densite: v as AppConfig["densite"] })} />

        <div class="ligne-toggle">
          <span>{tr(config.langue, "Afficher la jaquette du jeu tiré dans le résultat", "Show the drawn game cover in the result")}</span>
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
          <span>{tr(config.langue, "Afficher le sélecteur de thème dans l’en-tête", "Show the theme selector in the header")}</span>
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
      <div class="carte-reglage">
        <p class="eyebrow">{tr(config.langue, "Statuts existants", "Existing statuses")}</p>
        <p class="aide">
          Masquer un statut le retire des sélecteurs (Fiche, filtres) sans toucher aux jeux qui
          l'ont déjà — seuls les statuts personnalisés (pas les 5 d'origine) peuvent être supprimés.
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

        <p class="eyebrow">{tr(config.langue, "Ajouter un statut personnalisé", "Add a custom status")}</p>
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
    {:else if categorie === "donnees"}
      <div class="carte-reglage">
        <p class="eyebrow">{tr(config.langue, "Importer des jeux", "Import games")}</p>
        <p class="aide">
          {tr(config.langue,
            "L’import (Steam, liste/CSV, archive .zip d’une bibliothèque exportée) se fait depuis Bibliothèque → Importer : il est propre à chaque plateforme et reste géré là où la plateforme active est déjà sélectionnée.",
            "Importing (Steam, list/CSV, exported library .zip) is done from Library → Import: it is platform-specific and stays where the active platform is already selected."
          )}
        </p>
      </div>

      <div class="carte-reglage recovery-center" aria-busy={diagnosticEnCours}>
        <p class="eyebrow">{tr(config.langue, "Centre de récupération · Jaquettes", "Recovery center · Covers")}</p>
        <p class="aide">{tr(config.langue, "Analyse locale des bibliothèques enregistrées. Aucun fichier ne sera modifié ni supprimé. Les en-têtes sont contrôlés, pas le décodage complet des images.", "Local scan of saved libraries. No file is changed or deleted. Image headers are checked, not full image decoding.")}</p>
        <button class="btn-sauvegarde" onclick={analyserJaquettes} disabled={diagnosticEnCours || sauvegardeEnCours || restaurationEnCours || suppressionEnCours || confirmationSuppression || restaurationTerminee || suppressionTerminee}>
          {#if diagnosticEnCours}<Loader2 size={15} class="spin" />{:else}<Database size={15} />{/if}
          {diagnosticEnCours ? tr(config.langue, "Analyse en cours…", "Scanning…") : tr(config.langue, "Analyser les jaquettes", "Scan covers")}
        </button>
        {#if diagnosticError}<p class="aide aide-danger" role="alert">{tr(config.langue, "Analyse interrompue : ", "Scan stopped: ")}{diagnosticError}</p>{/if}
        {#if diagnostic}
          <p class="aide" role="status">{tr(config.langue, "Instantané à ", "Snapshot at ")}{diagnosticTime} · {diagnostic.games} {tr(config.langue, "jeux", "games")} · {diagnostic.libraries} {tr(config.langue, "bibliothèques", "libraries")}</p>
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
            <div class="recovery-issues">
              {#each diagnostic.problems.slice(diagnosticPage * diagnosticPageSize, (diagnosticPage + 1) * diagnosticPageSize) as problem}
                <div class="recovery-issue"><strong>{problem.gameName} · {problem.platform}</strong><span>{diagnosticLabel(problem.status)}</span>{#if problem.candidate}<code>{problem.candidate}</code>{/if}</div>
              {/each}
            </div>
            {#if diagnostic.problems.length > diagnosticPageSize}
              <div class="recovery-pagination">
                <button class="btn-sauvegarde" disabled={diagnosticPage === 0} onclick={() => diagnosticPage--}>{tr(config.langue, "Précédent", "Previous")}</button>
                <span>{diagnosticPage + 1} / {Math.ceil(diagnostic.problems.length / diagnosticPageSize)}</span>
                <button class="btn-sauvegarde" disabled={(diagnosticPage + 1) * diagnosticPageSize >= diagnostic.problems.length} onclick={() => diagnosticPage++}>{tr(config.langue, "Suivant", "Next")}</button>
              </div>
            {/if}
            {#if diagnostic.problemCount > diagnostic.problems.length}<p class="aide">{tr(config.langue, "Détail limité aux 200 premières références ; les compteurs restent globaux.", "Details limited to the first 200 references; counts remain global.")}</p>{/if}
          {/if}
          <p class="aide">{tr(config.langue, "Après sauvegarde, ouvre la fiche du jeu et sélectionne manuellement la bonne image locale. Ne supprime pas les candidates non référencées sur la seule foi de ce rapport. Relance l’analyse après modification.", "After backing up, open the game details and manually select the correct local image. Do not delete unreferenced candidates based solely on this report. Scan again after changes.")}</p>
        {/if}
      </div>

      <div class="carte-reglage data-operation" aria-busy={sauvegardeEnCours}>
        <div class="data-operation-heading"><span class="data-operation-icon"><Download size={21}/></span><div><p class="eyebrow">{tr(config.langue, "Sauvegarde complète", "Full backup")}</p><p class="aide">ZIP · {tr(config.langue,"Données et jaquettes","Data and covers")}</p></div></div>
        <p class="aide">
          {tr(config.langue,
            "Exporte tout le dossier de données (réglages, plateformes, toutes les bibliothèques, jaquettes et historique) en une seule archive. L’export Bibliothèque → Exporter ne couvre qu’une plateforme.",
            "Exports the whole data folder (settings, platforms, all libraries, covers and history) into one archive. Library → Export only covers one platform."
          )}
        </p>
        <p class="eyebrow">{tr(config.langue, "Mot de passe (optionnel)", "Password (optional)")}</p>
        <input type="password" placeholder={tr(config.langue, "Laisser vide pour ne pas chiffrer", "Leave empty for no encryption")} bind:value={motDePasseExport} disabled={diagnosticEnCours || sauvegardeEnCours || restaurationEnCours || suppressionEnCours} />
        <p class="aide">{tr(config.langue, "Choisis un nouveau fichier hors du dossier de données. Le ZIP est relu avant validation ; une sauvegarde existante n’est jamais écrasée.", "Choose a new file outside the data folder. The ZIP is read back before completion; existing backups are never overwritten.")}</p>
        <p class="aide">
          {#if motDePasseExport.trim()}
            {tr(config.langue, "L’archive sera chiffrée (AES-256) — garde ce mot de passe, il ne peut pas être récupéré s’il est perdu.", "The archive will be encrypted (AES-256) — keep this password safe, it cannot be recovered if lost.")}
          {:else}
            {tr(config.langue, "Aucun mot de passe : l’archive ne sera pas chiffrée.", "No password: the archive will not be encrypted.")}
          {/if}
        </p>
        <button class="btn-sauvegarde" onclick={exporterSauvegarde} disabled={diagnosticEnCours || sauvegardeEnCours || restaurationEnCours || suppressionEnCours}>
          {#if sauvegardeEnCours}<Loader2 size={15} strokeWidth={2.2} class="spin" />{:else}<Download size={15} strokeWidth={2.2} />{/if}
          {sauvegardeEnCours ? tr(config.langue,"Sauvegarde en cours…","Backup in progress…") : tr(config.langue, "Créer une sauvegarde", "Create backup")}
        </button>
        {#if messageDonnees && dataMessageKind === "backup"}<p class="message-donnees" class:data-error={dataMessageError} role={dataMessageError ? "alert" : "status"}>{messageDonnees}</p>{/if}
      </div>

      <div class="carte-reglage data-operation" aria-busy={restaurationEnCours}>
        <div class="data-operation-heading"><span class="data-operation-icon"><Upload size={21}/></span><div><p class="eyebrow">{tr(config.langue, "Restauration", "Restore")}</p><p class="aide">{tr(config.langue,"Validation et récupération","Validation and recovery")}</p></div></div>
        <p class="aide aide-danger">
          ⚠️ {tr(config.langue, "Le ZIP est contrôlé et extrait à part avant remplacement. Les anciennes données sont conservées comme copie de récupération. Redémarre l’application après restauration.", "The ZIP is checked and extracted separately before replacement. Previous data is preserved for recovery. Restart the app after restoration.")}
        </p>
        <p class="eyebrow">{tr(config.langue, "Mot de passe (optionnel — seulement si l’archive en avait un)", "Password (optional — only if the archive had one)")}</p>
        <input type="password" placeholder={tr(config.langue, "Laisser vide si l’archive n’est pas chiffrée", "Leave empty if the archive is not encrypted")} bind:value={motDePasseImport} disabled={diagnosticEnCours || restaurationEnCours || sauvegardeEnCours || suppressionEnCours} />
        <button class="btn-restaurer" onclick={restaurerSauvegarde} disabled={diagnosticEnCours || restaurationEnCours || sauvegardeEnCours || suppressionEnCours}>
          {#if restaurationEnCours}<Loader2 size={15} strokeWidth={2.2} class="spin" />{:else}<Upload size={15} strokeWidth={2.2} />{/if}
          {tr(config.langue, "Restaurer une sauvegarde", "Restore backup")}
        </button>
        {#if messageDonnees && dataMessageKind === "restore"}<p class="message-donnees" class:data-error={dataMessageError} role={dataMessageError ? "alert" : "status"}>{messageDonnees}</p>{/if}
      </div>

      <div class="carte-reglage zone-danger">
        <p class="eyebrow danger">⚠️ {tr(config.langue, "Zone de danger", "Danger zone")}</p>
        <p class="aide">
          {tr(config.langue,
            "Supprime toutes les données de GameDraw : jeux, plateformes, historique, succès, réglages et jaquettes téléchargées. Cette action est irréversible — exporte une sauvegarde avant si nécessaire.",
            "Deletes all GameDraw data: games, platforms, history, achievements, settings and downloaded covers. This cannot be undone — export a backup first if needed."
          )}
        </p>
        <button class="btn-danger" disabled={diagnosticEnCours || restaurationEnCours || sauvegardeEnCours || suppressionEnCours} onclick={() => { confirmationSuppression = true; saisieSuppression = ""; messageDonnees = null; }}>
          <Trash2 size={15} strokeWidth={2.2} />
          {tr(config.langue, "Supprimer toutes les données…", "Delete all data…")}
        </button>

      </div>
    {:else if categorie === "misesajour"}
      <GithubUpdatesView {config} {onConfigChange} {confirmer} {canPrepareUpdate} {discoveredUpdate} />
    {:else if categorie === "apropos"}
      <div class="carte-reglage carte-apropos">
        <div class="apropos-entete">
          <div class="apropos-logo">🎲</div>
          <div>
            <p class="apropos-nom">{APP_NAME}</p>
            <p class="apropos-version">{tr(config.langue, "Version", "Version")} {APP_VERSION}</p>
          </div>
        </div>
        <p class="aide apropos-description">
          {tr(config.langue, "Application locale de tirage et de gestion de bibliothèque de jeux vidéo, conçue pour Windows.", "Local-first game drawing and video game library management app designed for Windows.")}
        </p>
      </div>

      <div class="carte-reglage" aria-label={tr(config.langue, "Journal des changements", "Changelog")}>
        <p class="eyebrow">{tr(config.langue, "Nouveautés — GameDraw 1.0.8", "What's new — GameDraw 1.0.8")}</p>
        <ul class="gd-release-notes">
          <li>{tr(config.langue, "Notifications Windows : identité portable explicite, test natif et notifications intégrées satinées.", "Windows notifications: explicit portable identity, native test and satin in-app notifications.")}</li>
          <li>{tr(config.langue, "Transition T1 : choix Portable, NSIS ou MSI et téléchargement vérifié SHA-256 ; reflet miroir au démarrage.", "T1 transition: Portable, NSIS or MSI selection and SHA-256 verified download; startup mirror sweep.")}</li>
          <li>{tr(config.langue, "T2C2 : écritures ordonnées, fichiers temporaires synchronisés et confirmations satinées.", "T2C2: ordered writes, synced temporary files and satin confirmations.")}</li>
          <li>{tr(config.langue, "T2C1 : validation cryptographique des releases, qualification updater isolée et cartes satinées.", "T2C1: cryptographic release validation, isolated updater qualification and satin cards.")}</li>
          <li>{tr(config.langue, "T2B : reflet miroir ralenti, migration Tauri 2.12 préparée séparément.", "T2B: slower startup mirror, separate Tauri 2.12 migration preparation.")}</li>
          <li>{tr(config.langue, "T2A : détection native MSI/NSIS, contrôle du fichier téléchargé et rail animé. Installation signée en préparation.", "T2A: native MSI/NSIS detection, cached file validation and animated navigation rail. Signed installation in preparation.")}</li>
          <li>{tr(config.langue, "Catalogue et Importer réunis dans « Importer des jeux », avec aperçu et confirmation avant chaque ajout.", "Catalog and Import unified under ‘Import games’, with preview and confirmation before adding.")}</li>
          <li>{tr(config.langue, "SteamGridDB sans clé : aperçu de l’image et confirmation avant téléchargement.", "SteamGridDB without a key: preview artwork before downloading and applying.")}</li>
          <li>{tr(config.langue, "Menu contextuel sur les jaquettes : modifier, image locale, SteamGridDB et retrait confirmé.", "Cover right-click menu: edit, local file, SteamGridDB and confirmed removal.")}</li>
          <li>{tr(config.langue, "Lancement du site SteamGridDB dans le navigateur par défaut (permissions Tauri corrigées).", "SteamGridDB website opens in the default browser (fixed Tauri permissions).")}</li>
          <li>{tr(config.langue, "Confirmation d’import claire et bouton pour fermer l’atelier après application.", "Explicit success message and button to close the cover studio.")}</li>
          <li>{tr(config.langue, "Paramétrage du dépôt GitHub masqué ; seuls les réglages utiles restent affichés.", "GitHub repository editor is hidden; user-facing update settings remain.")}</li>
          <li>{tr(config.langue, "Atelier de jaquettes repositionné au-dessus de la fiche pour éviter le contenu coupé.", "Cover studio is no longer clipped by the game-details dialog.")}</li>
          <li>{tr(config.langue, "Version, README FR/EN et documentation DEV-HUB mis à jour.", "Updated version, FR/EN readmes and DEV-HUB documentation.")}</li>
        </ul>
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

  .carte-apropos {
    background: linear-gradient(135deg, color-mix(in srgb, var(--accent) 12%, var(--surface)), var(--surface));
  }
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
    background: linear-gradient(160deg, var(--studio-top, var(--card)), var(--studio-bottom, var(--card)));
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
  .settings-orbit { position:absolute; inset:0; width:100%; height:100%; pointer-events:none; transition:transform 240ms var(--ui-ease); }
  @media (hover:hover) and (pointer:fine) and (prefers-reduced-motion:no-preference) { .settings-hero-emblem:hover .settings-orbit { transform:rotate(18deg); } }
  @media(prefers-reduced-motion:reduce),(forced-colors:active) { .settings-orbit { transition:none; transform:none; } }
  .settings-hero-text { min-width:0; overflow-wrap:anywhere; }
  .settings-hero-text .eyebrow { color:var(--studio-muted,var(--muted)); margin:0 0 3px; }
  .settings-hero-text h2 { margin:0 0 4px; font-family:var(--font-display); font-size:clamp(1.12rem,2.4vw,1.5rem); line-height:1.2; color:var(--studio-text,var(--text)); }
  .settings-hero-text p:last-child { color:var(--studio-muted,var(--muted)); margin:0; font-size:.8rem; line-height:1.45; }
  .settings-save-status { min-width:0; display:flex; align-items:center; flex-wrap:wrap; gap:8px; border:1px solid var(--border); border-radius:10px; padding:8px 10px; font-size:.78rem; color:var(--studio-muted,var(--muted)); background:var(--input); overflow-wrap:anywhere; }
  .settings-save-status > span[role="status"] { flex:1; min-width:0; }
  .settings-save-icon { display:grid; place-items:center; flex:0 0 26px; height:26px; border-radius:8px; border:1px solid var(--border); background:var(--card); color:var(--studio-ink,var(--accent)); }
  .settings-save-status.save-error { color:var(--studio-danger-ink,var(--danger)); background:var(--card); border-color:var(--studio-danger-ink,var(--danger)); }
  .save-error .settings-save-icon { color:inherit; }
  .settings-save-retry { font:inherit; font-weight:700; color:inherit; border:1px solid currentColor; border-radius:7px; padding:6px 10px; background:transparent; cursor:pointer; }
  .settings-save-retry:hover { background:color-mix(in srgb,currentColor 8%,transparent); }
  @media(forced-colors:active) { .settings-nav-edge,.settings-orbit { display:none; } .settings-nav-icon,.settings-hero-emblem,.settings-save-status { border:1px solid CanvasText; } .item-sidebar.active { outline:2px solid Highlight; } }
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
    background: linear-gradient(160deg, var(--studio-top, var(--card)), var(--studio-bottom, var(--card)));
    color: var(--studio-text, var(--text));
    box-shadow: inset 0 1px color-mix(in srgb, var(--text) 10%, transparent), 0 2px 6px var(--studio-shadow, #00000029), 0 8px 20px var(--studio-shadow, #00000029);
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
     remplace une liste déroulante : tout est visible d'un coup d'œil et un
     seul clic sélectionne ET lance l'aperçu. */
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
    background: transparent;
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
  .recovery-pagination { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }

  .aide-danger {
    color: var(--danger);
    font-size: 0.82rem;
    margin: 0;
  }
  .aide-danger code {
    background: color-mix(in srgb, var(--danger) 18%, transparent);
    padding: 1px 6px;
    border-radius: 4px;
    font-family: var(--font-mono, monospace);
  }
  .actions-danger {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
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
  .btn-annuler {
    background: transparent;
    color: var(--studio-muted, var(--muted));
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 8px 14px;
    font-family: var(--font-body);
    font-size: 0.85rem;
    cursor: pointer;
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
    background: color-mix(in srgb, var(--accent) 13%, var(--input));
    cursor: pointer;
    align-self: flex-start;
    font-size: .81rem;
  }
  .btn-sgdb-action:hover:not(:disabled) { background: color-mix(in srgb, var(--accent) 25%, var(--input)); }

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
  .gd-delete-dialog { width: min(480px, 100%); max-height: min(calc(100dvh - 36px), 740px); min-width: 0; overflow-wrap: anywhere; overflow-y: auto; display: flex; flex-direction: column; align-items: stretch; gap: 14px; background: linear-gradient(155deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); color: var(--text); padding: clamp(16px,4vw,30px); border-radius: 22px; border: 1px solid color-mix(in srgb,var(--danger) 37%,var(--border)); box-shadow: 0 25px 100px rgba(0,0,0,.53); animation: gd-dialog-in .24s cubic-bezier(.2,1,.3,1); }
  .gd-delete-dialog h2 { color: var(--text); font-family: var(--font-display); margin: 0; font-size: 1.45rem; line-height: 1.2; text-align: center; }
  .gd-delete-dialog p { margin: 0; color: var(--studio-muted, var(--muted)); line-height: 1.6; font-size: .91rem; }
  .gd-delete-emblem { margin: auto; display: grid; place-items: center; width: 62px; height: 62px; color: var(--danger); border: 1px solid color-mix(in srgb,var(--danger) 60%,transparent); border-radius: 19px; background: color-mix(in srgb,var(--danger) 14%,transparent); box-shadow: 0 0 26px color-mix(in srgb,var(--danger) 20%,transparent); }
  .gd-delete-success { color: var(--success); border-color: var(--success); background: color-mix(in srgb,var(--success) 13%,transparent); }
  .gd-delete-dialog label { color: var(--text); font-weight: 700; font-size: .85rem; }
  .gd-delete-input { width: 100%; padding: 12px 14px; background: var(--input); border: 1px solid var(--border); color: var(--text); border-radius: 10px; font-family: var(--font-mono); }
  .gd-delete-dialog .gd-delete-error { color: var(--studio-danger-ink, var(--danger)); font-weight:700; }
  .gd-delete-warning { display: flex; align-items: flex-start; gap: 10px; padding: 12px; background: color-mix(in srgb, var(--warning) 9%, transparent); border: 1px solid color-mix(in srgb, var(--warning) 40%, transparent); border-radius: 12px; font-size: .82rem; color: var(--text); line-height: 1.5; }
  .gd-delete-warning :global(svg) { flex-shrink: 0; color: var(--warning); }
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
  .gd-release-notes { margin:0; padding-left:18px; color:var(--text); display:grid; gap:8px; font-size:.86rem; line-height:1.5; }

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
  .motion-emblem .motion-orbit { position:absolute; inset:0; width:100%; height:100%; pointer-events:none; transition:transform 240ms ease; }
  .motion-studio .preview-status { background:var(--studio-bottom,var(--card)); color:var(--studio-muted,var(--muted)); border-radius:8px; }
  .motion-studio .preview-status.running { color:var(--studio-ink,var(--accent)); border-color:var(--studio-outline,var(--accent)); }
  .motion-studio .preview-status.preview-failed, .motion-preview-error { color:var(--studio-danger-ink,var(--danger)); border-color:currentColor; }
  .motion-preview-error { border:1px solid currentColor; border-radius:8px; padding:8px; }
  .motion-studio .scene-apercu { min-height:180px; background:var(--studio-bottom,var(--card)); box-shadow:inset 0 0 0 3px color-mix(in srgb,var(--text) 8%,transparent),inset 0 5px 16px var(--studio-shadow,#00000029); }
  .motion-studio .preview-idle { color:var(--studio-muted,var(--muted)); }
  .motion-studio .boutons-apercu { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,180px),1fr)); }
  .motion-studio .btn-apercu { justify-content:center; min-height:40px; transition:border-color 150ms ease,transform 150ms ease; }
  .motion-studio .btn-apercu :global(svg) { flex:none; }
  .motion-studio .btn-apercu.secondaire { background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); color:var(--studio-ink,var(--accent)); border-color:var(--studio-outline,var(--accent)); }
  @media (hover:hover) and (pointer:fine) {
    .motion-gallery .vignette:hover:not(:disabled):not(.active), .motion-studio .btn-apercu:hover:not(:disabled) { transform:translateY(-1px); }
    .motion-emblem:hover .motion-orbit { transform:rotate(18deg); }
  }
  @media (prefers-reduced-motion:reduce),(forced-colors:active) {
    .motion-gallery .vignette,.motion-studio .btn-apercu,.motion-orbit { transition:none; }
    .motion-gallery .vignette:hover:not(:disabled):not(.active),.motion-studio .btn-apercu:hover:not(:disabled),.motion-emblem:hover .motion-orbit { transform:none; }
  }
  @media (forced-colors:active) {
    .motion-family,.motion-emblem,.motion-studio .zone-apercu,.motion-studio .scene-apercu,.motion-current,.motion-family-count,.motion-studio .preview-status { background:Canvas; color:CanvasText; border:1px solid CanvasText; box-shadow:none; }
    .motion-gallery .vignette,.motion-studio .btn-apercu,.motion-studio .btn-apercu.secondaire { background:ButtonFace; color:ButtonText; border:1px solid ButtonText; box-shadow:none; }
    .motion-gallery .vignette.active { outline:2px solid Highlight; outline-offset:-3px; }
    .motion-gallery .vignette:disabled,.motion-studio .btn-apercu:disabled { border-style:dashed; color:GrayText; }
    .motion-gallery .vignette:focus-visible,.motion-studio .btn-apercu:focus-visible { outline:2px solid Highlight; outline-offset:2px; }
    .motion-orbit { display:none; }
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
</style>
