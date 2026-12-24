<script lang="ts">
  import { modalWindowDrag } from "./native-modal-drag";
  import { igdbSession, setIgdbSession, clearIgdbSession } from "./igdb-session";
  import { motionEntrance } from "./ui-motion";
  import CoverImage from "./CoverImage.svelte";
  import ArtworkPreviewCompare from "./ArtworkPreviewCompare.svelte";
  import { gridPreviews, providerPreviews, pinPreview, type PreviewChoice } from "./artwork-preview-comparison";
  import { onMount, untrack } from "svelte";
  import { api, withComposite, compositeActive, type SteamGridGame, type SteamGridArtwork, type SteamGridArtworkPage, type SteamGridFormat, type RawgGame } from "./api";
  import SteamCoverPreview from "./SteamCoverPreview.svelte";
  import { evaluateSteamGridSearch, hasNextSteamGridPage, steamGridWebSearchUrl, isDirectImageUrl, isPublicSteamGridPage, steamGridArtworkId, steamGridArtworkIdFromPage, chooseArtworkProvider } from "./steamgriddb-search";
  import { open } from "@tauri-apps/plugin-dialog";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
  import { Search, Loader2, X, ArrowLeft, ChevronLeft, ChevronRight, ExternalLink, FolderOpen, Download, KeyRound, Images, Check } from "@lucide/svelte";
  import { tr } from "./i18n";
  import type { AppConfig } from "./types";

  let { initialQuery, initialSource, config, platformId, gameId, currentCover, onClose, onApplied } : {
    initialQuery: string;
    initialSource?: "steam" | "steamgriddb" | "igdb";
    config: AppConfig;
    platformId: string;
    gameId: string;
    currentCover: string | null;
    onClose: () => void;
    onApplied: (path: string, target: { gameId: string; platformId: string }, steamAppId?: number, artworkId?: string) => Promise<void>;
  } = $props();

  let query = $state(untrack(() => initialQuery));
  let searchInput = $state<HTMLInputElement>();
  let dialogEl: HTMLDialogElement;
  onMount(() => {
    // La top-layer native <dialog> échappe aux ancêtres transformés/scrollables
    // (dont la fiche animée) : la croix reste atteignable en 125/150 % DPI.
    if (!dialogEl.open) dialogEl.showModal();
    const focusFrame = requestAnimationFrame(() => { if (alive && dialogEl?.open) searchInput?.focus(); });
    if (source === "steam" && config.sourcesCoverActives.steam && query.trim()) void search();
    return () => { alive = false; requestSerial++; cancelAnimationFrame(focusFrame); if (dialogEl?.open) dialogEl.close(); };
  });
  let games = $state<SteamGridGame[] | null>(null);
  let publicGames = $state<RawgGame[] | null>(null);
  let selected = $state<SteamGridGame | null>(null);
  let gallery = $state<SteamGridArtworkPage | null>(null);
  let requestedGalleryPage = $state(0);
  let highlightedGrid = $state<number | null>(null);
  $effect(() => { const page = gallery; if (page) highlightedGrid = null; });
  let format = $state<SteamGridFormat>("portrait");
  // svelte-ignore state_referenced_locally
  let source = $state<"steam" | "steamgriddb" | "igdb">(chooseArtworkProvider(config.sourcesCoverActives, initialSource) ?? "steam");
  const initialIgdb = igdbSession();
  let igdbClientId = $state(initialIgdb.clientId);
  let igdbAccessToken = $state(initialIgdb.accessToken);
  let credentialsOpen = $state(!initialIgdb.clientId || !initialIgdb.accessToken);
  let igdbRequestBusy = $state(false);
  function updateIgdbCredentials(field: "clientId" | "accessToken", value: string) {
    if (field === "clientId") igdbClientId = value; else igdbAccessToken = value;
    setIgdbSession(igdbClientId, igdbAccessToken);
    invalidateResults();
  }
  function forgetIgdbCredentials() {
    if (storedPin?.choice.provider === "igdb") storedPin = null;
    igdbClientId = ""; igdbAccessToken = ""; clearIgdbSession(); credentialsOpen = true; invalidateResults();
  }
  let openingPublic = $state(false);
  let alive = true;
  let resolvingPublicPage = $state(false);
  let busy = $state(false);
  let savingId = $state<number | null>(null);
  let failure = $state<string | null>(null);
  let success = $state<string | null>(null);
  let applied = $state(false);
  let webStatus = $state<string | null>(null);
  let pasted = $state("");
  let previewUrl = $state<string | null>(null);
  let previewArtworkId = $state<string | undefined>(undefined);
  let previewFailed = $state(false);
  let pastedSerial = 0;
  // Manual tools remain accessible, but do not compete with integrated results.
  // svelte-ignore state_referenced_locally
  let manualOpen = $state(chooseArtworkProvider(config.sourcesCoverActives) === null || (source === "steamgriddb" && !config.steamgriddbApiKey.trim()));
  const noSearchProvider = $derived(chooseArtworkProvider(config.sourcesCoverActives) === null);
  const publicSearch = $derived(source === "steamgriddb" && config.sourcesCoverActives.steamgriddb && !config.steamgriddbApiKey.trim());
  let requestSerial = 0;
  const configured = $derived(evaluateSteamGridSearch({ enabled: config.sourcesCoverActives.steamgriddb, apiKey: config.steamgriddbApiKey, query }));
  const lang = $derived(config.langue);

  // Explicit session-only pin. No cache, no download, and never shared between games.
  const pinScope = $derived(JSON.stringify([platformId, gameId]));
  let storedPin = $state<{ scope:string; choice:PreviewChoice } | null>(null);
  const pinnedPreview = $derived(storedPin?.scope === pinScope && storedPin.choice.provider !== 'current' && config.sourcesCoverActives[storedPin.choice.provider] ? storedPin.choice : null);
  function setPinnedPreview(choice: PreviewChoice | null) {
    const pin = pinPreview(choice ?? undefined);
    storedPin = pin ? {scope:pinScope,choice:pin} : null;
  }

  function invalidateResults() {
    requestSerial += 1;
    // Invalidate the result, not the physical IPC reservation.
    // Editing or switching providers must not start another search before it settles.
    games = null; publicGames = null; selected = null; gallery = null; failure = null; success = null; applied = false;
  }

  function selectSource(next: "steam" | "steamgriddb" | "igdb") {
    if (source === next || savingId !== null || resolvingPublicPage || openingPublic) return;
    if (next === "steam" && !config.sourcesCoverActives.steam) return;
    if (next === "steamgriddb" && !config.sourcesCoverActives.steamgriddb) return;
    if (next === "igdb" && !config.sourcesCoverActives.igdb) return;
    invalidateResults();
    source = next;
    manualOpen = next === "steamgriddb" && !config.steamgriddbApiKey.trim();
  }

  async function search() {
    if (busy || savingId !== null || resolvingPublicPage || openingPublic || !alive) return;
    const state = evaluateSteamGridSearch({ enabled: config.sourcesCoverActives.steamgriddb, apiKey: config.steamgriddbApiKey, query });
    if (state === "empty-query" || !query.trim()) return;
    // Sans clé API SteamGridDB, on fournit une recherche directe de jaquettes
    // officielles Steam, tout en gardant l'import manuel SteamGridDB accessible.
    const publicMode = source === "steam";
    const igdbMode = source === "igdb";
    if (igdbMode && (!config.sourcesCoverActives.igdb || igdbRequestBusy || !igdbClientId.trim() || !igdbAccessToken.trim())) return;
    if (publicMode && !config.sourcesCoverActives.steam) return;
    if (!publicMode && !igdbMode && state === "disabled") return;
    if (!publicMode && !igdbMode && state === "missing-key") {
      await openInsideApp();
      return;
    }
    const serial = ++requestSerial;
    const steamGridKey = config.steamgriddbApiKey.trim();
    const isCurrent = () => alive && serial === requestSerial && (publicMode
      ? source === "steam" && config.sourcesCoverActives.steam
      : igdbMode ? source === "igdb" && config.sourcesCoverActives.igdb
      : source === "steamgriddb" && config.sourcesCoverActives.steamgriddb && config.steamgriddbApiKey.trim() === steamGridKey);
    busy = true;
    if (igdbMode) { igdbRequestBusy = true; credentialsOpen = false; }
    failure = null;
    success = null;
    games = null;
    publicGames = null;
    selected = null;
    gallery = null;
    try {
      if (publicMode) {
        const response = await api.steamStoreSearch(query.trim());
        if (isCurrent()) publicGames = response;
      } else if (igdbMode) {
        const response = await api.igdbSearch(igdbClientId.trim(), igdbAccessToken.trim(), query.trim());
        if (isCurrent()) publicGames = response;
      } else {
        const response = await api.steamgriddbGames(steamGridKey, query.trim());
        if (isCurrent()) games = response;
      }
    } catch (e) {
      if (isCurrent()) {
        failure = String(e);
        if (igdbMode && /token rejected or expired/i.test(failure)) credentialsOpen = true;
      }
    } finally {
      if (igdbMode) igdbRequestBusy = false;
      busy = false;
    }
  }

  async function openGame(game: SteamGridGame, nextFormat: SteamGridFormat = "portrait", page = 0) {
    if (!alive || resolvingPublicPage || openingPublic || busy || savingId !== null || source !== "steamgriddb" || !config.sourcesCoverActives.steamgriddb || !config.steamgriddbApiKey.trim() || !games?.includes(game) || !Number.isInteger(page) || page < 0 || page > 100) return;
    const serial = ++requestSerial;
    const steamGridKey = config.steamgriddbApiKey.trim();
    const isCurrent = () => alive && serial === requestSerial && source === "steamgriddb" && config.sourcesCoverActives.steamgriddb && config.steamgriddbApiKey.trim() === steamGridKey;
    selected = game;
    requestedGalleryPage = page;
    format = nextFormat;
    gallery = null;
    busy = true;
    failure = null;
    success = null;
    try {
      const response = await api.steamgriddbArtworks(steamGridKey, game.id, nextFormat, page);
      if (isCurrent()) gallery = response;
    } catch (e) {
      if (isCurrent()) failure = String(e);
    } finally {
      busy = false;
    }
  }

  async function goToPage(page: number) {
    if (selected && page >= 0 && !busy && savingId === null && !resolvingPublicPage && !openingPublic) await openGame(selected, format, page);
  }

  async function applyImage(url: string, identifier: number, artworkId?: string) {
    if (savingId !== null || busy || resolvingPublicPage || openingPublic || !alive) return;
    savingId = identifier;
    failure = null;
    success = null;
    try {
      await withComposite(async () => {
      const target = { platformId, gameId };
      const path = await api.downloadCover(target.platformId, target.gameId, url);
      if (artworkId) await onApplied(path, target, undefined, artworkId);
      else await onApplied(path, target);
      });
      applied = true;
      success = tr(lang, "Jaquette enregistrée ! Ferme l’atelier pour revenir à la fiche et retrouver l’image dans ta bibliothèque.", "Cover saved! Close the studio to return to your game and see the image in your library.");
    } catch (e) {
      failure = `${tr(lang, "Impossible d'appliquer la jaquette", "Could not apply cover")}: ${String(e)}`;
    } finally {
      savingId = null;
    }
  }

  async function applyIgdb(game: RawgGame) {
    if (!alive || savingId !== null || busy || source !== "igdb" || !config.sourcesCoverActives.igdb || !publicGames?.includes(game) || !game.coverUrl) return;
    // Only the official image URL generated by the native IGDB command is accepted.
    if (!/^https:\/\/images\.igdb\.com\/igdb\/image\/upload\/t_cover_big_2x\/[A-Za-z0-9_-]+\.jpg$/.test(game.coverUrl)) return;
    await applyImage(game.coverUrl, game.id);
  }

  async function applySteamGridArtwork(art: SteamGridArtwork) {
    if (!alive || source !== "steamgriddb" || !config.sourcesCoverActives.steamgriddb || !config.steamgriddbApiKey.trim() || !selected || !gallery?.images.includes(art)) return;
    const artworkId = steamGridArtworkId(art.id);
    if (!artworkId) return;
    await applyImage(art.url, art.id, artworkId);
  }

  async function applySteamPublic(game: RawgGame) {
    if (!alive || resolvingPublicPage || openingPublic || savingId !== null || busy || source !== "steam" || !config.sourcesCoverActives.steam || !publicGames?.includes(game)) return;
    savingId = game.id;
    failure = null;
    success = null;
    try {
      await withComposite(async () => {
      const target = { platformId, gameId };
      const path = await api.downloadSteamCover(target.platformId, target.gameId, game.id);
      await onApplied(path, target, game.id);
      });
      applied = true;
      success = tr(lang,
        "Jaquette officielle Steam enregistrée sans clé API. Elle est conservée localement en qualité native.",
        "Official Steam artwork saved without an API key, at its native quality.");
    } catch (e) {
      failure = `${tr(lang, "Jaquette Steam indisponible", "Steam artwork unavailable")}: ${String(e)}`;
    } finally { savingId = null; }
  }

  async function pickFile() {
    if (!alive || savingId !== null || busy || resolvingPublicPage || openingPublic) return;
    failure = null;
    success = null;
    savingId = -1;
    try {
      await withComposite(async () => {
      const target = { platformId, gameId };
      const selectedFile = await open({ multiple: false, filters: [{ name: "Images", extensions: ["jpg", "jpeg", "png", "webp", "gif"] }] });
      if (typeof selectedFile !== "string") return;
      const path = await api.saveLocalCover(target.platformId, target.gameId, selectedFile);
      await onApplied(path, target);
      applied = true;
      success = tr(lang, "Image locale importée avec succès. La jaquette est enregistrée : ferme l’atelier pour la retrouver dans ta fiche et ta bibliothèque.", "Local image saved successfully. Close this studio to see the cover in the game details and library.");
      });
    } catch (e) {
      failure = `${tr(lang, "Import impossible", "Import failed")}: ${String(e)}`;
    } finally {
      savingId = null;
    }
  }

  async function resolvePastedPage(value: string, fromOpenedArtwork = false) {
    if (!alive || !isPublicSteamGridPage(value) || resolvingPublicPage || busy || savingId !== null || openingPublic || (fromOpenedArtwork && !config.sourcesCoverActives.steamgriddb)) return;
    const serial = ++pastedSerial;
    resolvingPublicPage = true;
    failure = null;
    previewUrl = null;
    previewArtworkId = undefined;
    try {
      const original = await api.steamgriddbPublicGridImage(value.trim());
      if (!alive || serial !== pastedSerial || pasted.trim() !== value.trim() || (fromOpenedArtwork && !config.sourcesCoverActives.steamgriddb)) return;
      pasted = original;
      preparePreview(original);
      if (previewUrl) previewArtworkId = steamGridArtworkIdFromPage(value);
      if (previewUrl) webStatus = tr(lang, "Image publique identifiée. Vérifie l'aperçu puis clique sur Utiliser.", "Public image found. Review it and click Use.");
    } catch (e) {
      if (!alive || serial !== pastedSerial || pasted.trim() !== value.trim() || (fromOpenedArtwork && !config.sourcesCoverActives.steamgriddb)) return;
      failure = `${tr(lang, "Extraction automatique indisponible", "Automatic extraction unavailable")}: ${String(e)}`;
    } finally { resolvingPublicPage = false; }
  }

  function preparePreview(url: string) {
    const trimmed = url.trim();
    if (previewUrl !== trimmed) previewArtworkId = undefined;
    previewFailed = false;
    previewUrl = isDirectImageUrl(trimmed) ? trimmed : null;
    if (!previewUrl) failure = tr(lang,
      "Utilisez le lien direct de l’image HTTPS (pas l’adresse de la page SteamGridDB).",
      "Use the direct HTTPS image URL, not the SteamGridDB page URL.");
    else failure = null;
  }

  function pastedEdited() {
    pastedSerial++; previewUrl = null; previewArtworkId = undefined; previewFailed = false; failure = null; webStatus = null;
  }

  function reviewPastedUrl() {
    if (!alive || savingId !== null || busy || resolvingPublicPage || openingPublic) return;
    if (isPublicSteamGridPage(pasted)) {
      void resolvePastedPage(pasted);
    } else {
      preparePreview(pasted);
    }
  }

  async function applyPastedUrl() {
    if (!alive || savingId !== null || busy || resolvingPublicPage || openingPublic) return;
    if (!previewUrl || previewUrl !== pasted.trim() || !isDirectImageUrl(pasted)) {
      failure = tr(lang, "Vérifie l’aperçu de cette adresse avant de l’utiliser.", "Review this address before applying it.");
      return;
    }
    await applyImage(previewUrl, -2, previewArtworkId);
  }

  /** Pont explicitement déclenché par l'utilisateur : d'abord une image binaire
   * copiée, puis à défaut un lien HTTPS direct. Aucune lecture automatique d'un
   * site tiers et aucune exposition des commandes Tauri dans la WebView distante. */
  async function importerImageCopiee() {
    if (!alive || savingId !== null || busy || resolvingPublicPage || openingPublic || compositeActive()) return;
    failure = null;
    success = null;
    // Reserve BEFORE the first clipboard await, including the text fallback.
    savingId = -3;
    let copiedPage: string | null = null;
    try { await withComposite(async () => {
    const target = { platformId, gameId };
    // Certaines WebView2 savent lire l'image binaire copiée (« Copier l'image »).
    // Les permissions de presse-papiers peuvent l'empêcher : repli sur l'URL.
    if (navigator.clipboard?.read) {
      try {
        const items = await navigator.clipboard.read();
        for (const item of items) {
          const imageType = item.types.find(type => /^(image\/(png|jpeg|webp|gif))$/i.test(type));
          if (!imageType) continue;
          const blob = await item.getType(imageType);
          if (blob.size > 15 * 1024 * 1024) {
            failure = tr(lang, "Image copiée trop volumineuse (maximum 15 Mio).", "Copied image exceeds the 15 MiB limit.");
            return;
          }
          const bytes = new Uint8Array(await blob.arrayBuffer());
          // Découpage pour ne pas saturer la pile JS avec un spread géant.
          let binary = "";
          for (let index = 0; index < bytes.length; index += 8192) {
            binary += String.fromCharCode(...bytes.subarray(index, index + 8192));
          }
          try {
            const path = await api.saveClipboardCover(target.platformId, target.gameId, btoa(binary));
            await onApplied(path, target);
            applied = true;
            success = tr(lang, "Image copiée enregistrée sans compression supplémentaire par GameDraw, sans clé API.", "Copied image saved without additional compression by GameDraw, no API key.");
          } catch (error) {
            failure = `${tr(lang, "Import du presse-papiers refusé", "Clipboard import rejected")}: ${String(error)}`;
          }
          return;
        }
      } catch {
        // Une lecture binaire refusée par WebView2 n'empêche pas les autres méthodes.
      }
    }
    try {
      if (!navigator.clipboard?.readText) throw new Error("clipboard API unavailable");
      const copied = (await navigator.clipboard.readText()).trim();
      if (isPublicSteamGridPage(copied)) {
        pasted = copied;
        pastedEdited();
        copiedPage = copied;
        return;
      }
      if (!isDirectImageUrl(copied)) {
        pasted = copied;
        pastedEdited();
        failure = tr(lang, "Le presse-papiers ne contient pas d'adresse HTTPS d'image. Sur SteamGridDB, clic droit sur l'image → Copier l'adresse de l'image, puis réessaie.", "The clipboard does not contain a valid HTTPS image URL. On SteamGridDB, right-click the image → Copy image address, then try again.");
        return;
      }
      pasted = copied;
      pastedEdited();
      preparePreview(copied);
      webStatus = tr(lang, "Adresse récupérée. Vérifiez l’aperçu puis cliquez sur « Utiliser cette jaquette ».", "Address captured. Check the preview, then click ‘Use this cover’.");
    } catch {
      failure = tr(lang,
        "Windows refuse la lecture du presse-papiers. Clique dans le champ ci-dessous, fais Ctrl+V, puis Appliquer.",
        "Clipboard access is blocked. Click the field below, press Ctrl+V, then Apply.");
    }
    }); } catch (e) { failure = String(e); }
    finally { savingId = null; }
    // Hand off synchronously to the page resolver after releasing the clipboard reservation.
    if (copiedPage && alive) await resolvePastedPage(copiedPage);
  }

  async function openWebsite() {
    if (!alive || !config.sourcesCoverActives.steamgriddb) return;
    failure = null;
    try { await openUrl(steamGridWebSearchUrl(query.trim() || initialQuery)); }
    catch (e) { failure = `${tr(lang, "Impossible d'ouvrir le navigateur", "Cannot open browser")}: ${String(e)}`; }
  }

  /** Le site public est rendu dans une WebView2 dédiée à GameDraw.
   * Les commandes Tauri restent autorisées sur « main » uniquement.
   * Sans API, l'utilisateur choisit manuellement une image du site puis
   * copie son URL HTTPS directe ou enregistre son fichier. */
  async function openInsideApp() {
    if (savingId !== null || openingPublic || resolvingPublicPage || busy || !alive) return;
    if (!config.sourcesCoverActives.steamgriddb) return;
    manualOpen = true;
    openingPublic = true;
    // A new public search supersedes the old manual candidate, even on failure.
    pasted = "";
    pastedEdited();
    success = null;
    const label = "steamgriddb-public";
    const requestedQuery = query.trim() || initialQuery;
    try {
      const existing = await WebviewWindow.getByLabel(label);
      if (existing) {
        // Rechercher un nouveau titre doit actualiser les résultats affichés,
        // plutôt que conserver la recherche de la précédente ouverture.
        await existing.close();
      }
      if (!alive) return;
      const window = new WebviewWindow(label, {
        url: steamGridWebSearchUrl(requestedQuery),
        title: "SteamGridDB · GameDraw — site public",
        width: 1040,
        height: 720,
        minWidth: 450,
        minHeight: 360,
        center: true,
        decorations: true,
        resizable: true,
      });
      void window.once("tauri://created", () => {
        openingPublic = false;
        if (!alive) { void window.close().catch(() => {}); return; }
        webStatus = tr(lang, "Site ouvert. Ouvre une jaquette, reviens dans GameDraw puis clique sur « Récupérer la jaquette ouverte ».", "Site opened. Open an artwork, return to GameDraw, then click “Retrieve opened artwork”.");
      }).catch(() => { openingPublic = false; });
      void window.once("tauri://error", (e) => {
        openingPublic = false;
        if (!alive) return;
        failure = `${tr(lang, "Fenêtre SteamGridDB impossible à ouvrir", "Could not open SteamGridDB window")}: ${String(e.payload)}`;
      }).catch(() => { openingPublic = false; });
    } catch (e) {
      openingPublic = false;
      failure = `${tr(lang, "Fenêtre SteamGridDB impossible à ouvrir", "Could not open SteamGridDB window")}: ${String(e)}`;
    }
  }

  // User-initiated URL handoff. Existing resolver performs a bounded public
  // request, then the existing explicit Use action is still required.
  async function retrieveOpenedArtwork() {
    if (!alive || savingId !== null || busy || resolvingPublicPage || openingPublic || !config.sourcesCoverActives.steamgriddb) return;
    openingPublic = true;
    // A new retrieval supersedes the previous candidate even if the site fails.
    pasted = "";
    pastedEdited();
    success = null;
    const serial = pastedSerial;
    let page: string | null = null;
    try {
      const address = await api.steamgriddbOpenedGridPage();
      if (!alive || serial !== pastedSerial || !config.sourcesCoverActives.steamgriddb) return;
      if (!steamGridArtworkIdFromPage(address)) throw new Error(tr(lang, "Ouvre d'abord la page d'une jaquette, pas la liste des résultats.", "Open an individual artwork page first, not the results list."));
      page = address;
      pasted = address;
      pastedEdited();
    } catch (e) {
      if (alive && serial === pastedSerial && config.sourcesCoverActives.steamgriddb) failure = `${tr(lang, "Récupération impossible", "Could not retrieve artwork")}: ${String(e)}`;
    } finally { openingPublic = false; }
    if (page && alive && config.sourcesCoverActives.steamgriddb) await resolvePastedPage(page, true);
  }

  function close() {
    if (savingId !== null || compositeActive()) return;
    requestSerial += 1;
    if (dialogEl?.open) dialogEl.close();
    void WebviewWindow.getByLabel("steamgriddb-public").then(w => w?.close()).catch(() => {});
    onClose();
  }
</script>

<!-- showModal place ce dialogue dans la top-layer du navigateur : aucun
     conteneur de fiche transformé ne peut le rogner ni masquer son bouton X. -->
<dialog bind:this={dialogEl} class="sgdb-dialog" aria-label={tr(lang, "Atelier de jaquettes", "Cover artwork studio")}
  onclick={(event) => event.stopPropagation()}
  oncancel={(event) => { event.preventDefault(); close(); }}>
  <section class="sgdb-panel">
    <header class="sgdb-head" use:modalWindowDrag>
      <div>
        <span class="sgdb-eyebrow">{source === "igdb" ? "IGDB" : source === "steam" ? "STEAM" : "STEAMGRIDDB"} · GAMEDRAW</span>
        <h2><Images size={22} strokeWidth={2} /> {tr(lang, "Atelier de jaquettes", "Cover artwork studio")}</h2>
        <p>{tr(lang, "Trouvez le bon jeu, choisissez une image et appliquez-la directement.", "Find the right game, choose an image and apply it directly.")}</p>
      </div>
      <button class="sgdb-close gd-dialog-close" onclick={close} title={tr(lang, "Fermer", "Close")} aria-label={tr(lang, "Fermer", "Close")}><X size={20}/></button>
    </header>

    <div class="sgdb-controls">
      {#if !noSearchProvider}<label for="sgdb-title">{tr(lang, "Rechercher un jeu", "Search for a game")}</label>{/if}
      <details class="sgdb-provider-details" open={source !== "steam"}>
        <summary>{tr(lang,"Autres sources de jaquettes","Other artwork sources")} <span class="sgdb-active-source">{noSearchProvider ? tr(lang,"Import manuel","Manual import") : source === "steam" ? "Steam" : source === "igdb" ? "IGDB" : "SteamGridDB"}</span></summary>
      <div class="sgdb-source-selector" role="group" aria-label={tr(lang,"Source de recherche","Search source")}>
        <button class:active={source === "steam"} aria-pressed={source === "steam"} disabled={savingId !== null || resolvingPublicPage || openingPublic || !config.sourcesCoverActives.steam} onclick={() => selectSource("steam")}>{tr(lang,"Steam · sans clé","Steam · no key")}</button>
        <button class:active={source === "steamgriddb"} aria-pressed={source === "steamgriddb"} disabled={savingId !== null || resolvingPublicPage || openingPublic || !config.sourcesCoverActives.steamgriddb} onclick={() => selectSource("steamgriddb")}>SteamGridDB {config.steamgriddbApiKey.trim() ? tr(lang,"· API","· API") : tr(lang,"· site public sans clé","· public site no key")}</button>
        {#if config.sourcesCoverActives.igdb}<button class:active={source === "igdb"} aria-pressed={source === "igdb"} disabled={savingId !== null || resolvingPublicPage || openingPublic} onclick={() => selectSource("igdb")}>IGDB</button>{/if}
      </div>
      </details>
      {#if noSearchProvider}<p class="sgdb-notice" role="status">{tr(lang,"Aucune source de recherche active dans cet atelier. Importe une image ci-dessous ou active une source dans les Options.","No search source enabled in this studio. Import an image below or enable a source in Settings.")}</p>{:else}
      <div class="sgdb-search">
        <input id="sgdb-title" type="search" bind:this={searchInput} bind:value={query} oninput={invalidateResults} disabled={savingId !== null || resolvingPublicPage || openingPublic} placeholder={tr(lang, "Nom du jeu, édition, plateforme…", "Game title, edition, platform…")} onkeydown={(event) => { if (event.key === "Enter" && !event.isComposing && event.keyCode !== 229 && !event.repeat) { event.preventDefault(); event.stopPropagation(); void search(); } }} />
        <button class="sgdb-primary gd-glossy-primary" onclick={search} disabled={busy || savingId !== null || resolvingPublicPage || openingPublic || !query.trim() || (source === "steam" && !config.sourcesCoverActives.steam) || (source === "steamgriddb" && !config.sourcesCoverActives.steamgriddb) || (source === "igdb" && (!config.sourcesCoverActives.igdb || igdbRequestBusy || !igdbClientId.trim() || !igdbAccessToken.trim()))}>
          {#if busy}<Loader2 size={17} class="sgdb-spin" />{:else}<Search size={17} />{/if}
          {source === "igdb" ? tr(lang,"Chercher sur IGDB","Search IGDB") : source === "steam" ? tr(lang, "Chercher sur Steam", "Search Steam") : config.steamgriddbApiKey.trim() ? tr(lang, "Chercher sur SteamGridDB", "Search SteamGridDB") : tr(lang, "Ouvrir le site SteamGridDB", "Open SteamGridDB website")}
        </button>
      </div>
      {#if source === "igdb"}
        <p class="sgdb-notice">{tr(lang,"IGDB : jaquettes du catalogue, un résultat par jeu ou édition.","IGDB: catalog covers, one result per game or edition.")}</p>
      {:else if source === "steam"}
        <p class="sgdb-notice">{tr(lang,"Steam Store : résultats intégrés, téléchargement direct sans clé API.","Steam Store: built-in results, direct download without API key.")}</p>
      {:else if !config.sourcesCoverActives.steamgriddb}
        <p class="sgdb-notice">{tr(lang, "SteamGridDB désactivé : recherche de jaquettes Steam sans clé disponible. Import manuel toujours possible.", "SteamGridDB disabled: no-key Steam artwork search is available. Manual import remains possible.")}</p>
      {:else if !config.steamgriddbApiKey.trim()}
        <p class="sgdb-notice"><KeyRound size={16} /> {tr(lang, "SteamGridDB : ouvre une jaquette sur le site public sans clé, puis récupère la page ouverte ici pour tenter un aperçu. L’import par lien ou fichier reste disponible. La galerie dans GameDraw nécessite la clé API.", "SteamGridDB: open an artwork on the public site, then retrieve the opened page here to try a preview. Link and file import remain available. The built-in gallery requires an API key.")}</p>
      {:else if configured === "empty-query"}
        <p class="sgdb-notice">{tr(lang, "Saisissez un titre pour lancer la recherche.", "Enter a title to start searching.")}</p>
      {/if}
      {/if}
    </div>

    {#if failure}<p class="sgdb-error" role="alert">{failure}</p>{/if}
    {#if success}
      <div class="sgdb-done" use:motionEntrance role="status">
        <div class="sgdb-done-message"><Check size={19}/><span>{success}</span></div>
        {#if applied}
          <button type="button" class="sgdb-done-close" onclick={close}>
            <Check size={16}/>{tr(lang, "Terminer et fermer l’atelier", "Done — close artwork studio")}
          </button>
        {/if}
      </div>
    {/if}

    <div class="sgdb-results" aria-busy={busy || savingId !== null}>
      {#if pinnedPreview}
        <div class="sgdb-pin-summary" role="status">
          <span>{tr(lang,"Épinglée pour comparaison","Pinned for comparison")} · {pinnedPreview.label}</span>
          <button type="button" onclick={()=>setPinnedPreview(null)} disabled={savingId !== null || busy}>{tr(lang,"Retirer","Remove")}</button>
        </div>
      {/if}
      {#if source === "igdb"}
        <details class="igdb-credentials" bind:open={credentialsOpen}>
          <summary>{tr(lang,"Connexion IGDB (session)","IGDB connection (session)")} · {igdbClientId.trim() && igdbAccessToken.trim() ? tr(lang,"Renseignée","Entered") : tr(lang,"À renseigner","Required")}</summary>
          <div class="igdb-fields">
            <label for="igdb-client-id">Client ID</label>
            <input id="igdb-client-id" type="text" autocomplete="off" spellcheck="false" value={igdbClientId} oninput={e => updateIgdbCredentials("clientId", e.currentTarget.value)} disabled={igdbRequestBusy || savingId !== null}/>
            <label for="igdb-token">{tr(lang,"Jeton d’application Twitch","Twitch app access token")}</label>
            <input id="igdb-token" type="password" autocomplete="off" spellcheck="false" value={igdbAccessToken} oninput={e => updateIgdbCredentials("accessToken", e.currentTarget.value)} disabled={igdbRequestBusy || savingId !== null}/>
            <p>{tr(lang,"Conservés en mémoire jusqu’à la fermeture de GameDraw. Ne saisis jamais le Client Secret ici.","Kept in memory until GameDraw closes. Never enter your Client Secret here.")}</p>
            <div class="sgdb-actions">
              <button type="button" onclick={forgetIgdbCredentials} disabled={igdbRequestBusy || savingId !== null}>{tr(lang,"Effacer la connexion","Clear connection")}</button>
              <button type="button" onclick={() => void openUrl("https://api-docs.igdb.com/#getting-started").catch(() => {})}><ExternalLink size={15}/>{tr(lang,"Obtenir les identifiants","Get credentials")}</button>
            </div>
          </div>
        </details>
      {/if}
      {#if selected}
        <div class="sgdb-section-title">
          <button class="sgdb-back" onclick={() => { selected = null; gallery = null; failure = null; }} disabled={busy || savingId !== null || resolvingPublicPage || openingPublic}><ArrowLeft size={15} /> {tr(lang, "Jeux", "Games")}</button>
          <strong>{selected.name}</strong>
        </div>
        <div class="sgdb-formats" role="group" aria-label={tr(lang, "Format des images", "Image format")}>
          {#each [{id:"portrait",label:tr(lang,"Portrait · jaquettes", "Portrait · covers")},{id:"landscape",label:tr(lang,"Paysage · bannières", "Landscape · banners")},{id:"square",label:tr(lang,"Carré", "Square")}] as item}
            <button class:active={format === item.id} aria-pressed={format === item.id} disabled={busy || savingId !== null || resolvingPublicPage || openingPublic} onclick={() => selected && openGame(selected, item.id as SteamGridFormat, 0)}>{item.label}</button>
          {/each}
        </div>
        {#if busy}<p class="sgdb-empty"><Loader2 size={18} class="sgdb-spin" /> {tr(lang, "Chargement des illustrations…", "Loading artwork…")}</p>
        {:else if gallery}
          {#if gallery.images.length === 0}<p class="sgdb-empty">{tr(lang, "Aucune image dans ce format. Essayez un autre format ou un autre jeu.", "No artwork in this format. Try another format or game.")}</p>{/if}
          {#key `${platformId}:${gameId}:${currentCover ?? ""}`}
            <ArtworkPreviewCompare current={currentCover} candidates={gridPreviews(gallery.images)} langue={lang} pinned={pinnedPreview} onPin={setPinnedPreview} disabled={savingId !== null || busy}/>
          {/key}
          <div class="sgdb-artworks" data-format={format} use:motionEntrance>
            {#each gallery.images as art (art.id)}
              <div class="sgdb-artwork" class:chosen={highlightedGrid === art.id}>
                <button type="button" class="sgdb-preview sgdb-select-art" class:landscape={format === "landscape"} class:square={format === "square"} aria-pressed={highlightedGrid === art.id} aria-label={tr(lang,"Sélectionner cette jaquette","Select this artwork") + ` · ${art.id}`} disabled={savingId !== null || busy} onclick={() => highlightedGrid = art.id}>
                  <CoverImage path={art.thumb} alt={selected.name} variant="card" ambient={false} />
                </button>
                <span class="sgdb-author" title={art.authorName || art.style || "SteamGridDB"}>{art.authorName || art.style || "SteamGridDB"}</span>
                <button onclick={() => applySteamGridArtwork(art)} disabled={savingId !== null}>
                  {#if savingId === art.id}<Loader2 size={14} class="sgdb-spin" />{:else}<Download size={14} />{/if}
                  {tr(lang, "Utiliser", "Use")}
                </button>
              </div>
            {/each}
          </div>
          <div class="sgdb-pagination">
            <button onclick={() => goToPage(gallery ? gallery.page - 1 : 0)} disabled={busy || savingId !== null || resolvingPublicPage || openingPublic || gallery.page === 0}><ChevronLeft size={15} /> {tr(lang,"Précédent","Previous")}</button>
            <span>{tr(lang,"Page","Page")} {gallery.page + 1}{gallery.total > 0 ? ` · ${gallery.total} ${tr(lang,"images","images")}` : ""}</span>
            <button onclick={() => goToPage(gallery ? gallery.page + 1 : 0)} disabled={busy || savingId !== null || resolvingPublicPage || openingPublic || !hasNextSteamGridPage(gallery)}>{tr(lang,"Suivant","Next")} <ChevronRight size={15}/></button>
          </div>
        {:else if failure}
          <div class="sgdb-gallery-retry">
            <p>{tr(lang,"Impossible de charger cette page de la galerie.","Could not load this gallery page.")}</p>
            <button type="button" class="sgdb-back" onclick={() => goToPage(requestedGalleryPage)} disabled={savingId !== null || resolvingPublicPage || openingPublic || busy}>
              {tr(lang,"Réessayer la page","Retry page")} {requestedGalleryPage + 1}
            </button>
          </div>
        {/if}
      {:else if busy}
        <p class="sgdb-empty"><Loader2 size={19} class="sgdb-spin" /> {tr(lang, "Recherche de jeux…", "Searching games…")}</p>
      {:else if games}
        {#if games.length === 0}<p class="sgdb-empty">{tr(lang,"Aucun jeu trouvé. Essayez un titre plus court.","No games found. Try a shorter title.")}</p>{/if}
        <div class="sgdb-games" use:motionEntrance>
          {#each games as candidate (candidate.id)}
            <button onclick={() => openGame(candidate)}><span>{candidate.name}</span><ChevronRight size={16}/></button>
          {/each}
        </div>
      {:else if source === "igdb" && publicGames}
        <div class="sgdb-section-title"><strong>{tr(lang,"Jaquettes IGDB","IGDB covers")}</strong><span class="sgdb-result-count">{publicGames.length} {tr(lang,"résultats","results")}</span></div>
        {#key `${platformId}:${gameId}:${currentCover ?? ""}`}
          <ArtworkPreviewCompare current={currentCover} candidates={providerPreviews("igdb", publicGames)} langue={lang} pinned={pinnedPreview} onPin={setPinnedPreview} disabled={savingId !== null || busy}/>
        {/key}
        <div class="sgdb-public-results" use:motionEntrance>
          {#each publicGames as candidate (candidate.id)}
            <div class="sgdb-public-game">
              <div class="sgdb-public-image igdb-preview"><CoverImage path={candidate.coverUrl} alt={candidate.nom} variant="card" ambient={false}/></div>
              <strong>{candidate.nom}</strong>
              <button type="button" onclick={() => applyIgdb(candidate)} disabled={!candidate.coverUrl || savingId !== null || busy}>
                {#if savingId === candidate.id}<Loader2 size={15} class="sgdb-spin" />{:else}<Download size={15}/>{/if}
                {candidate.coverUrl ? tr(lang,"Utiliser","Use") : tr(lang,"Jaquette absente","No cover")}
              </button>
            </div>
          {/each}
        </div>
        {#if publicGames.length === 0}<p class="sgdb-empty">{tr(lang,"Aucun jeu trouvé sur IGDB.","No matching game on IGDB.")}</p>{/if}
      {:else if publicGames}
        <div class="sgdb-section-title"><strong>{tr(lang, "Jaquettes officielles Steam · sans clé", "Official Steam artwork · no key")}</strong><span class="sgdb-result-count">{publicGames.length} {tr(lang,"résultats","results")}</span></div>
        <p class="sgdb-source-explain">{tr(lang, "Résultats Steam Store (pas SteamGridDB). L’import teste uniquement les jaquettes portrait. Sans jaquette, utilise SteamGridDB ou IGDB.", "Steam Store results (not SteamGridDB). Import tries portrait covers only. If none is available, use SteamGridDB or IGDB.")}</p>
        {#key `${platformId}:${gameId}:${currentCover ?? ""}`}
          <ArtworkPreviewCompare current={currentCover} candidates={providerPreviews("steam", publicGames)} langue={lang} pinned={pinnedPreview} onPin={setPinnedPreview} disabled={savingId !== null || busy}/>
        {/key}
        <div class="sgdb-public-results" use:motionEntrance>
          {#each publicGames as candidate (candidate.id)}
            <div class="sgdb-public-game">
              <div class="sgdb-public-image">{#key `${candidate.id}:${candidate.coverUrl ?? ""}`}<SteamCoverPreview appId={candidate.id} preferred={candidate.coverUrl} alt={candidate.nom} langue={lang}/>{/key}</div>
              <strong>{candidate.nom}</strong>
              <button onclick={() => applySteamPublic(candidate)} disabled={savingId !== null || busy}>
                {#if savingId === candidate.id}<Loader2 size={15} class="sgdb-spin" />{:else}<Download size={15}/>{/if}
                {tr(lang, "Utiliser", "Use")}
              </button>
            </div>
          {/each}
        </div>
        {#if publicGames.length === 0}<p class="sgdb-empty">{tr(lang, "Aucun jeu correspondant sur Steam. Ouvre SteamGridDB ci-dessous pour choisir une image manuellement.", "No matching Steam game. Browse SteamGridDB below to choose an image manually.")}</p>{/if}
      {:else if source === "igdb"}
        <p class="sgdb-empty">{tr(lang,"Renseigne ta connexion, puis recherche un jeu pour voir sa jaquette.","Enter your connection details, then search for a game to see its cover.")}</p>
      {:else if source === "steamgriddb" && !config.steamgriddbApiKey.trim()}
        <p class="sgdb-empty">{tr(lang,"SteamGridDB public : ouvre une jaquette sur le site, puis récupère-la depuis GameDraw ou colle un lien dans le champ ci-dessous.","SteamGridDB public: open an individual artwork on the site, then retrieve it here or paste a link below.")}</p>
      {:else if noSearchProvider}
        <p class="sgdb-empty">{tr(lang,"Import manuel disponible ci-dessous.","Manual import available below.")}</p>
      {:else if configured === "missing-key" || configured === "disabled"}
        <p class="sgdb-empty">{tr(lang,"Cherche un titre pour retrouver une jaquette Steam sans clé, ou sélectionne SteamGridDB public ci-dessus.","Search Steam without a key, or choose SteamGridDB public above.")}</p>
      {:else}
        <p class="sgdb-empty">{tr(lang,"La recherche est prête. Choisissez un jeu puis une jaquette, ou utilisez une image manuelle ci-dessous.","Ready to search. Choose a game and then artwork, or use a manual image below.")}</p>
      {/if}
    </div>

    <details class="sgdb-manual" class:sgdb-manual-focused={source !== "igdb" && configured !== "ready"} bind:open={manualOpen}>
      <summary>{tr(lang,"Importer une image ou ouvrir le site","Import an image or open website")}</summary>
      <div class="sgdb-manual-body">
      <div class="sgdb-actions">
        {#if source === "igdb"}<button type="button" onclick={() => void openUrl("https://www.igdb.com/").catch(() => {})}><ExternalLink size={16}/>{tr(lang,"Ouvrir IGDB (site)","Open IGDB website")}</button>{:else if config.sourcesCoverActives.steamgriddb}{#if !publicSearch}<button class="sgdb-primary gd-glossy-primary" onclick={openInsideApp} disabled={openingPublic || savingId !== null}><Images size={16}/>{tr(lang,"Ouvrir SteamGridDB (fenêtre séparée)", "Open SteamGridDB (separate window)")}</button>{/if}
        <button onclick={retrieveOpenedArtwork} disabled={savingId !== null || busy || resolvingPublicPage || openingPublic}><Images size={16}/>{tr(lang,"Récupérer la jaquette ouverte", "Retrieve opened artwork")}</button>
        <button onclick={openWebsite}><ExternalLink size={16}/>{tr(lang,"Navigateur externe", "External browser")}</button>{/if}
        <button onclick={importerImageCopiee} disabled={savingId !== null || busy || resolvingPublicPage || openingPublic} title={tr(lang,"Copier l’image ou son adresse HTTPS, puis cliquer ici", "Copy the image or its HTTPS address, then click here")}>{#if savingId === -3}<Loader2 size={16} class="sgdb-spin"/>{tr(lang,"Import en cours…","Importing…")}{:else}<Download size={16}/>{tr(lang,"Importer depuis le presse-papiers", "Import from clipboard")}{/if}</button>
        <button onclick={pickFile} disabled={savingId !== null || busy || resolvingPublicPage || openingPublic}><FolderOpen size={16}/>{tr(lang,"Choisir une image locale","Choose local image")}</button>
      </div>
      {#if publicSearch}<p class="sgdb-notice">{tr(lang,"1. Ouvre le site avec la recherche ci-dessus. 2. Choisis une jaquette. 3. Reviens ici et récupère-la.","1. Open the site using search above. 2. Choose artwork. 3. Return here and retrieve it.")}</p>{/if}
      {#if webStatus}<p class="sgdb-webstatus" role="status">{webStatus}</p>{/if}
      <div class="sgdb-paste">
        <input type="url" aria-label={tr(lang,"Adresse de la jaquette","Artwork address")} bind:value={pasted} oninput={pastedEdited} disabled={savingId !== null || openingPublic} placeholder={tr(lang,"Lien /grid/12345 SteamGridDB ou URL de l’image HTTPS…","SteamGridDB /grid/12345 page or direct HTTPS image…")} onkeydown={(event) => { if (event.key === "Enter") reviewPastedUrl(); }}/>
        <button onclick={reviewPastedUrl} disabled={!pasted.trim() || savingId !== null || busy || resolvingPublicPage || openingPublic}><Search size={15}/>{resolvingPublicPage ? tr(lang,"Lecture…","Reading…") : tr(lang,"Aperçu", "Preview")}</button>
      </div>
      {#if previewUrl}
        <div class="sgdb-manual-preview" use:motionEntrance>
          <div class="sgdb-manual-preview-picture">{#key previewUrl}<img src={previewUrl} referrerpolicy="no-referrer" alt={tr(lang, "Aperçu de la jaquette", "Artwork preview")} onerror={() => (previewFailed = true)} onload={() => (previewFailed = false)}/>{/key}</div>
          <div class="sgdb-manual-preview-details">
            <strong>{tr(lang, "Votre jaquette sélectionnée", "Your selected cover")}</strong>
            <small>{tr(lang, "GameDraw vérifiera le fichier avant de l’enregistrer localement.", "GameDraw validates the image before saving it locally.")}</small>
            {#if previewFailed}<small class="sgdb-preview-warning">{tr(lang, "Aperçu indisponible ; l’import peut fonctionner si le serveur autorise le téléchargement.", "Preview unavailable; import may still work if the server allows downloading.")}</small>{/if}
            <button class="sgdb-primary gd-glossy-primary" onclick={applyPastedUrl} disabled={savingId !== null || busy || resolvingPublicPage || openingPublic}><Check size={16}/>{tr(lang,"Utiliser cette jaquette", "Use this cover")}</button>
          </div>
        </div>
      {/if}
      {#if source === "igdb"}<small>{tr(lang,"Sans jeton : ouvre IGDB puis importe une image locale ou une URL directe.","Without a token: open IGDB then import a local file or direct image URL.")}</small>{:else}<small>{tr(lang,"Sans clé : cherche sur Steam ou ouvre les résultats SteamGridDB. Copie le lien public d'une jaquette (/grid/12345) dans ce champ : GameDraw tente d'en retrouver son image. Si le site ne l'expose pas, copie l'adresse directe de l'image ou choisis un fichier. La galerie intégrée SteamGridDB demande une clé API.","Without a key: search Steam or browse SteamGridDB's public results. Paste an artwork page link (/grid/12345): GameDraw tries to resolve its public image. If unavailable, paste a direct image link or import a file. The built-in SteamGridDB gallery requires an API key.")}</small>{/if}
      </div>
    </details>
  </section>
</dialog>

<style>
  .sgdb-artwork.chosen { outline:2px solid var(--accent); outline-offset:2px; }
  .sgdb-artwork .sgdb-select-art { padding:0; border:0; width:100%; min-width:0; display:block; cursor:pointer; }
  .sgdb-artwork .sgdb-select-art:focus-visible { outline:2px solid var(--accent); outline-offset:2px; }
  .sgdb-pin-summary { display:flex; flex-wrap:wrap; align-items:center; justify-content:space-between; gap:8px; border:1px solid var(--border); border-radius:9px; padding:8px 10px; margin-bottom:10px; font-size:.82rem; overflow-wrap:anywhere; }
  .sgdb-pin-summary span { flex:1 1 160px; }

  .sgdb-dialog { position: fixed; inset:0; width:min(1040px, calc(100vw - 20px)); max-width:none; height:min(810px, calc(100dvh - 18px)); max-height:none; margin:auto; padding:0; border:0; border-radius:20px; background:transparent; color:var(--text); overflow:hidden; box-shadow:0 32px 100px rgba(0,0,0,.6); }
  .sgdb-dialog::backdrop { background:rgba(3,9,22,.85); }
  .sgdb-panel { width:100%; height:100%; min-width:0; min-height:0; overflow:hidden; display:flex; flex-direction:column; border:1px solid color-mix(in srgb, var(--accent) 42%, var(--border)); border-radius:20px; background:var(--card); color:var(--text); }
  .sgdb-head { flex:none; display:flex; gap:20px; justify-content:space-between; padding: 14px 20px 10px; background: linear-gradient(110deg, color-mix(in srgb, var(--accent) 16%, transparent), transparent 75%); }
  .sgdb-head h2 { font-family:var(--font-display); font-size:1.4rem; display:flex; align-items:center; gap:10px; margin:4px 0; }
  .sgdb-head p { color:var(--muted); margin:0; font-size:.84rem; }
  .sgdb-eyebrow { font-size:.65rem; letter-spacing:.16em; color:var(--accent); font-weight:800; }
  .sgdb-close { flex:none; position:sticky; top:0; align-self:start; border-radius:11px; border:1px solid var(--border); background:var(--input); color:var(--text); padding:8px; cursor:pointer; }
  .sgdb-controls { flex:none; padding: 9px 20px; display:grid; gap:7px; }
  .sgdb-controls label { font-size:.77rem; font-weight:700; color:var(--muted); }
  .sgdb-active-source { margin-inline-start:8px; color:var(--muted); font-size:.75rem; font-weight:500; }
  .sgdb-source-selector { display:flex; gap:8px; flex-wrap:wrap; margin:8px 0 12px; }
  .sgdb-source-selector button { padding:9px 13px; border:1px solid var(--border); border-radius:10px; cursor:pointer; background:var(--input); color:var(--muted); font-weight:700; font-size:.83rem; }
  .sgdb-source-selector button, .sgdb-actions button, .sgdb-search button, .sgdb-paste button, .sgdb-games button, .sgdb-artwork, .sgdb-public-game { transition:border-color var(--ui-fast) ease, background-color var(--ui-fast) ease, color var(--ui-fast) ease; }
  .sgdb-source-selector button:hover:not(:disabled), .sgdb-actions button:hover:not(:disabled), .sgdb-public-game:hover { border-color:var(--accent); }
  .sgdb-source-selector button.active { color:var(--text); background:color-mix(in srgb,var(--accent) 18%,var(--input)); border-color:var(--accent); box-shadow:0 0 0 1px color-mix(in srgb,var(--accent) 20%,transparent); }
  .sgdb-search, .sgdb-paste { display:flex; gap:9px; }
  .sgdb-search input, .sgdb-paste input { min-width:0; flex:1; background:var(--input); color:var(--text); border:1px solid var(--border); border-radius:10px; padding:11px 13px; font:inherit; }
  button { font:inherit; }
  button:disabled { opacity:.45; cursor:not-allowed; }
  .sgdb-primary, .sgdb-actions button, .sgdb-paste button { display:flex; align-items:center; gap:7px; padding:9px 14px; border-radius:10px; cursor:pointer; color:var(--text); background:color-mix(in srgb,var(--accent) 19%,var(--input)); border:1px solid color-mix(in srgb,var(--accent) 44%,var(--border)); }
  .sgdb-primary { background:var(--accent); color:var(--on-accent); font-weight:800; }
  .sgdb-primary.gd-glossy-primary { background:var(--gd-glossy-background,var(--accent)); color:var(--on-accent); }
  .sgdb-notice, .sgdb-error { font-size:.8rem; line-height:1.5; display:flex; align-items:flex-start; gap:8px; padding:10px 13px; margin:0 24px 10px; border-radius:10px; }
  .sgdb-notice { background:color-mix(in srgb, var(--accent) 12%,transparent); color:var(--text); }
  .sgdb-error { background:rgba(220,66,82,.13); border:1px solid rgba(220,66,82,.35); color:var(--danger); }
  .sgdb-done { display:flex; flex-wrap:wrap; align-items:center; justify-content:space-between; gap:10px; margin:0 24px 10px; padding:12px 14px; background:color-mix(in srgb,var(--success) 15%,var(--card)); border:1px solid color-mix(in srgb,var(--success) 40%,var(--border)); border-radius:12px; }
  .sgdb-done-message { display:flex; align-items:flex-start; gap:10px; color:var(--success); font-size:.82rem; line-height:1.45; flex:1; min-width:min(210px,100%); }
  .sgdb-done-close { display:inline-flex; align-items:center; gap:7px; min-height:36px; padding:8px 12px; border:1px solid var(--accent); border-radius:9px; background:var(--accent); color:var(--on-accent); font-weight:800; cursor:pointer; }
  .sgdb-results { flex:1 1 auto; min-height:40px; overflow-y:auto; overscroll-behavior:contain; padding: 8px 24px 16px; }
  .sgdb-section-title { display:flex; align-items:center; gap:14px; padding:4px 0 12px; }
  .sgdb-back { border:1px solid var(--border); border-radius:9px; color:var(--text); background:var(--input); padding:7px 10px; display:flex; gap:5px; align-items:center; cursor:pointer; }
  .sgdb-section-title strong { font-family:var(--font-display); font-size:1.08rem; }
  .sgdb-source-explain { color:var(--muted);font-size:.78rem;line-height:1.5;margin:0 0 12px; }
  .sgdb-public-results { display:grid;grid-template-columns:repeat(auto-fill,minmax(min(150px,100%),1fr));gap:12px; }
  .sgdb-public-game {display:flex;flex-direction:column;min-width:0;gap:8px;padding:10px;border:1px solid var(--border);border-radius:12px;background:var(--input);}
  .sgdb-public-game strong {font-size:.79rem;line-height:1.4;min-height:2.8em;overflow-wrap:anywhere;}
  .sgdb-public-image {aspect-ratio:2/3;width:100%;min-width:0;border-radius:8px;overflow:hidden;}
  .sgdb-public-game button {display:flex;align-items:center;justify-content:center;gap:7px;padding:8px;background:color-mix(in srgb,var(--accent) 20%,var(--input));color:var(--text);border:1px solid var(--accent);border-radius:8px;cursor:pointer;}
  .sgdb-games { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,280px),1fr)); gap:9px; }
  .sgdb-games button { border:1px solid var(--border); border-radius:11px; background:color-mix(in srgb,var(--input) 87%,transparent); color:var(--text); padding:15px; display:flex; justify-content:space-between; gap:10px; align-items:center; cursor:pointer; text-align:left; }
  .sgdb-games button:hover,.sgdb-artwork:hover { border-color:var(--accent); }
  .sgdb-formats { display:flex; flex-wrap:wrap; gap:7px; margin-bottom:12px; }
  .sgdb-formats button { border:1px solid var(--border); border-radius:999px; background:var(--input); color:var(--muted); padding:8px 12px; cursor:pointer; }
  .sgdb-formats button.active { background:color-mix(in srgb, var(--accent) 19%,var(--input)); color:var(--text); border-color:var(--accent); }
  .sgdb-artworks { display:grid; grid-template-columns: repeat(auto-fill,minmax(130px,1fr)); gap:14px; }
  .sgdb-artwork { border:1px solid var(--border); border-radius:13px; padding:9px; display:flex; flex-direction:column; gap:8px; background:color-mix(in srgb,var(--input) 80%,transparent); min-width:0; }
  .sgdb-preview { aspect-ratio:2/3; background:var(--input); border-radius:8px; overflow:hidden; }
  .sgdb-preview.landscape { aspect-ratio: 2.1; } .sgdb-preview.square { aspect-ratio:1; }
  .sgdb-preview :global(img) { width:100%; height:100%; object-fit:contain; }
  .sgdb-author { font-size:.69rem; color:var(--muted); overflow:hidden; white-space:nowrap; text-overflow:ellipsis; }
  .sgdb-artwork button { display:flex; align-items:center; justify-content:center; gap:5px; border:1px solid color-mix(in srgb,var(--accent) 45%,var(--border)); color:var(--text); background:color-mix(in srgb,var(--accent) 18%,var(--input)); padding:7px; border-radius:8px; cursor:pointer; }
  .sgdb-pagination { display:flex; justify-content:center; align-items:center; gap:15px; margin:15px 0 0; font-size:.8rem; }
  .sgdb-pagination button { display:flex; align-items:center; gap:4px; background:var(--input); color:var(--text); border:1px solid var(--border); border-radius:8px; padding:7px; cursor:pointer; }
  .sgdb-gallery-retry { display:flex; flex-wrap:wrap; align-items:center; gap:10px; padding:16px 0; color:var(--muted); font-size:.84rem; }
  .sgdb-gallery-retry p { margin:0; }
  .sgdb-empty { display:flex; justify-content:center; align-items:center; gap:8px; padding:20px; margin:0; text-align:center; font-size:.84rem; color:var(--muted); }
  .sgdb-manual { flex:none; max-height:37%; overflow-y:auto; overscroll-behavior:contain; border-top:1px solid var(--border); background:color-mix(in srgb,var(--input) 48%,transparent); padding:14px 24px 17px; display:grid; gap:9px; }
  .sgdb-manual-focused { max-height:min(54%,460px); }
  .sgdb-manual-preview { display:grid; grid-template-columns:minmax(85px,125px) 1fr; gap:14px; padding:12px; background:color-mix(in srgb,var(--accent) 9%,var(--card)); border:1px solid color-mix(in srgb,var(--accent) 32%,var(--border)); border-radius:12px; }
  .sgdb-manual-preview-picture { aspect-ratio:2/3; min-width:0; border-radius:8px; background:var(--input); overflow:hidden; }
  .sgdb-manual-preview-picture img { width:100%; height:100%; object-fit:contain; }
  .sgdb-manual-preview-details { display:flex; flex-direction:column; align-items:start; justify-content:center; gap:8px; min-width:0; }
  .sgdb-manual-preview-details strong { font-size:.88rem; }
  .sgdb-manual-preview-details .sgdb-preview-warning { color:var(--danger); }
  .sgdb-manual small { font-size:.7rem; line-height:1.45; color:var(--muted); }
  .sgdb-actions { display:flex; flex-wrap:wrap; gap:9px; }
  .sgdb-webstatus { margin:0; font-size:.77rem; line-height:1.45; color:var(--success); overflow-wrap:anywhere; }
  .sgdb-paste button { white-space:nowrap; }
  @keyframes sgdb-spin {to { transform:rotate(360deg);}} .sgdb-panel :global(.sgdb-spin) {animation:sgdb-spin 1s linear infinite;}
  @media (max-height:620px) { .sgdb-panel { overflow-y:auto; overscroll-behavior:contain; } .sgdb-results { flex:0 0 auto; max-height:35dvh; min-height:90px; } .sgdb-manual { max-height:none; overflow:visible; } }
  @media (max-width:400px) { .sgdb-manual-preview { grid-template-columns:78px 1fr; gap:8px; padding:8px; } .sgdb-manual-preview .sgdb-primary { font-size:.73rem; } }
  @media (max-width:620px) { .sgdb-dialog { width:calc(100vw - 12px); height:calc(100dvh - 12px); border-radius:12px; } .sgdb-panel { border-radius:12px; } .sgdb-head h2 { font-size:1.13rem; } .sgdb-head p { font-size:.74rem; } .sgdb-manual { max-height:45%; } .sgdb-head,.sgdb-controls,.sgdb-results,.sgdb-manual { padding-left:13px; padding-right:13px; } .sgdb-search,.sgdb-paste { flex-wrap:wrap; } .sgdb-search input,.sgdb-paste input { flex-basis:100%; } .sgdb-notice,.sgdb-error { margin-left:13px; margin-right:13px; } }

  /* T8L — artwork studio shell, recessed inputs and source rails */
  .sgdb-panel { background:var(--gd-material-panel,var(--card)); color:var(--studio-text,var(--text)); box-shadow:var(--gd-material-depth,inset 0 1px color-mix(in srgb,var(--text) 16%,transparent)); }
  .sgdb-dialog::backdrop { background:#0009; }
  .sgdb-head { background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); border-bottom:1px solid var(--border); }
  .sgdb-head > div { min-width:0; overflow-wrap:anywhere; }
  .sgdb-head p,.sgdb-controls label,.sgdb-source-explain,.sgdb-author,.sgdb-empty,.sgdb-manual small { color:var(--studio-muted,var(--muted)); }
  .sgdb-eyebrow { color:var(--studio-ink,var(--accent)); }
  .sgdb-search input,.sgdb-paste input { color:var(--studio-text,var(--text)); border-color:var(--studio-outline,var(--accent)); box-shadow:inset 0 2px 5px var(--studio-shadow,#0002); min-height:42px; transition:border-color 150ms ease; }
  .sgdb-search input::placeholder,.sgdb-paste input::placeholder { color:var(--studio-muted,var(--muted)); opacity:1; }
  .sgdb-source-selector button,.sgdb-formats button { color:var(--studio-text,var(--text)); min-width:0; overflow-wrap:anywhere; box-shadow:inset 0 1px color-mix(in srgb,var(--text) 12%,transparent); }
  .sgdb-source-selector button.active,.sgdb-formats button.active { background:var(--input); color:var(--studio-text,var(--text)); border-color:var(--studio-outline,var(--accent)); box-shadow:inset 3px 0 var(--studio-outline,var(--accent)); }
  .sgdb-artwork,.sgdb-public-game { background:var(--input); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 12%,transparent),0 3px 9px var(--studio-shadow,#0002); }
  .sgdb-manual { background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); }
  .sgdb-panel button { min-width:0; max-width:100%; overflow-wrap:anywhere; }
  .sgdb-paste button { white-space:normal; }
  .sgdb-artworks { grid-template-columns:repeat(auto-fill,minmax(min(130px,100%),1fr)); }
  .sgdb-panel :is(button,input):focus-visible { outline:2px solid var(--studio-outline,var(--accent)); outline-offset:2px; }
  .sgdb-panel button:disabled { opacity:1; background:var(--input); color:var(--studio-muted,var(--muted)); border:1px dashed var(--studio-outline,var(--accent)); box-shadow:none; }
  @media (prefers-reduced-motion: reduce), (forced-colors: active) { .sgdb-panel :is(button,input),.sgdb-artwork,.sgdb-public-game { transition:none; } .sgdb-panel :global(.sgdb-spin) { animation:none; } }
  @media (forced-colors: active) { .sgdb-panel,.sgdb-head,.sgdb-artwork,.sgdb-public-game,.sgdb-manual,.sgdb-panel :is(button,input) { border:1px solid ButtonText; box-shadow:none; } .sgdb-source-selector button.active,.sgdb-formats button.active { border:2px solid Highlight; box-shadow:none; } .sgdb-panel :is(button,input):focus-visible { outline:2px dashed Highlight; } .sgdb-panel button:disabled { color:GrayText; border:1px dashed GrayText; } }


  /* A05: combined narrow/short viewport; later narrow rule must not reintroduce a nested height cap. */
  @media (max-height:620px) { .sgdb-manual { max-height:none; overflow:visible; } }
  @media (min-width:1500px) and (min-height:760px) { .sgdb-dialog { width:min(1320px,calc(100vw - 32px)); height:min(960px,calc(100dvh - 32px)); } }

  .igdb-credentials { min-width:0; border:1px solid var(--border); border-radius:10px; padding:10px; margin-bottom:12px; background:var(--input); }
  .igdb-credentials summary { cursor:pointer; font-weight:650; overflow-wrap:anywhere; }
  .igdb-fields { display:grid; gap:7px; padding-top:10px; }
  .igdb-fields label,.igdb-fields p { color:var(--muted); font-size:.8rem; margin:0; }
  .igdb-fields input { min-width:0; width:100%; padding:8px; border:1px solid var(--border); color:var(--text); background:var(--card); border-radius:8px; }
  .igdb-preview :global(img) { object-fit:contain; }
  /* Q77 — search results take priority; manual tools remain keyboard-accessible. */
  .sgdb-manual { display:block; }
  .sgdb-manual > summary { cursor:pointer; font-weight:700; font-size:.86rem; padding:3px 0; }
  .sgdb-manual > summary:focus-visible { outline:2px solid var(--accent); outline-offset:3px; }
  .sgdb-manual-body { display:grid; gap:9px; padding-top:12px; min-width:0; }
  .sgdb-manual:not([open]) { max-height:none; overflow:visible; }
  @media(forced-colors:active) { .sgdb-manual > summary:focus-visible { outline-color:Highlight; } }
  /* Q78 — format-aware gallery, no image zoom or extra bitmap layers. */
  .sgdb-dialog { width:min(1200px,calc(100vw - 24px)); height:min(860px,calc(100dvh - 24px)); }
  .sgdb-controls { gap:8px; padding-block:10px; }
  .sgdb-source-selector { margin:0; gap:6px; }
  .sgdb-controls .sgdb-notice { margin:0; padding:7px 10px; overflow-wrap:anywhere; }
  .sgdb-section-title { flex-wrap:wrap; justify-content:space-between; gap:8px; }
  .sgdb-section-title strong { min-width:0; overflow-wrap:anywhere; }
  .sgdb-result-count { font-size:.75rem; color:var(--studio-muted,var(--muted)); }
  .sgdb-public-results,.sgdb-artworks { grid-template-columns:repeat(auto-fill,minmax(min(158px,100%),1fr)); align-items:stretch; gap:12px; }
  .sgdb-artworks[data-format="landscape"] { grid-template-columns:repeat(auto-fill,minmax(min(260px,100%),1fr)); }
  .sgdb-artworks[data-format="square"] { grid-template-columns:repeat(auto-fill,minmax(min(180px,100%),1fr)); }
  .sgdb-public-game,.sgdb-artwork { padding:8px; gap:8px; }
  .sgdb-public-game strong { font-size:.85rem; line-height:1.35; min-height:2.7em; }
  .sgdb-public-game button,.sgdb-artwork button { margin-top:auto; min-height:38px; }
  .sgdb-public-image,.sgdb-preview { background:var(--card); }
  .sgdb-pagination { flex-wrap:wrap; gap:8px; }
  .sgdb-results { scrollbar-gutter:stable; min-width:0; }
  @media(min-width:1500px) and (min-height:760px) { .sgdb-dialog { width:min(1400px,calc(100vw - 32px)); height:min(960px,calc(100dvh - 32px)); } }
  @media(max-width:620px) { .sgdb-dialog { width:calc(100vw - 12px); height:calc(100dvh - 12px); } .sgdb-public-results,.sgdb-artworks { grid-template-columns:repeat(auto-fill,minmax(min(118px,100%),1fr)); gap:8px; } .sgdb-artworks[data-format="landscape"] { grid-template-columns:repeat(auto-fill,minmax(min(210px,100%),1fr)); } .sgdb-artworks[data-format="square"] { grid-template-columns:repeat(auto-fill,minmax(min(140px,100%),1fr)); } .sgdb-head p { display:none; } .sgdb-search button { flex:1 1 auto; justify-content:center; } }
  @media(max-height:620px) { .sgdb-panel { overflow-y:auto; } .sgdb-results { flex:0 0 auto; max-height:none; min-height:90px; overflow:visible; scrollbar-gutter:auto; } .sgdb-manual { max-height:none; overflow:visible; } }
  @media(forced-colors:active) { .sgdb-public-image,.sgdb-preview { background:Canvas; border:1px solid CanvasText; } .sgdb-result-count { color:CanvasText; } }
</style>

