<script lang="ts">
  import { motionEntrance, motionScrollBehavior } from "./ui-motion";
  import { onMount, onDestroy, tick, untrack } from "svelte";
  import { Download, RefreshCw, ExternalLink, CheckCircle2, AlertTriangle, GitBranch, ShieldCheck, FolderOpen } from "@lucide/svelte";
  import { openUrl, revealItemInDir } from "@tauri-apps/plugin-opener";
  import { downloadBusy, downloadPercent, downloadStages, readyDownloadIdentity, inspectReadyDownload } from "./update-download";
  import { invoke } from "@tauri-apps/api/core";
  import { SIGNED_UPDATER_QUALIFICATION, SIGNED_INSTALL_QUALIFICATION } from "./signed-updater-capability";
  import { api, updateDownloadState, persistenceStatus, checkPersistence, nativePersistenceStatus, testUpdateHandoff, installQualifiedUpdate, finishPortableHandoff, type GithubRelease } from "./api";
  import { APP_VERSION, APP_BUILD } from "./app-meta";
  import { tr } from "./i18n";
  import type { AppConfig } from "./types";
  import UpdateNotification from "./UpdateNotification.svelte";
  import { selectedDownloadAsset, selectedCachedUpdate, signedCachedUpdate, portableSignedCachedUpdate, signedRequest, cacheIdentity, inspectCachedUpdate, assetPourEdition, assetsPourEdition, editionEffective, autoDownloadAutorise, editionAsset, type UpdateEdition, type RuntimeEdition } from "./github-updates";

  let { config, onConfigChange, confirmer, canPrepareUpdate, discoveredUpdate = null }: {
    config: AppConfig;
    onConfigChange: (value: AppConfig) => void;
    confirmer: (question: string) => Promise<boolean>;
    canPrepareUpdate: () => boolean;
    discoveredUpdate?: GithubRelease | null;
  } = $props();

  // Réglage éditeur : dépôt officiel caché à l’utilisateur final.
  const OFFICIAL_REPO = "FaboulousSan/GameDraw";
  let previewNotification = $state(false);
  let exe = $state("");
  let detected = $state<RuntimeEdition>("development");
  let runtimeReady = $state(false);
  let signedAvailable = $state(false);
  let checkingSignature = $state(false);
  let signatureStatus = $state("");
  let signatureKey = $state("");
  let checkingWrites = $state(false);
  let checkingHandoff = $state(false);
  let installing = $state(false);
  let confirmingInstall = $state(false);
  let handoffStatus = $state("");
  type UpdateObservation = { receipt: { sourceVersion: string; targetVersion: string; edition: string; assetName: string; requestedAt: string; failed: boolean }; currentVersion: string; currentEdition: string; status: "otherEdition" | "targetObserved" | "handoffError" | "unconfirmed" | "portableFileObserved" | "portableMismatch" | "portableUnverified" };
  let observation = $state<UpdateObservation | null>(null);
  let observationError = $state("");
  let observationBusy = $state(false);
  async function refreshObservation() {
    if (observationBusy || !cacheViewAlive) return;
    observationBusy = true; observationError = "";
    try { const result = await invoke<UpdateObservation | null>("last_update_observation"); if (cacheViewAlive) observation = result; }
    catch (e) { if (cacheViewAlive) { observation = null; observationError = String(e); } }
    finally { observationBusy = false; }
  }
  function observationLabel(status: UpdateObservation["status"]) {
    switch (status) {
      case "portableFileObserved": return tr(config.langue,"Fichier portable conforme au reçu (nom, taille, SHA-256). Vérifie les données et les jaquettes.","Portable file matches the receipt (name, size, SHA-256). Verify data and covers.");
      case "portableMismatch": return tr(config.langue,"Le portable ouvert ne correspond pas au reçu. Ne supprime pas l’ancien EXE ni la sauvegarde.","Running portable does not match the receipt. Keep the old EXE and backup.");
      case "portableUnverified": return tr(config.langue,"Version cible observée, empreinte du portable non vérifiée.","Target version observed, portable fingerprint unverified.");
      case "targetObserved": return tr(config.langue,"Version cible observée ; intégrité des données à vérifier.","Target version observed; verify data integrity.");
      case "otherEdition": return tr(config.langue,"Autre édition ouverte : résultat non confirmé.","Different edition opened: outcome not confirmed.");
      case "handoffError": return tr(config.langue,"Erreur lors de la transmission de mise à jour.","Update handoff reported an error.");
      default: return tr(config.langue,"Résultat non confirmé : annulation, échec ou redémarrage restant possibles.","Outcome unconfirmed: cancellation, failure or a pending restart are possible.");
    }
  }
  async function rehearsingHandoff() {
    if (cacheBusy || checkingHandoff || installing) return;
    if (!canPrepareUpdate()) { handoffStatus = tr(config.langue,"Ferme la fiche et termine le tirage ou la session avant le contrôle.","Close the game details and finish the draw or session before checking."); return; }
    checkingHandoff = true; handoffStatus = "";
    try {
      await testUpdateHandoff();
      handoffStatus = tr(config.langue,"Réservation exclusive testée et libérée. Aucun fichier installé.","Exclusive reservation tested and released. Nothing installed.");
    } catch (e) { handoffStatus = String(e); }
    finally { checkingHandoff = false; }
  }
  async function installQualification() {
    if (cacheBusy || !SIGNED_INSTALL_QUALIFICATION || !signedAvailable || installing || confirmingInstall || checkingHandoff || checkingSignature || downloading || !signedCached) return;
    if (!canPrepareUpdate()) { handoffStatus = tr(config.langue,"Termine les opérations en cours avant l’installation.","Finish active operations before installing."); return; }
    const selection = signedCached;
    const key = cacheIdentity(selection);
    const request = signedRequest(selection);
    confirmingInstall = true;
    try {
      if (!await confirmer(tr(config.langue, `QUALIFICATION WINDOWS — données de test sauvegardées uniquement. Installer ${request.assetName} (${request.tag}) ? GameDraw va se fermer.`, `WINDOWS QUALIFICATION — backed-up test data only. Install ${request.assetName} (${request.tag})? GameDraw will close.`))) return;
    } finally { confirmingInstall = false; }
    if (!cacheViewAlive || cacheIdentity(signedCached) !== key || downloading || checkingSignature || installing || checkingHandoff || cacheBusy || !canPrepareUpdate()) return;
    installing = true; handoffStatus = "";
    // Prevent new user interactions during the synchronous reservation/IPC handoff.
    const stop = (event: Event) => { event.preventDefault(); event.stopImmediatePropagation(); };
    const events = ["click", "pointerdown", "keydown", "contextmenu", "submit", "wheel"];
    events.forEach(name => window.addEventListener(name, stop, {capture:true, passive:false}));
    try { await installQualifiedUpdate(request); handoffStatus = tr(config.langue,"Installation demandée ; vérifier la version après relance.","Installation requested; verify the version after restart."); }
    catch (e) { handoffStatus = String(e) + (persistenceStatus().sealed ? " · " + tr(config.langue,"Écritures suspendues : vérifie que l’installateur est arrêté avant de redémarrer GameDraw.","Writes paused: verify the installer has stopped before restarting GameDraw.") : ""); }
    finally { events.forEach(name => window.removeEventListener(name, stop, true)); installing = false; void refreshObservation(); }
  }
  let persistenceMessage = $state("");
  async function verifierDonnees() {
    if (checkingWrites) return;
    checkingWrites = true; persistenceMessage = "";
    try {
      const status = await checkPersistence();
      const native = await nativePersistenceStatus();
      persistenceMessage = status.sealed || native.sealed
        ? tr(config.langue, "Les écritures sont suspendues. Redémarre GameDraw après la restauration ou la réinitialisation.", "Writes are paused. Restart GameDraw after restore or reset.")
        : status.failedSaves.length || status.pending || native.active || native.exclusive
        ? tr(config.langue, "Des écritures restent en attente ou ont échoué. Réenregistre les données concernées avant de fermer.", "Writes are pending or have failed. Save the affected data again before closing.")
        : tr(config.langue, "File locale et opérations natives libres au moment du contrôle. Aucun échec connu. Ce diagnostic ne réserve pas l'installation.", "Local queue and native operations idle at the time of check. No known failure. This does not reserve installation.");
    } catch (e) { persistenceMessage = String(e); }
    finally { checkingWrites = false; }
  }
  $effect(() => {
    // Any new download invalidates the displayed verification of the previous file.
    void cacheIdentity(signatureCached);
    signatureKey = "";
    signatureStatus = "";
  });
  async function verifierSignature() {
    if (cacheBusy || checkingSignature || !signedAvailable || !signatureCached) return;
    const selection = signatureCached;
    const key = cacheIdentity(selection);
    const request = signedRequest(selection);
    checkingSignature = true; signatureStatus = ""; signatureKey = key;
    try {
      const verified = await invoke<string>(selection.edition === "portable" ? "verify_cached_signed_portable" : "verify_cached_signed_installer", request);
      if (cacheViewAlive && cacheIdentity(signatureCached) === key)
        signatureStatus = tr(config.langue, `Signature éditeur vérifiée pour ${verified}. Aucune installation effectuée.`, `Publisher signature verified for ${verified}. Nothing installed.`);
    } catch (e) {
      if (cacheViewAlive && cacheIdentity(signatureCached) === key)
        signatureStatus = `${tr(config.langue,"Vérification signée impossible","Signature verification failed")} : ${String(e)}`;
    }
    finally { checkingSignature = false; }
  }
  let preparingQa = $state(false);
  let qaStage = $state<{key:string; id:string; directory:string; planPath:string} | null>(null);
  let qaStatus = $state<{key:string; text:string} | null>(null);
  async function preparePortableQa() {
    if (cacheBusy || checkingSignature || downloading || installing || confirmingInstall || checkingHandoff || confirmingDownload || !signedAvailable || signatureCached?.edition !== "portable") return;
    const selection = signatureCached;
    const key = cacheIdentity(selection);
    cacheBusy = true; preparingQa = true; qaStage = null; qaStatus = null;
    try {
      if (!await confirmer(tr(config.langue,"Créer des copies de qualification du portable dans le dossier temporaire Windows ? Jusqu’à 1,8 Gio de fichiers supplémentaires. Aucun remplacement, lancement ou changement de tes données.","Create disposable portable qualification copies in Windows temporary storage? Up to 1.8 GiB additional files. No replacement, execution or changes to your data."))) return;
      if (!cacheViewAlive || cacheIdentity(signatureCached) !== key || downloading) return;
      const stage = await invoke<{id:string; directory:string; planPath:string}>("prepare_cached_portable_qa", signedRequest(selection));
      if (cacheViewAlive && cacheIdentity(signatureCached) === key) qaStage = {...stage,key};
    } catch (e) { if (cacheViewAlive && cacheIdentity(signatureCached) === key) qaStatus = {key,text:String(e)}; }
    finally { cacheBusy = false; preparingQa = false; }
  }
  let preparingSibling = $state(false);
  let siblingResult = $state<{key:string; path:string; version:string; reused:boolean} | null>(null);
  let siblingError = $state<{key:string; text:string} | null>(null);
  async function preparePortableSibling() {
    if (!SIGNED_INSTALL_QUALIFICATION || cacheBusy || checkingSignature || downloading || installing || confirmingInstall || checkingHandoff || confirmingDownload || !signedAvailable || signatureCached?.edition !== "portable") return;
    const selection = signatureCached;
    const key = cacheIdentity(selection);
    cacheBusy = true; preparingSibling = true; siblingResult = null; siblingError = null;
    try {
      if (!await confirmer(tr(config.langue, `QUALIFICATION WINDOWS — préparer ${selection.assetName} à côté de l’ancien EXE ? Utilise une copie de test et une sauvegarde des données. Aucun écrasement ni lancement automatique.`, `WINDOWS QUALIFICATION — prepare ${selection.assetName} beside the old EXE? Use a test copy and a data backup. No overwrite or automatic launch.`))) return;
      if (!cacheViewAlive || cacheIdentity(signatureCached) !== key || downloading) return;
      const result = await invoke<{path:string; version:string; reused:boolean}>("prepare_signed_portable_sibling", signedRequest(selection));
      if (cacheViewAlive && cacheIdentity(signatureCached) === key) siblingResult = {...result,key};
    } catch (e) { if (cacheViewAlive && cacheIdentity(signatureCached) === key) siblingError = {key,text:String(e)}; }
    finally { cacheBusy = false; preparingSibling = false; }
  }
  let closingSibling = $state(false);
  async function closeForPortableHandoff() {
    if (!SIGNED_INSTALL_QUALIFICATION || !signedAvailable || cacheBusy || checkingSignature || downloading || installing || confirmingInstall || checkingHandoff || confirmingDownload || signatureCached?.edition !== "portable" || !siblingResult) return;
    const selection = signatureCached;
    const key = cacheIdentity(selection);
    if (siblingResult.key !== key) return;
    const busyMessage = tr(config.langue,"Termine les opérations et la session en cours avant de quitter pour la mise à jour.","Finish active operations and the session before exiting for the update.");
    if (!canPrepareUpdate()) { siblingError = {key,text:busyMessage}; return; }
    cacheBusy = true; closingSibling = true; siblingError = null;
    try {
      if (!await confirmer(tr(config.langue, `QUALIFICATION WINDOWS — as-tu sauvegardé tes données de test ? Quitter complètement GameDraw après une nouvelle vérification de ${selection.assetName} ? Le nouvel EXE sera lancé après la sortie réelle. L’ancien reste disponible.`, `WINDOWS QUALIFICATION — have you backed up your test data? Fully exit GameDraw after rechecking ${selection.assetName}? The new EXE will launch after the process exits. The old one remains available.`))) return;
      if (!cacheViewAlive || cacheIdentity(signatureCached) !== key || siblingResult?.key !== key) return;
      if (!canPrepareUpdate()) { siblingError = {key,text:busyMessage}; return; }
      const stop = (event: Event) => { event.preventDefault(); event.stopImmediatePropagation(); };
      const events = ["click", "pointerdown", "keydown", "contextmenu", "submit", "wheel"];
      events.forEach(name => window.addEventListener(name, stop, {capture:true, passive:false}));
      try {
        await finishPortableHandoff({tag:selection.tag,assetName:selection.assetName,expectedDigest:selection.digest,expectedSize:selection.size});
        if (cacheViewAlive) siblingError = {key,text:tr(config.langue,"Transmission demandée. Attends la relance ; si elle échoue, conserve les deux EXE et vérifie tes données.","Handoff requested. Wait for restart; if it fails, keep both EXEs and check your data.")};
      } finally { events.forEach(name => window.removeEventListener(name, stop, true)); }
    } catch (e) { if (cacheViewAlive && cacheIdentity(signatureCached) === key) siblingError = {key,text:String(e) + (persistenceStatus().sealed ? " · " + tr(config.langue,"Écritures suspendues : quitte complètement et redémarre GameDraw.","Writes paused: fully exit and restart GameDraw.") : "")}; }
    finally { cacheBusy = false; closingSibling = false; }
  }
  let edition = $derived(editionEffective(config, exe, detected));
  let automatic = $derived(autoDownloadAutorise(config, exe, detected));
  let nativeLocked = $derived(detected === "nsis" || detected === "msi" || detected === "portable");
  const editionOptions: { value: UpdateEdition; label: string }[] = [
    { value: "portable", label: "Portable (.exe)" },
    { value: "nsis", label: "Setup NSIS (.exe)" },
    { value: "msi", label: "Windows Installer (.msi)" },
    { value: "unknown", label: "?" },
  ];
  function choisirEdition(value: UpdateEdition) {
    if (nativeLocked || !runtimeReady || detected === "development") return;
    selectedAsset = assetPourEdition(release?.assets ?? [], value);
    onConfigChange({ ...config, updatesEdition: value, updatesEditionExe: exe,
      updatesAutoDownload: false });
  }
  async function montrerFichier(path: string) {
    try { await revealItemInDir(path); }
    catch (e) { status = `${tr(config.langue, "Impossible d'afficher le fichier", "Unable to reveal the file")} : ${String(e)}`; }
  }
  // Le bouton de la notification amène directement aux actions de téléchargement.
  onMount(async () => {
    const runtime = await Promise.all([api.updateExecutablePath().catch(() => ""), api.updateRuntimeEdition().catch(() => "development" as const)]);
    if (!cacheViewAlive) return;
    [exe, detected] = runtime;
    runtimeReady = true;
    void refreshObservation();
    // The base build has no updater plugin; only the isolated signed qualification exposes this command.
    if (SIGNED_UPDATER_QUALIFICATION && (detected === "msi" || detected === "nsis" || detected === "portable")) void invoke<boolean>(detected === "portable" ? "portable_verifier_available" : "signed_updater_available").then(value => { if (cacheViewAlive) signedAvailable = value; }).catch(() => {});
    selectedAsset = assetPourEdition(release?.assets ?? [], editionEffective(config, exe, detected));
    if (!discoveredUpdate) return;
    await tick();
    if (cacheViewAlive) requestAnimationFrame(() => { if (cacheViewAlive) document.getElementById("gamedraw-update-download")?.scrollIntoView({ behavior: motionScrollBehavior(), block: "center" }); });
  });
  const demoRelease: GithubRelease = {
    version: `${APP_VERSION}-demo`, tag: `v${APP_VERSION}-demo`, title: `GameDraw ${APP_VERSION} (demo)`,
    notes: "Animation, nouveautés, version actuelle et version disponible — aperçu uniquement, aucune release téléchargée.",
    htmlUrl: "https://github.com/FaboulousSan/GameDraw/releases", publishedAt: null, assets: []
  };
  let loading = $state(false);
  let downloading = $derived(downloadBusy($updateDownloadState));
  let confirmingDownload = $state(false);
  let status = $state("");
  let lookupError = $state("");
  let checkedChannel = $state("");
  let feedback = $state<"current"|"available"|"error"|"info">("info");
  const checkFailed = $derived(Boolean(status && lookupError && feedback === "error" && checkedChannel === config.updatesChannel));
  // Reprendre la mise à jour détectée au démarrage, sans une deuxième requête GitHub.
  // svelte-ignore state_referenced_locally
  let release = $state<GithubRelease | null>(discoveredUpdate);
  let receivedBytes = $derived($updateDownloadState.received);
  let totalBytes = $derived($updateDownloadState.total);
  let progress = $derived(downloadPercent($updateDownloadState));
  let transferPhase = $derived($updateDownloadState.phase);
  let transferSteps = $derived(downloadStages($updateDownloadState));
  let qualificationBusy = $derived(installing || confirmingInstall || checkingSignature || checkingHandoff);
  let transferLabels = $derived([tr(config.langue,"Réception","Transfer"),"SHA-256",tr(config.langue,"Fichier prêt","File ready")]);
  function stepLabel(value: string) {
    return value === "complete" ? tr(config.langue,"Terminé","Complete") : value === "failed" ? tr(config.langue,"Échec","Failed") : value === "current" ? tr(config.langue,"En cours","In progress") : tr(config.langue,"En attente","Pending");
  }
  let selectedAsset = $state("");
  let eligibleAssets = $derived(assetsPourEdition(release?.assets ?? [], edition));
  let selectedTarget = $derived(selectedDownloadAsset(release, selectedAsset, edition));
  let cached = $derived(selectedCachedUpdate(config, release, selectedAsset, exe, edition));
  let signedCached = $derived(signedCachedUpdate(cached, detected));
  let signatureCached = $derived(signedCached ?? portableSignedCachedUpdate(cached, detected));
  let cacheBusy = $state(false);
  let cacheViewAlive = true;
  onDestroy(() => { cacheViewAlive = false; });
  let cacheResult = $state<{key:string; text:string} | null>(null);
  let readyResult = $state<{key:string; text:string; invalid:boolean} | null>(null);
  let readyKey = $derived(readyDownloadIdentity($updateDownloadState));
  const sameFile = $derived(Boolean(readyKey && selectedTarget && release &&
    $updateDownloadState.request?.tag === release.tag &&
    $updateDownloadState.request?.repository === OFFICIAL_REPO &&
    $updateDownloadState.request?.channel === config.updatesChannel &&
    $updateDownloadState.request?.exe === exe &&
    $updateDownloadState.request?.assetName === selectedTarget.name &&
    $updateDownloadState.request?.digest.toLowerCase() === selectedTarget.digest &&
    $updateDownloadState.request?.size === selectedTarget.size));
  async function verifyAndRevealReady() {
    if (!cacheViewAlive || !readyKey || cacheBusy || downloading || confirmingDownload || qualificationBusy) return;
    const request = $updateDownloadState;
    const key = readyKey;
    cacheBusy = true; readyResult = null;
    const current = () => cacheViewAlive ? $updateDownloadState : null;
    try {
      const outcome = await inspectReadyDownload(request, current, api.githubDownloadMatches, revealItemInDir);
      if (cacheViewAlive && readyDownloadIdentity(current()) === key && outcome !== "stale") {
        readyResult = {key, invalid: outcome === "invalid", text: outcome === "shown"
          ? tr(config.langue,"Fichier contrôlé : SHA-256 conforme à GitHub. Aucune installation effectuée.","File checked: SHA-256 matches GitHub. Nothing installed.")
          : tr(config.langue,"Fichier absent, déplacé ou modifié. Relance la recherche pour le télécharger à nouveau.","File missing, moved or modified. Check for updates to download it again.")};
      }
    } catch (e) {
      if (cacheViewAlive && readyDownloadIdentity(current()) === key) readyResult = {key, invalid:true, text:tr(config.langue,"Contrôle impossible. Réessaie.","Could not check the file. Try again.")};
    } finally { cacheBusy = false; }
  }
  async function verifyAndRevealCached() {
    if (!cached || cacheBusy || downloading || installing || confirmingInstall || confirmingDownload || checkingSignature || checkingHandoff) return;
    const request = cached;
    const key = cacheIdentity(request);
    cacheBusy = true; cacheResult = null;
    try {
      const outcome = await inspectCachedUpdate(request, () => cacheViewAlive ? cached : null, api.githubDownloadMatches, revealItemInDir);
      if (cacheViewAlive && outcome !== "stale") cacheResult = {key, text: outcome === "shown" ? tr(config.langue,"Fichier contrôlé : SHA-256 conforme à GitHub. Explorateur ouvert ; aucune installation exécutée.","File checked: SHA-256 matches GitHub. Explorer opened; nothing installed.") : tr(config.langue,"Fichier absent, déplacé ou modifié. Télécharge à nouveau le livrable.","File missing, moved or modified. Download the asset again.")};
    } catch (e) { if (cacheViewAlive) cacheResult = {key, text: String(e)}; }
    finally { cacheBusy = false; }
  }
  // Une nouvelle notification peut arriver pendant que les Options sont déjà ouvertes.
  // Ne PAS réinjecter une ancienne release quand l'utilisateur change de canal.
  let lastImportedTag = untrack(() => discoveredUpdate?.tag ?? "");
  $effect(() => {
    const incoming = discoveredUpdate;
    if (incoming && incoming.tag !== lastImportedTag) {
      lastImportedTag = incoming.tag;
      if (loading) return;
      lookupError = ""; status = ""; feedback = "info";
      release = incoming;
      selectedAsset = assetPourEdition(incoming.assets, edition);
    }
  });

  function choisirCanal(channel: AppConfig["updatesChannel"]) {
    // Clicking the already selected channel must not discard a valid release.
    if (channel === config.updatesChannel || cacheBusy || loading || downloading || confirmingDownload || installing || confirmingInstall || checkingSignature || checkingHandoff) return;
    release = null; selectedAsset = ""; status = "";
    onConfigChange({ ...config, updatesChannel: channel, updatesAutoDownload: false });
  }
  async function verifier() {
    if (cacheBusy || loading || downloading || confirmingDownload || qualificationBusy) return;
    const repo = OFFICIAL_REPO;
    const requestedChannel = config.updatesChannel;
    if (!repo) { status = tr(config.langue, "Renseigne d'abord le dépôt GitHub officiel.", "Enter the official GitHub repository first."); return; }
    loading = true; checkedChannel = requestedChannel; lookupError = ""; feedback = "info";
    status = "";
    release = null;
    selectedAsset = "";
    try {
      const found = await api.githubReleaseCheck(repo, requestedChannel, APP_VERSION);
      if (config.updatesChannel !== requestedChannel) return;
      if (!cacheViewAlive) return;
      if (found) {
        release = found; feedback = "available";
        selectedAsset = assetPourEdition(found.assets, edition);
        status = tr(config.langue, `Nouvelle version ${found.version} détectée.`, `New version ${found.version} available.`);
      } else {
        feedback = "current";
        status = tr(config.langue, "Tu es à jour sur ce canal.", "You’re up to date on this channel.");
      }
    } catch (e) {
      if (cacheViewAlive && config.updatesChannel === requestedChannel) {
        feedback = "error";
        lookupError = String(e) || "GitHub";
        status = tr(config.langue,"Vérification impossible. Vérifie ta connexion puis réessaie.","Could not check for updates. Check your connection and try again.");
      }
    } finally { loading = false; }
  }
  async function telecharger() {
    if (!cacheViewAlive || !runtimeReady || cacheBusy || !release || !selectedTarget || downloading || loading || confirmingDownload || qualificationBusy) return;
    const requestedRelease = { tag: release.tag };
    const requestedAsset = selectedAsset;
    const requestedEdition = edition;
    const requestedChannel = config.updatesChannel;
    const requestedExe = exe;
    const target = selectedTarget;
    confirmingDownload = true;
    let oui = false;
    try {
      oui = await confirmer(tr(config.langue,
        `Télécharger ${requestedAsset} depuis ${OFFICIAL_REPO} ? Le fichier sera vérifié et enregistré dans Téléchargements, sans installation automatique.`,
        `Download ${requestedAsset} from ${OFFICIAL_REPO}? The file will be verified and saved in Downloads, without automatic installation.`));
    } finally { confirmingDownload = false; }
    // Never use consent for a different asset/release after asynchronous confirmation.
    if (!oui || !cacheViewAlive || !runtimeReady || cacheBusy || loading || release?.tag !== requestedRelease.tag || selectedAsset !== requestedAsset || edition !== requestedEdition || config.updatesChannel !== requestedChannel || exe !== requestedExe || selectedTarget?.digest !== target.digest || selectedTarget?.size !== target.size || downloading || qualificationBusy) return;
    status = ""; feedback = "info"; lookupError = "";
    try {
      await api.githubReleaseDownload({repository: OFFICIAL_REPO, tag: requestedRelease.tag, assetName: requestedAsset, digest: target.digest, size: target.size, channel: requestedChannel, exe: requestedExe});
    } catch (e) {
      status = `${tr(config.langue, "Échec du téléchargement", "Download failed")} : ${String(e)}`;
    }
  }
</script>

<div class="gd-updater">
  <div class="carte-reglage updater-hero" aria-busy={loading}>
    <div class="updater-heading"><span class="update-emblem gd-emblem" aria-hidden="true"><RefreshCw size={21}/></span><div>
      <strong>{tr(config.langue, "Mises à jour GameDraw", "GameDraw updates")}</strong>
      <span class="channel-chip">{config.updatesChannel === "beta" ? tr(config.langue,"Bêta","Beta") : "Stable"}</span>
      <p class="aide">{tr(config.langue, `Version actuelle : ${APP_VERSION}`, `Current version: ${APP_VERSION}`)}</p>
    </div></div>
    <button type="button" class="btn-sgdb-action updater-check gd-glossy-primary" onclick={verifier} disabled={cacheBusy || loading || downloading || confirmingDownload || qualificationBusy}>
      <RefreshCw size={16} class={loading ? "updater-spin" : ""}/>{loading ? tr(config.langue, "Recherche…", "Checking…") : checkFailed ? tr(config.langue,"Réessayer","Retry") : tr(config.langue, "Rechercher une mise à jour", "Check for updates")}
    </button>
    {#if status}
      <div class="updater-status check-result" data-result={feedback} role="status">
        {#if checkFailed}<AlertTriangle size={17}/>{:else if feedback === "current" || feedback === "available"}<CheckCircle2 size={17}/>{/if}
        <span>{status}</span>
      </div>
      {#if checkFailed}<details class="updater-disclosure"><summary>{tr(config.langue,"Détail de l’erreur","Error details")}</summary><p class="aide lookup-error">{lookupError}</p></details>{/if}
    {/if}
    {#if automatic && config.updatesAutoCheck}<p class="aide">{tr(config.langue,"Téléchargement automatique activé (sans installation).","Automatic download enabled (no installation).")}</p>{/if}
    <div class="ligne-toggle">
      <span>{tr(config.langue, "Vérifier automatiquement au démarrage", "Automatically check on startup")}</span>
      <button type="button" class="toggle gd-switch" role="switch" aria-checked={config.updatesAutoCheck} class:actif={config.updatesAutoCheck} aria-label={tr(config.langue, "Vérification automatique", "Automatic checking")} onclick={() => onConfigChange({ ...config, updatesAutoCheck: !config.updatesAutoCheck, updatesConsentAnswered: true })}>
        <span class="pastille"></span>
      </button>
    </div>
  </div>

  {#if $updateDownloadState.phase !== "idle"}
    <div class="carte-reglage transfer-card" class:transfer-ready={transferPhase === "ready"} class:transfer-failed={transferPhase === "error"} use:motionEntrance>
      <div class="transfer-top">
        <div class="transfer-icon gd-emblem" class:transfer-error={$updateDownloadState.phase === "error"}>
          {#if $updateDownloadState.phase === "ready"}<CheckCircle2 size={21}/>{:else if $updateDownloadState.phase === "error"}<AlertTriangle size={21}/>{:else if $updateDownloadState.phase === "verifying"}<ShieldCheck size={21}/>{:else}<Download size={21}/>{/if}
        </div>
        <div class="transfer-title"><strong>{tr(config.langue,"Téléchargement", "Download")}</strong>
          <small class="transfer-name">{$updateDownloadState.request?.assetName}</small></div>
        {#if transferPhase === "ready"}<span class="transfer-percent transfer-state">{readyResult?.key === readyKey && readyResult.invalid ? tr(config.langue,"À vérifier","Check needed") : tr(config.langue,"Vérifié au téléchargement","Verified at download")}</span>{:else if transferPhase === "error"}<span class="transfer-percent transfer-state">{tr(config.langue,"Échec","Failed")}</span>{:else}<span class="transfer-percent">{progress}% <small>{tr(config.langue,"reçus","received")}</small></span>{/if}
      </div>
      {#if transferPhase !== "idle"}
        <div class="updater-progress" role="progressbar" aria-label={tr(config.langue, "Octets téléchargés", "Downloaded bytes")} aria-valuemin="0" aria-valuemax="100" aria-valuenow={progress}>
          <span style={`transform:scaleX(${progress / 100})`}></span>
        </div>
        <p class="aide transfer-bytes">{(receivedBytes / 1024 / 1024).toFixed(1)} / {(totalBytes / 1024 / 1024).toFixed(1)} {tr(config.langue,"Mio","MiB")}</p>
      {/if}
      <details class="updater-disclosure transfer-details"><summary>{tr(config.langue,"Détails du téléchargement","Download details")}</summary>
      <div class="transfer-steps" role="group" aria-label={tr(config.langue,"Étapes du transfert","Transfer steps")}>
        {#each transferSteps as step, i}
          <span class:step-current={step === "current"} class:step-complete={step === "complete"} class:step-failed={step === "failed"} aria-current={step === "current" ? "step" : undefined}>
            <span class="transfer-step-heading">{#if step === "complete"}<CheckCircle2 size={15}/>{:else if step === "failed"}<AlertTriangle size={15}/>{:else}<span class="transfer-step-number">{i + 1}</span>{/if}{transferLabels[i]}</span>
            <small>{stepLabel(step)}</small>
          </span>
        {/each}
      </div>

      {#if transferPhase === "ready"}<p class="aide">{$updateDownloadState.path}</p>{/if}
      {#if transferPhase === "error"}<p class="aide">{$updateDownloadState.error}</p>{/if}
      </details>
      <p class="aide" role="status">{#if $updateDownloadState.phase === "connecting"}{tr(config.langue,"Connexion…","Connecting…")}{:else if $updateDownloadState.phase === "receiving"}{tr(config.langue,"Téléchargement en cours…","Downloading…")}{:else if $updateDownloadState.phase === "verifying"}{tr(config.langue,"Vérification du fichier…","Checking the file…")}{:else if $updateDownloadState.phase === "ready"}{tr(config.langue,"Fichier vérifié au téléchargement. Aucune installation effectuée.","Verified at download. Nothing installed.")}{:else}{tr(config.langue,"Le téléchargement a échoué.","The download failed.")}{/if}</p>
      {#if transferPhase === "error"}<p class="aide">{tr(config.langue,"Réessaie le téléchargement.","Try downloading again.")}</p>{/if}
      {#if $updateDownloadState.phase === "ready"}<button class="btn-sgdb-action" type="button" disabled={!readyKey || cacheBusy || confirmingDownload || qualificationBusy} onclick={verifyAndRevealReady}><FolderOpen size={15}/>{cacheBusy ? tr(config.langue,"Vérification…","Checking…") : tr(config.langue,"Vérifier et afficher le fichier", "Verify and show file")}</button>
        {#if readyResult && readyResult.key === readyKey}<p class="aide" role="status">{readyResult.text}</p>{/if}
        <p class="aide">{tr(config.langue,"Sauvegarde tes données et ferme GameDraw avant la mise à jour.","Back up your data and close GameDraw before updating.")}</p>
      {/if}
    </div>
  {/if}

  {#if release}
    <div class="carte-reglage updater-release" use:motionEntrance id="gamedraw-update-download">
      <div class="updater-heading"><CheckCircle2 size={20}/><div><strong>{release.title}</strong><p class="aide">{release.tag}{release.publishedAt ? ` · ${release.publishedAt.slice(0,10)}` : ""}</p></div></div>
      <div class="updater-version-compare" role="group" aria-label={tr(config.langue, "Comparaison des versions", "Version comparison")}>
        <span>v{APP_VERSION}</span><span aria-hidden="true">→</span><strong>v{release.version}</strong>
        <span class="updater-channel">{config.updatesChannel === "beta" ? tr(config.langue,"Bêta","Beta") : "Stable"}</span>
      </div>
      {#if eligibleAssets.length}
        {#if eligibleAssets.length > 1 || !selectedTarget}
        <p class="eyebrow">{tr(config.langue, "Fichier à télécharger", "File to download")}</p>
        <select class="gd-native-select" aria-label={tr(config.langue, "Choix installateur", "Choose installer")} bind:value={selectedAsset} disabled={!runtimeReady || downloading || confirmingDownload}>
          <option value="">{tr(config.langue,"Sélectionner un fichier", "Select a file")}</option>
          {#each eligibleAssets as asset}<option value={asset.name}>{asset.name} ({Math.round(asset.size/1024/1024)} Mo) · {editionAsset(asset.name)}{asset.digest ? "" : " · SHA-256 ?"}</option>{/each}
        </select>
        {:else}
          <p class="aide">{editionOptions.find(option => option.value === editionAsset(selectedAsset))?.label ?? selectedAsset} · {(selectedTarget.size / 1048576).toLocaleString(config.langue, {maximumFractionDigits:1})} {tr(config.langue,"Mio","MiB")}</p>
        {/if}
        {#if cached && !sameFile}
          <div class="cached-update" use:motionEntrance>
            <strong><ShieldCheck size={16}/> {tr(config.langue,"Fichier déjà téléchargé","Previously downloaded file")}</strong>
            <p class="aide">{tr(config.langue,"Le fichier sera vérifié avant d’être affiché.","The file will be checked before being shown.")}</p>
            <button type="button" class="btn-sgdb-action" disabled={cacheBusy || downloading || confirmingDownload || installing || confirmingInstall || checkingSignature || checkingHandoff} onclick={verifyAndRevealCached}><FolderOpen size={15}/>{cacheBusy ? tr(config.langue,"Vérification du fichier…","Checking file…") : tr(config.langue,"Vérifier et afficher dans Windows","Verify and show in Windows")}</button>
            {#if cacheResult && cacheResult.key === cacheIdentity(cached)}<p class="aide" role="status">{cacheResult.text}</p>{/if}
            {#if edition === "portable"}<p class="aide">{tr(config.langue,"Portable : sauvegarde tes données, quitte GameDraw puis conserve l’ancien EXE avant de le remplacer par le nouveau. Ne désinstalle rien.","Portable: back up your data, exit GameDraw, then keep the previous EXE before replacing it with the new one. Do not uninstall anything.")}</p>
            {:else}<p class="aide">{tr(config.langue,"Édition installée : sauvegarde tes données, quitte GameDraw et utilise l’installateur correspondant à ton édition. Ne supprime pas AppData.","Installed edition: back up your data, exit GameDraw and use the installer matching your edition. Do not delete AppData.")}</p>{/if}
          </div>
        {/if}
        <button class="btn-sgdb-action updater-check" class:gd-glossy-primary={!sameFile && !cached} type="button" onclick={telecharger} disabled={!runtimeReady || downloading || loading || confirmingDownload || cacheBusy || qualificationBusy || !selectedTarget}>
          <Download size={16}/>{downloading ? tr(config.langue, "Téléchargement…", "Downloading…") : (sameFile || cached) ? tr(config.langue,"Télécharger à nouveau","Download again") : tr(config.langue, "Télécharger dans Windows", "Download to Windows")}
        </button>
        {#if selectedAsset && !selectedTarget}<p class="aide">{tr(config.langue,"Ce fichier ne peut pas être vérifié. Le téléchargement est bloqué.","This file cannot be verified. Download is blocked.")}</p>{/if}

      {:else}
        <p class="aide"><AlertTriangle size={15}/>{tr(config.langue, "Aucun fichier compatible. Vérifie ton édition dans les options avancées ou consulte GitHub.", "No compatible file. Check your edition in advanced options or visit GitHub.")}</p>
      {/if}
      <details class="updater-disclosure release-details"><summary>{tr(config.langue,"Nouveautés et lien GitHub","What’s new and GitHub link")}</summary>
      {#if release.notes}<div class="updater-notes">{release.notes}</div>{/if}
      <button type="button" class="btn-sgdb-action" onclick={() => { void openUrl(release!.htmlUrl); }}><ExternalLink size={15}/>{tr(config.langue, "Voir sur GitHub", "View on GitHub")}</button>
      </details>
    </div>
  {/if}
  {#if config.updatesLastDownloadedPath && config.updatesLastDownloadedExe === exe && exe && transferPhase !== "ready" && !cached}
    <div class="carte-reglage updater-last">
      <strong>{tr(config.langue,"Dernier téléchargement","Last download")}</strong>
      <p class="aide">{tr(config.langue,"Ancien téléchargement non revérifié. Recherche la version correspondante avant de l’afficher.","Previous download not rechecked. Check for the matching release before revealing it.")}</p>
      <button type="button" class="btn-sgdb-action" disabled={cacheBusy || loading || downloading || confirmingDownload || qualificationBusy} onclick={verifier}><RefreshCw size={15}/>{tr(config.langue,"Rechercher les mises à jour", "Check for updates")}</button>
    </div>
  {/if}
  <details class="carte-reglage updater-advanced updater-disclosure">
    <summary>{tr(config.langue,"Options avancées","Advanced options")}</summary>
    <div class="updater-detail-body">
    <p class="eyebrow">{tr(config.langue, "Canal de diffusion", "Release channel")}</p>
    <div class="updater-inline">
      <button class="btn-sgdb-action" aria-pressed={config.updatesChannel === "stable"} disabled={cacheBusy || loading || downloading || confirmingDownload || installing || confirmingInstall || checkingSignature || checkingHandoff} class:updater-active={config.updatesChannel === "stable"} onclick={() => choisirCanal("stable")}>Stable</button>
      <button class="btn-sgdb-action" aria-pressed={config.updatesChannel === "beta"} disabled={cacheBusy || loading || downloading || confirmingDownload || installing || confirmingInstall || checkingSignature || checkingHandoff} class:updater-active={config.updatesChannel === "beta"} onclick={() => choisirCanal("beta")}><GitBranch size={14}/> {tr(config.langue,"Bêta","Beta")}</button>
    </div>
    <p class="aide">{tr(config.langue, "Stable exclut les préversions ; Bêta inclut les préversions GitHub. Changer de canal révoque l’accord de téléchargement automatique. Le téléchargement exige ton accord.", "Stable excludes prereleases; Beta also includes GitHub prereleases. Changing channels revokes automatic download consent. Downloads require your approval.")}</p>
    <p class="eyebrow">{tr(config.langue,"Édition de cet exécutable", "Edition of this executable")}</p>
    <div class="updater-inline edition-choices" role="group" aria-label={tr(config.langue,"Édition Windows", "Windows edition")}>
      {#each editionOptions as option}
        <button type="button" class="btn-sgdb-action" class:updater-active={edition === option.value} aria-pressed={edition === option.value} disabled={!runtimeReady || !exe || nativeLocked || detected === "development" || loading || downloading || confirmingDownload} onclick={() => choisirEdition(option.value)}>{option.value === "unknown" ? tr(config.langue,"Choix manuel", "Manual choice") : option.label}</button>
      {/each}
    </div>
    {#if runtimeReady && nativeLocked}<p class="aide"><ShieldCheck size={14}/>{tr(config.langue, `Édition détectée : ${edition.toUpperCase()}. Le changement vers un autre installateur est bloqué.`, `Detected edition: ${edition.toUpperCase()}. Switching to another installer is blocked.`)}</p>{/if}
    {#if runtimeReady && detected === "development"}<p class="aide">{tr(config.langue,"Mode Dev ou détection indisponible : téléchargement manuel uniquement.","Dev mode or unavailable detection: manual download only.")}</p>{/if}
    <p class="aide">{tr(config.langue,"Le type natif MSI/NSIS est prioritaire. Pour un EXE non identifié, sélectionne l’édition manuellement. L’accord de téléchargement automatique est lié au chemin de l’EXE et au type d’édition.","Native MSI/NSIS detection takes priority. For an unidentified EXE, select the edition manually. Automatic download consent is tied to the EXE path and edition.")}</p>
    <div class="ligne-toggle">
      <span>{tr(config.langue, "Télécharger automatiquement les nouvelles versions (sans installation)", "Download new releases automatically (no installation)")}</span>
      <button type="button" class="toggle gd-switch" role="switch" aria-checked={automatic} class:actif={automatic} aria-label={tr(config.langue,"Téléchargement automatique","Automatic download")} disabled={!runtimeReady || !exe || edition === "unknown" || (!automatic && downloading) || confirmingDownload}
        onclick={() => onConfigChange({ ...config, updatesAutoDownload: !automatic, updatesEdition: edition, updatesEditionExe: exe })}>
        <span class="pastille"></span>
      </button>
    </div>
    <p class="aide">{tr(config.langue,
      "Désactivé par défaut. L’accord est lié à cet EXE ; la vérification au démarrage doit aussi être activée pour déclencher un téléchargement automatique. Ne lance jamais le fichier. Désactiver l’accord empêche les futurs transferts, sans annuler un transfert déjà lancé.",
      "Off by default. Consent applies to this EXE; startup checking must also be enabled to trigger automatic downloads. Never executes the file. Revoking approval prevents future transfers without cancelling one already started.")}</p>
    </div>
  </details>
  <details class="carte-reglage updater-technical updater-disclosure">
    <summary>{tr(config.langue,"Informations techniques et diagnostic","Technical information and diagnostics")}</summary>
    <div class="updater-detail-body">
      <p class="aide">{APP_BUILD} · {OFFICIAL_REPO}</p>
    {#if config.updatesLastDownloadedPath && config.updatesLastDownloadedExe === exe && exe}
      <p class="aide">{config.updatesLastDownloadedPath}</p>
      {#if signedAvailable && signatureCached}
        <button type="button" class="btn-sgdb-action" disabled={cacheBusy || checkingSignature || downloading} onclick={verifierSignature}><ShieldCheck size={15}/>{checkingSignature ? tr(config.langue,"Vérification…","Verifying…") : tr(config.langue,"Vérifier la signature éditeur","Verify publisher signature")}</button>
        {#if signatureStatus && signatureKey === cacheIdentity(signatureCached)}<p class="aide" role="status">{signatureStatus}</p>{/if}
        {#if SIGNED_INSTALL_QUALIFICATION && signedCached}
          <button type="button" class="btn-sgdb-action" disabled={cacheBusy || installing || confirmingInstall || downloading || checkingSignature || checkingHandoff} onclick={installQualification}><ShieldCheck size={15}/>{installing ? tr(config.langue,"Installation en préparation…","Preparing installation…") : tr(config.langue,"Installer (qualification Windows)","Install (Windows qualification)")}</button>
        {/if}
        {#if signatureCached.edition === "portable"}
          {#if SIGNED_INSTALL_QUALIFICATION}
            <button type="button" class="btn-sgdb-action" disabled={cacheBusy || checkingSignature || downloading || installing || confirmingInstall || checkingHandoff || confirmingDownload} onclick={preparePortableSibling}><ShieldCheck size={15}/>{preparingSibling ? tr(config.langue,"Préparation du nouveau portable…","Preparing new portable…") : tr(config.langue,"Préparer la nouvelle version à côté (qualification)","Prepare new version beside old (qualification)")}</button>
            {#if siblingResult && siblingResult.key === cacheIdentity(signatureCached)}
              <p class="aide" role="status">{siblingResult.reused ? tr(config.langue,"Fichier existant signé et vérifié.","Existing signed file verified.") : tr(config.langue,"Nouveau portable signé préparé.","New signed portable prepared.")} {tr(config.langue,"Sauvegarde tes données, ouvre le dossier du nouvel EXE puis utilise la fermeture de transition ci-dessous. Le helper lance le nouvel EXE après la sortie complète. Conserve l’ancien.","Back up your data, open the new EXE folder, then use the transition exit below. The helper launches the new EXE after full exit. Keep the old one.")}</p>
              <p class="aide">{siblingResult.path}</p>
              <button type="button" class="btn-sgdb-action" onclick={() => siblingResult && montrerFichier(siblingResult.path)}><FolderOpen size={15}/>{tr(config.langue,"Afficher le nouveau portable","Show new portable")}</button>
              <button type="button" class="btn-sgdb-action" disabled={cacheBusy || downloading || installing || checkingSignature || checkingHandoff || confirmingInstall || confirmingDownload} onclick={closeForPortableHandoff}><ShieldCheck size={15}/>{closingSibling ? tr(config.langue,"Contrôle et relance…","Verifying and restarting…") : tr(config.langue,"Vérifier et relancer","Verify and restart")}</button>
            {/if}
            {#if siblingError && siblingError.key === cacheIdentity(signatureCached)}<p class="aide" role="status">{siblingError.text}</p>{/if}
          {/if}
          <button type="button" class="btn-sgdb-action" disabled={cacheBusy || checkingSignature || downloading || installing || checkingHandoff || confirmingDownload} onclick={preparePortableQa}><FolderOpen size={15}/>{preparingQa ? tr(config.langue,"Préparation des copies…","Preparing copies…") : tr(config.langue,"Préparer les copies de qualification portable","Prepare portable qualification copies")}</button>
          {#if qaStage && qaStage.key === cacheIdentity(signatureCached)}
            <p class="aide" role="status">{tr(config.langue,"Copies et plan prêts. Identifiant QA :","Copies and plan ready. QA ID:")} <strong>{qaStage.id}</strong></p>
            <p class="aide">{qaStage.directory}</p>
            <button type="button" class="btn-sgdb-action" onclick={() => qaStage && montrerFichier(qaStage.planPath)}><FolderOpen size={15}/>{tr(config.langue,"Afficher le plan QA","Show QA plan")}</button>
          {/if}
          {#if qaStatus && qaStatus.key === cacheIdentity(signatureCached)}<p class="aide" role="status">{qaStatus.text}</p>{/if}
          <p class="aide">{tr(config.langue,"Copies QA uniquement : aucun lancement depuis cette recette.","QA copies only: this recipe does not launch a payload.")}</p>
        {/if}
      {:else if signedAvailable}<p class="aide">{tr(config.langue,"Recherche et sélectionne d’abord la release stable correspondant au fichier téléchargé pour vérifier sa signature.","Find and select the stable release matching the downloaded file before verifying its signature.")}</p>
      {/if}
    {/if}
    <div class="ligne-toggle">
      <span>{tr(config.langue,"Installation automatique signée — non disponible", "Signed automatic installation — unavailable")}</span>
      <button type="button" class="toggle gd-switch" role="switch" aria-checked={false} aria-label={tr(config.langue,"Installation automatique non disponible","Automatic installation unavailable")} disabled><span class="pastille"></span></button>
    </div>
    <p class="aide">{tr(config.langue,"Installation automatique désactivée dans cette transition. Réservation de fermeture testable ; installation manuelle uniquement dans une copie de qualification signée.","Automatic installation disabled in this transition. Handoff rehearsal is available; manual install only in a signed qualification copy.")}</p>
    <button type="button" class="btn-sgdb-action" disabled={checkingWrites} onclick={verifierDonnees}><ShieldCheck size={15}/>{checkingWrites ? tr(config.langue,"Contrôle des écritures…","Checking writes…") : tr(config.langue,"Contrôler les sauvegardes en cours","Check pending saves")}</button>
    {#if persistenceMessage}<p class="aide" role="status">{persistenceMessage}</p>{/if}
    <button type="button" class="btn-sgdb-action" disabled={cacheBusy || checkingHandoff || installing || downloading} onclick={rehearsingHandoff}><ShieldCheck size={15}/>{checkingHandoff ? tr(config.langue,"Réservation…","Reserving…") : tr(config.langue,"Tester la préparation de fermeture","Test update handoff")}</button>
    {#if handoffStatus}<p class="aide" role="status">{handoffStatus}</p>{/if}
    {#if observationBusy}<p class="aide" role="status">{tr(config.langue,"Contrôle du dernier transfert…","Checking last handoff…")}</p>{/if}
    {#if observation}
      <div class="updater-status update-observation" role="status">
        <strong>{tr(config.langue,"Dernier transfert signé demandé","Last signed handoff requested")}</strong>
        <span>{observation.receipt.sourceVersion} → {observation.receipt.targetVersion} · {observation.receipt.edition.toUpperCase()}</span>
        <span>{observationLabel(observation.status)}</span>
        <span>{tr(config.langue,"Version active","Running version")} : {observation.currentVersion}</span>
      </div>
    {/if}
    {#if observationError}<p class="aide" role="status">{tr(config.langue,"Journal de mise à jour indisponible","Update journal unavailable")} : {observationError}</p>{/if}
    {#if observation || observationError}<button type="button" class="btn-sgdb-action" disabled={observationBusy || cacheBusy || installing} onclick={refreshObservation}><ShieldCheck size={15}/>{tr(config.langue,"Revérifier le dernier transfert","Recheck last handoff")}</button>{/if}
    <button type="button" class="btn-sgdb-action updater-preview" onclick={() => (previewNotification = true)}>
      <CheckCircle2 size={16}/>{tr(config.langue, "Tester la notification animée", "Preview animated update notification")}
    </button>
    <p class="aide">{tr(config.langue,"Aperçu local, sans requête GitHub ni installation.","Local preview; no GitHub request or installation.")}</p>
  <div class="carte-reglage updater-security">
    <p class="eyebrow"><ShieldCheck size={16}/> {tr(config.langue,"Sécurité de l'installation", "Installation security")}</p>
    <p class="aide">{tr(config.langue,
      "Téléchargement avec vérification SHA-256 GitHub, pour les éditions portable, NSIS et MSI. L’installation automatique signée et le remplacement atomique du portable restent à valider séparément. SHA-256 ne remplace pas une signature éditeur.",
      "GitHub SHA-256 verified downloads for portable, NSIS and MSI. Signed auto-install and atomic portable replacement require separate validation. SHA-256 is not a publisher signature.")}</p>
  </div>
    </div>
  </details>
</div>

{#if previewNotification}
  <UpdateNotification
    release={demoRelease}
    currentVersion={APP_VERSION}
    langue={config.langue}
    preview={true}
    onDetails={() => (previewNotification = false)}
    onDismiss={() => (previewNotification = false)}
  />
{/if}

<style>
  .cached-update { display:grid; gap:9px; min-width:0; border:1px solid var(--border); border-radius:12px; padding:12px; background:var(--card); overflow-wrap:anywhere; }
  .cached-update strong { display:flex; align-items:center; gap:7px; }
  .gd-updater { display: grid; grid-template-columns:minmax(0,1fr); gap: 16px; min-width: 0; }
  .carte-reglage { display:flex; flex-direction:column; gap:12px; padding:clamp(16px,2vw,22px); min-width:0; border-radius:16px; border:1px solid color-mix(in srgb,var(--border) 80%,transparent); background:linear-gradient(145deg, color-mix(in srgb,var(--card) 88%,var(--darkbg)), color-mix(in srgb,var(--card) 65%,var(--darkbg))); box-shadow:0 10px 34px rgba(0,0,0,.17); }
  .carte-reglage:hover { border-color:color-mix(in srgb,var(--accent) 25%,var(--border)); }
  .carte-reglage .aide { color:var(--muted); line-height:1.6; font-size:.8rem; margin:0; min-width:0; overflow-wrap:anywhere; }
  .carte-reglage .eyebrow { color:var(--muted); font-weight:800; letter-spacing:.11em; text-transform:uppercase; font-size:.68rem; margin:0; }
  .gd-updater select { min-width:0; width:100%; max-width:100%; min-height:38px; border:1px solid var(--border); background:var(--input); color:var(--text); border-radius:10px; padding:9px 12px; font:inherit; }
  .gd-updater button:focus-visible { outline:2px solid var(--accent); outline-offset:2px; }
  .btn-sgdb-action { display:inline-flex; align-items:center; justify-content:center; gap:8px; width:max-content; max-width:100%; min-width:0; overflow-wrap:anywhere; min-height:36px; padding:9px 13px; border-radius:10px; border:1px solid var(--border); color:var(--text); background:color-mix(in srgb,var(--input) 86%,transparent); font:600 .84rem var(--font-display); cursor:pointer; transition:transform .18s ease,border-color .18s ease,background-color .18s ease,box-shadow .18s ease; }
  @media (hover:hover) and (pointer:fine) { .btn-sgdb-action:hover:not(:disabled) { border-color:var(--studio-outline,var(--accent)); box-shadow:0 3px 8px var(--studio-shadow,transparent); } }
  .btn-sgdb-action:disabled { opacity:1; cursor:not-allowed; border-style:dashed; color:var(--studio-muted,var(--muted)); background:var(--input); }
  .updater-check { color:var(--on-accent); background:var(--gd-glossy-background,var(--accent)); border-color:var(--accent); font-weight:800; }
  .updater-check.gd-glossy-primary { transition:transform 160ms var(--ui-ease); }
  .updater-check.gd-glossy-primary:hover:not(:disabled) { background:var(--gd-glossy-background,var(--accent)); }
  .ligne-toggle { display:flex; gap:15px; justify-content:space-between; align-items:center; flex-wrap:wrap; font-size:.87rem; font-weight:600; }
  .updater-security { border-color:color-mix(in srgb,var(--warning) 40%,var(--border)); }
  @media(max-width:540px){ .updater-inline { align-items:stretch; } .btn-sgdb-action { width:auto; } }
  .updater-hero { background: linear-gradient(135deg, color-mix(in srgb, var(--accent) 12%, transparent), transparent 75%); }
  .updater-heading { display:flex; gap:12px; align-items:center; min-width:0; }
  .updater-heading > div { min-width:0; overflow-wrap:anywhere; }
  .updater-heading :global(svg) { flex:none; }
  .updater-heading strong { font-family: var(--font-display); font-size:1.15rem; }
  .updater-heading p { margin:4px 0 0; }
  .updater-inline { display:flex; flex-wrap:wrap; gap:10px; align-items:center; }
  .updater-active { border-color:var(--studio-outline,var(--accent)) !important; color:var(--studio-ink,var(--accent)) !important; }
  .updater-check { margin-top:12px; }
  .updater-preview { margin-top:9px; }
  .updater-notes { white-space:pre-wrap; max-height:210px; overflow-y:auto; font-size:.84rem; color:var(--muted); margin:10px 0; overflow-wrap:anywhere; }
  .update-observation { display: grid; gap: 5px; }
  .updater-status { margin:10px 0 0; padding:10px; border-radius:8px; color:var(--text); background:color-mix(in srgb,var(--accent) 10%, transparent); font-size:.85rem; overflow-wrap:anywhere; }
  .updater-security .eyebrow { display:flex; align-items:center; gap:8px; }
  .updater-version-compare { display:flex; flex-wrap:wrap; align-items:center; gap:9px; margin:12px 0; }
  .updater-version-compare span:first-child { min-width:0; overflow-wrap:anywhere; padding:5px 10px; border-radius:8px; background:var(--card); color:var(--muted); }
  .updater-version-compare strong { padding:5px 10px; border-radius:8px; background:color-mix(in srgb, var(--accent) 18%, transparent); color:var(--studio-ink,var(--accent)); overflow-wrap:anywhere; min-width:0; }
  .updater-channel { margin-left:auto; font-size:.75rem; color:var(--muted); }
  .transfer-card { background:linear-gradient(145deg,color-mix(in srgb,var(--accent) 10%,var(--card)),var(--card)); overflow-wrap:anywhere; }
  .transfer-top { display:flex; gap:12px; align-items:center; min-width:0; }
  .transfer-icon { display:grid; place-items:center; width:42px; height:42px; flex:none; border-radius:12px; color:var(--accent); background:color-mix(in srgb,var(--accent) 13%,var(--card)); border:1px solid color-mix(in srgb,var(--accent) 35%,var(--border)); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 12%,transparent); }
  .transfer-icon.transfer-error { color:var(--warning); }
  .transfer-title { flex:1; min-width:0; }
  .transfer-title strong { font-family:var(--font-display); }
  .transfer-percent { font:800 1.3rem var(--font-display); font-variant-numeric:tabular-nums; color:var(--text); flex:none; }
  .transfer-bytes { font-variant-numeric:tabular-nums; text-align:right; }
  .transfer-steps { display:flex; flex-wrap:wrap; gap:6px; }
  .transfer-steps > span { color:var(--muted); border:1px solid var(--border); border-radius:8px; padding:6px 9px; font-size:.75rem; }
  .transfer-steps .step-current { color:var(--text); border-color:var(--accent); background:color-mix(in srgb,var(--accent) 11%,var(--card)); }
  .updater-progress { width:100%; height:10px; overflow:hidden; border-radius:999px; border:1px solid var(--studio-outline,var(--muted)); background:var(--input); margin:10px 0 5px; }
  .updater-progress > span { display:block; height:100%; background:var(--studio-ink,var(--accent)); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 15%,transparent); border-radius:999px; width:100%; transform-origin:left center; transition:transform 180ms var(--ui-ease); }
  @media(prefers-reduced-motion:reduce) { .updater-progress > span { transition:none; } .updater-check :global(.updater-spin) { animation:none !important; } }
  .update-emblem { width:48px; height:48px; display:grid; place-items:center; position:relative; flex:none; color:var(--studio-ink,var(--accent)); border-radius:14px; border:1px solid var(--border); background:linear-gradient(145deg,color-mix(in srgb,var(--accent) 15%,var(--card)),var(--card)); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 13%,transparent); }
  .transfer-steps .step-complete { border-color:var(--border); color:var(--text); box-shadow:inset 0 -2px var(--accent); }
  .transfer-steps .step-current { font-weight:700; }
  @media(forced-colors:active) { .update-emblem,.transfer-steps > span { border-color:CanvasText; } .transfer-steps .step-current { outline:2px solid Highlight; } .transfer-steps .step-complete { text-decoration:underline; } .updater-progress { forced-color-adjust:none; background:Canvas; border-color:CanvasText; } .updater-progress > span { background:Highlight; transition:none; box-shadow:none; } .updater-check :global(.updater-spin) { animation:none !important; } }
  .updater-check :global(.updater-spin) { animation: spin-up 1.5s linear infinite; }
  @keyframes spin-up {to{transform:rotate(360deg)}}

  /* T8M: shared satin roles, transfer milestones remain driven by real state. */
  .carte-reglage,.updater-hero,.transfer-card { background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); border-color:var(--border); color:var(--studio-text,var(--text)); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 10%,transparent),0 4px 12px var(--studio-shadow,transparent); }
  .carte-reglage .aide,.carte-reglage .eyebrow,.updater-notes,.updater-channel { color:var(--studio-muted,var(--muted)); }
  .updater-security { border-color:var(--studio-outline,var(--border)); }
  .cached-update,.updater-status,.updater-notes { background:var(--input); color:var(--studio-text,var(--text)); border:1px solid var(--border); border-radius:10px; padding:12px; box-shadow:inset 0 2px 4px var(--studio-shadow,transparent); }
  .gd-updater select { color:var(--studio-text,var(--text)); box-shadow:inset 0 2px 4px var(--studio-shadow,transparent); }
  .gd-updater button:focus-visible,.gd-updater select:focus-visible { outline:2px solid var(--studio-outline,var(--accent)); outline-offset:2px; }
  .btn-sgdb-action:not(.gd-glossy-primary):not(:disabled) { background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); color:var(--studio-text,var(--text)); }
  .updater-active { box-shadow:inset 0 -3px var(--studio-outline,var(--accent)); }
  .updater-version-compare span:first-child,.updater-version-compare strong { background:var(--input); border:1px solid var(--border); color:var(--studio-muted,var(--muted)); }
  .updater-version-compare strong { background:var(--card); border-color:var(--studio-outline,var(--border)); color:var(--studio-ink,var(--accent)); }
  .transfer-icon,.update-emblem { color:var(--studio-ink,var(--text)); background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); border-color:var(--studio-outline,var(--border)); }
  .transfer-icon.transfer-error { color:var(--studio-danger-ink,var(--text)); }
  .transfer-steps { display:grid; grid-template-columns:repeat(3,minmax(0,1fr)); }
  .transfer-steps > span { background:var(--input); color:var(--studio-muted,var(--muted)); overflow-wrap:anywhere; min-width:0; }
  .transfer-steps .step-current { background:var(--card); color:var(--studio-text,var(--text)); border:2px solid var(--studio-outline,var(--accent)); padding:5px 8px; }
  .transfer-steps .step-complete { color:var(--studio-text,var(--text)); box-shadow:inset 0 -2px var(--studio-outline,var(--accent)); }
  .updater-progress { height:12px; box-shadow:inset 0 2px 4px var(--studio-shadow,transparent); }
  .updater-progress > span { background:linear-gradient(180deg,var(--studio-ink,var(--accent)),var(--studio-outline,var(--accent))); }
  @media (max-width:480px) { .transfer-steps { grid-template-columns:minmax(0,1fr); } .transfer-top { flex-wrap:wrap; } }
  @media (prefers-reduced-motion:reduce),(forced-colors:active) { .gd-updater .btn-sgdb-action { transition:none; } }
  @media (forced-colors:active) { .carte-reglage,.cached-update,.updater-status,.updater-notes,.gd-updater select,.btn-sgdb-action:not(.gd-glossy-primary),.transfer-icon,.update-emblem,.transfer-steps > span,.updater-version-compare span:first-child,.updater-version-compare strong { background:Canvas; color:CanvasText; border-color:CanvasText; box-shadow:none; } .gd-updater .btn-sgdb-action:disabled { color:GrayText; border-color:GrayText; } .gd-updater .updater-active { outline:2px solid Highlight; } .transfer-steps .step-current { border-color:Highlight; } .updater-progress { box-shadow:none; } .updater-progress > span { background:Highlight; } .gd-updater button:focus-visible,.gd-updater select:focus-visible { outline-color:Highlight; } }

  :global(:root[data-gd-navigation-eco="on"]) .updater-check :global(.updater-spin) { animation:none!important; }
  :global(:root[data-gd-navigation-eco="on"]) .updater-progress > span { transition:none; }
  /* A10 — static notification materials, independent from surrounding view. */
  @media (forced-colors:none) {
    .gd-updater .carte-reglage {
      background:var(--gd-material-panel,linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))));
      box-shadow:var(--gd-material-depth,inset 0 1px color-mix(in srgb,var(--text) 10%,transparent),0 4px 12px var(--studio-shadow,transparent));
    }
  }
  /* Q67 — single reading order at every width. */
  /* B18 — stage cards remain tied to existing real transfer states. */
  @media (max-width:480px) { .updater-version-compare { gap:6px; } .updater-channel { margin-left:0; } }
  @media (max-width:380px) { .transfer-top { flex-wrap:wrap; } .transfer-title { flex-basis:calc(100% - 60px); } .transfer-percent { margin-left:auto; } .transfer-steps > span { max-width:100%; overflow-wrap:anywhere; } }

  /* Q22 — actual stages, no simulated or continuous progress. */
  .transfer-card { display:grid; gap:10px; }
  .transfer-percent small { font:500 .72rem var(--font-display); color:var(--studio-muted,var(--muted)); }
  .transfer-state { font-size:.95rem; }
  .transfer-steps > span { display:grid; gap:5px; align-content:start; }
  .transfer-steps .transfer-step-heading { display:flex; align-items:center; gap:6px; border:0; padding:0; background:none; color:inherit; font-weight:700; }
  .transfer-steps .transfer-step-number { display:grid; place-items:center; width:17px; height:17px; border:1px solid currentColor; border-radius:50%; padding:0; font-size:.65rem; flex:none; background:none; color:inherit; }
  .transfer-steps small { color:inherit; font-size:.72rem; }
  .transfer-card .updater-progress { margin:0; }
  .transfer-card .transfer-bytes { margin:0; }
  @media(forced-colors:none) {
    .transfer-ready .transfer-icon,.transfer-ready .transfer-state,.transfer-steps .step-complete { color:var(--studio-success-ink,var(--success)); }
    .transfer-failed .transfer-state,.transfer-steps .step-failed { color:var(--studio-danger-ink,var(--text)); }
    .transfer-steps .step-failed { border-color:currentColor; }
    .transfer-ready .updater-progress > span { background:var(--studio-success-ink,var(--success)); }
    .transfer-failed .updater-progress > span { background:var(--studio-danger-ink,var(--text)); }
  }
  @media(forced-colors:active) { .transfer-steps .step-failed { outline:2px solid CanvasText; } .transfer-steps .transfer-step-heading { background:none; } }
  .channel-chip { display:inline-block; margin-inline-start:8px; padding:2px 8px; border:1px solid var(--border); border-radius:999px; font-size:.72rem; color:var(--studio-ink,var(--accent)); background:var(--input); }
  .check-result { display:flex; gap:9px; align-items:center; margin:0; border-inline-start:3px solid var(--studio-outline,var(--accent)); }
  .check-result :global(svg) { flex:none; }
  .check-result[data-result="current"] { border-color:var(--success); }
  .check-result[data-result="error"] { border-color:var(--danger); }
  .lookup-error,.transfer-name { display:block; overflow-wrap:anywhere; user-select:text; line-height:1.45; }
  .transfer-name { color:var(--studio-muted,var(--muted)); margin-top:3px; }
  @media(forced-colors:active) { .channel-chip,.check-result { border:1px solid CanvasText; } }
  /* Q67 — progressive disclosure, native keyboard behavior, no added animation. */
  .gd-updater { gap:12px; width:100%; max-width:none; align-self:stretch; }
  .updater-disclosure { min-width:0; }
  .updater-disclosure.carte-reglage { display:block; }
  .updater-disclosure > summary { cursor:pointer; font:600 .85rem var(--font-display); color:var(--studio-text,var(--text)); padding:6px 0; overflow-wrap:anywhere; }
  .updater-disclosure > summary:focus-visible { outline:2px solid var(--studio-outline,var(--accent)); outline-offset:3px; border-radius:4px; }
  .updater-disclosure[open] > summary { margin-bottom:10px; }
  .updater-detail-body { display:flex; flex-direction:column; gap:12px; min-width:0; }
  .release-details[open],.transfer-details[open] { display:grid; gap:8px; }
  .updater-hero .ligne-toggle { border-top:1px solid var(--border); padding-top:12px; }
  .updater-hero .updater-check,.updater-release .updater-check { align-self:flex-start; }
  @media(max-width:540px) { .updater-hero .updater-check,.updater-release .updater-check { align-self:stretch; } }
  @media(forced-colors:active) { .updater-disclosure > summary { color:CanvasText; } .updater-disclosure > summary:focus-visible { outline-color:Highlight; } }
  /* Q69 — align the cards with the parent settings hero, not viewport width. */
  .gd-updater { container-type:inline-size; }
  @container (min-width:700px) {
    .updater-hero { display:grid; grid-template-columns:minmax(0,1fr) auto; align-items:center; }
    .updater-hero .updater-check { align-self:center; justify-self:end; }
    .updater-hero > :not(.updater-heading):not(.updater-check) { grid-column:1/-1; }
  }
  .updater-disclosure.carte-reglage { padding-block:14px; }
  .updater-disclosure > summary { min-height:24px; }
</style>
