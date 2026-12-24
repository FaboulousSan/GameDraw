import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { createDownloadController, type DownloadEvent } from "./update-download";
export const updateDownloadState = createDownloadController({
  listen: handler => listen<DownloadEvent>("gamedraw:update-download-progress", event => handler(event.payload)),
  download: ({repository, tag, assetName, digest, size, channel}, requestId) => invoke<string>("github_release_download", {repository, tag, assetName, expectedDigest: digest, expectedSize: size, channel, requestId}),
});
import type { BackupInspection } from "./backup-inspection";
import type { RecoveryReport } from "./recovery-report";
import type { AppConfig, Badges, DrawSession, GameLibrary, Historique, Platform } from "./types";
import { migrate } from "./migrations";
import { WriteQueue, jsonSnapshot } from "./write-queue.mjs";
import { createCoverReadPool, bindCoverReadVisibility } from "./cover-read-pool.mjs";
import { enqueueDrawCommit } from "./draw-commit.mjs";

const writes = new WriteQueue();
const coverReads = createCoverReadPool(path => invoke<string>("read_cover_data_url", { path }));
export const coverReadDiagnostics = () => coverReads.diagnostics();
export const installCoverReadVisibility = (doc: Document) => bindCoverReadVisibility(coverReads, doc);
export const persistenceStatus = () => writes.status();
export const closePersistenceStatus = () => writes.closeStatus();
export const registerCloseListener = () => invoke<boolean>("register_close_listener");
export const finishWindowClose = (quit: boolean, failedSaves: string[], sealed: boolean) =>
  writes.whenClosing(() => invoke<void>("finish_window_close", { quit }), failedSaves, sealed);
export const checkPersistence = () => writes.check();
export const updateHandoffReserved = () => writes.reserved;
export const compositeActive = () => writes.compositeActive;
export const withComposite = <T>(task: () => Promise<T>): Promise<T> => writes.composite(async () => {
  await invoke<void>("begin_composite_operation");
  try { return await task(); }
  finally { await invoke<void>("end_composite_operation"); }
});
// The single native import command takes an exclusive gate itself, unlike
// the shared native lease used by multi-command composites.
export const withArchiveImport = <T>(task: () => Promise<T>): Promise<T> => writes.composite(task);
export const testUpdateHandoff = () => writes.whenIdle(() => invoke<void>("probe_update_handoff"));
export const installQualifiedUpdate = (request: { path: string; tag: string; assetName: string; expectedDigest: string; expectedSize: number }) =>
  writes.whenHandoff(async () => {
    await invoke<void>("install_cached_qualified_update", request);
    return { status: "exitRequested" as const };
  });
// Strict update reservation: unlike normal close, no recovery override.
export const finishPortableHandoff = (request: { tag: string; assetName: string; expectedDigest: string; expectedSize: number }) =>
  writes.whenHandoff(() => invoke<{status: "exitRequested"} | {status: "rejected"; message: string}>("finish_signed_portable_handoff", request));
export const nativePersistenceStatus = () => invoke<{ active: number; exclusive: boolean; sealed: boolean }>("native_persistence_status");
function save<T>(key: string, command: string, args: Record<string, unknown>): Promise<T> {
  try {
    const snapshot = jsonSnapshot(args);
    return writes.run(() => invoke<T>(command, snapshot), key);
  } catch (error) {
    return writes.run<T>(() => Promise.reject(error), key);
  }
}
function ordered<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  return writes.run(() => invoke<T>(command, args));
}

// Fine couche au-dessus de `invoke` : noms de commandes Rust centralisés,
// signatures typées, et TOUTE lecture disque passe par migrate() pour
// garantir que l'app ne manipule que des données au schéma courant.
//
// Le backend Rust ne fait plus que de l'I/O disque (load/save) — la logique
// de tirage vit côté TS dans draw.ts.

export type WindowsNotificationStatus = "installed" | "portable-ready" | "portable-unregistered" | "development" | "unsupported";

export type WindowsNotificationPolicy = "enabled" | "blocked-app" | "blocked-user" | "blocked-policy" | "blocked-manifest" | "unknown" | "not-ready";

export const api = {
  windowsNotificationStatus: () => invoke<WindowsNotificationStatus>("windows_notification_status"),
  windowsNotificationPolicy: () => invoke<WindowsNotificationPolicy>("windows_notification_policy"),
  windowsNotificationOpenSettings: () => invoke<void>("windows_notification_open_settings"),
  windowsNotificationConfigure: (enable: boolean) => invoke<WindowsNotificationStatus>("windows_notification_configure", { enable }),
  windowsNotificationSend: (title: string, body: string) => invoke<void>("windows_notification_send", { title, body }),
  updateExecutablePath: () => invoke<string>("update_executable_path"),
  updateRuntimeEdition: () => invoke<import("./github-updates").RuntimeEdition>("update_runtime_edition"),
  githubDownloadMatches: (path: string, digest: string, size: number) => invoke<boolean>("github_download_matches", { path, digest, size }),
  githubReleaseCheck: (repository: string, channel: "stable" | "beta", currentVersion: string): Promise<GithubRelease | null> =>
    invoke("github_release_check", { repository, channel, currentVersion }),
  githubReleaseDownload: updateDownloadState.start,
  configExists: () => ordered<boolean>("config_exists"),
  loadConfig: async (): Promise<AppConfig> =>
    migrate<AppConfig>("config", await ordered<unknown>("load_config")),
  saveConfig: (config: AppConfig) => save<void>("config", "save_config", { config }),

  listPlatforms: () => ordered<Platform[]>("list_platforms"),
  savePlatforms: (platforms: Platform[]) => save<void>("platforms", "save_platforms", { platforms }),

  loadGames: async (platformId: string): Promise<GameLibrary> =>
    migrate<GameLibrary>("library", await ordered<unknown>("load_games", { platformId })),
  saveGames: (library: GameLibrary) => save<void>(`library:${library.platformId}`, "save_games", { library }),

  // One queue entry; the native gate and redo journal protect all three files.
  commitDraw: (library: GameLibrary, session: DrawSession, historique: Historique) =>
    enqueueDrawCommit(writes, transaction => invoke<void>("commit_draw", { transaction }), library, session, historique),

  loadSession: async (): Promise<DrawSession> =>
    migrate<DrawSession>("session", await ordered<unknown>("load_session")),
  saveSession: (session: DrawSession) => save<void>("session", "save_session", { session }),

  loadHistorique: async (): Promise<Historique> =>
    migrate<Historique>("historique", await ordered<unknown>("load_historique")),
  saveHistorique: (historique: Historique) => save<void>("historique", "save_historique", { historique }),

  loadBadges: async (): Promise<Badges> => migrate<Badges>("badges", await ordered<unknown>("load_badges")),
  saveBadges: (badges: Badges) => save<void>("badges", "save_badges", { badges }),

  /** Journalise un message dans error.log (même fichier que le backend). */
  logError: (message: string) => invoke<void>("log_error", { message }),

  /** Recherche RAWG — entièrement côté Rust (reqwest), jamais un fetch()
   * frontend, pour ne pas avoir à autoriser api.rawg.io dans la CSP. */
  rawgSearch: (apiKey: string, query: string) => invoke<RawgGame[]>("rawg_search", { apiKey, query }),
  /** Télécharge une jaquette RAWG et la copie dans le dossier de données ;
   * retourne le chemin local (jamais l'URL distante gardée telle quelle). */
  downloadCover: (platformId: string, gameId: string, url: string) =>
    ordered<string>("download_cover", { platformId, gameId, url }),
  /** Copie un fichier local choisi via le sélecteur de fichier dans le
   * dossier de données ; retourne le chemin copié. */
  readCoverDataUrl: (path: string, signal?: AbortSignal) => coverReads.read(path, signal),
  saveLocalCover: (platformId: string, gameId: string, sourcePath: string) =>
    ordered<string>("save_local_cover", { platformId, gameId, sourcePath }),
  /** Image copiée par l'utilisateur (sans automatisation ni scraping de site). */
  saveClipboardCover: (platformId: string, gameId: string, imageBase64: string) =>
    ordered<string>("save_clipboard_cover", { platformId, gameId, imageBase64 }),

  /** Import Steam — entièrement côté Rust, même principe que RAWG. */
  steamOwnedGames: (apiKey: string, steamId: string) =>
    invoke<SteamGame[]>("steam_owned_games", { apiKey, steamId }),

  /** Export d'une bibliothèque (jeux + jaquettes) en .zip portable. */
  exportLibraryZip: (platformId: string, destPath: string) =>
    writes.backup(() => invoke<void>("export_library_zip", { platformId, destPath })),
  /** Native commit returns the entire persisted library, not a second save. */
  importLibraryZip: (platformId: string, sourcePath: string, apply: (library: GameLibrary) => void) =>
    writes.importArchive(() => invoke<{status: "committed"; result: {library: GameLibrary; added: number; ignored: number}} | {status: "rejected"; message: string}>("import_library_zip", { platformId, sourcePath }), result => {
      const library = migrate<GameLibrary>("library", result.library);
      if (library.platformId !== platformId || !Array.isArray(library.jeux) || !Number.isSafeInteger(result.added) || !Number.isSafeInteger(result.ignored) || result.added < 0 || result.ignored < 0) throw new Error("Résultat d’import incohérent ; redémarre GameDraw.");
      apply(library);
      return { added: result.added, ignored: result.ignored };
    }),

  /** Lit un fichier texte choisi par l'utilisateur (import CSV) — en Rust,
   * pas via le plugin fs JS (évite un scope de permission supplémentaire). */
  readTextFile: (path: string) => invoke<string>("read_text_file", { path }),

  /** Sauvegarde COMPLÈTE du dossier de données (config, plateformes, toutes
   * les bibliothèques + jaquettes, historique, session) — contrairement à
   * exportLibraryZip qui ne fait qu'une plateforme. `password` optionnel
   * (chiffrement AES-256 si renseigné). */
  /** IRRÉVERSIBLE — efface toutes les données. Double confirmation exigée
   * côté appelant avant d'appeler ceci. */
  effacerToutesDonnees: () => writes.replaceAndSeal(() => invoke<void>("effacer_toutes_donnees"), true),

  inspectLibraryRecovery: () => writes.backup(() => invoke<RecoveryReport>("inspect_library_recovery")),

  inspectBackup: (sourcePath: string, password?: string) => writes.backup(() => invoke<BackupInspection>("inspect_backup", { sourcePath, password: password || null })),

  exportBackup: (destPath: string, password?: string) => writes.backup(() => invoke<void>("export_backup", { destPath, password: password || null })),
  /** Restauration par staging ; les données précédentes restent en copie
   * à côté du dossier actif. Un redémarrage est requis après réussite. */
  importBackup: (sourcePath: string, password?: string) => writes.replaceAndSeal(() => invoke<string>("import_backup", { sourcePath, password: password || null }),
    async () => (await invoke<boolean>("can_resume_after_restore_error")) !== true),
  quitAfterRestore: () => invoke<void>("quitter_apres_restauration"),

  /** Recherche de jaquette SANS clé API (endpoint public Steam Store,
   * aucune inscription requise) — alternative à rawgSearch pour qui ne
   * veut pas créer de compte. Ne couvre que les jeux présents sur Steam. */
  steamStoreSearch: (query: string) => invoke<RawgGame[]>("steam_store_search", { query }),
  /** Jaquette Steam officielle sans clé, meilleure variante disponible ; erreur explicite si absente. */
  downloadSteamCover: (platformId: string, gameId: string, steamAppId: number) =>
    ordered<string>("download_steam_cover", { platformId, gameId, steamAppId }),

  /** Recherche de jaquette via SteamGridDB (clé requise) — en complément du
   * lien "fenêtre intégrée" (sans clé) proposé dans la Fiche du jeu. */
  igdbSearch: (clientId: string, accessToken: string, query: string) => invoke<RawgGame[]>("igdb_search", { clientId, accessToken, query }),
  steamgriddbSearch: (apiKey: string, query: string) => invoke<RawgGame[]>("steamgriddb_search", { apiKey, query }),

  /** HF5 — SteamGridDB : recherche de jeux puis galerie paginée, sans WebView tierce. */
  steamgriddbOpenedGridPage: () => invoke<string>("steamgriddb_opened_grid_page"),
  steamgriddbPublicGridImage: (pageUrl: string) => invoke<string>("steamgriddb_public_grid_image", { pageUrl }),
  steamgriddbGames: (apiKey: string, query: string) => invoke<SteamGridGame[]>("steamgriddb_games", { apiKey, query }),
  steamgriddbArtworks: (apiKey: string, gameId: number, format: SteamGridFormat, page: number) =>
    invoke<SteamGridArtworkPage>("steamgriddb_artworks", { apiKey, gameId, format, page }),

  /** Change l'icône de la fenêtre en cours d'exécution (barre des tâches/
   * barre de titre) — PAS l'icône du .exe/raccourci, figée à la compilation. */
  definirIconeFenetre: (variante: string, festiveWindow = false, festiveTray = false) => invoke<void>("definir_icone_fenetre", { variante, festiveWindow, festiveTray }),
  syncChristmasDesktop: (enabled: boolean, festive: boolean, dark: boolean) => invoke<string>("sync_christmas_desktop", { enabled, festive, dark }),
};

export interface RawgGame {
  id: number;
  nom: string;
  coverUrl: string | null;
}

export interface SteamGame {
  appid: number;
  nom: string;
}

/** HF5 — réponses de recherche et galerie SteamGridDB. */
export interface SteamGridGame { id: number; name: string; }
export type SteamGridFormat = "portrait" | "landscape" | "square";
export interface SteamGridArtwork { id: number; url: string; thumb: string; style: string | null; authorName: string | null; }
export interface SteamGridArtworkPage { images: SteamGridArtwork[]; page: number; total: number; }

/** Métadonnées GitHub Releases contrôlées par le backend Rust. */
export interface GithubReleaseAsset { name: string; size: number; digest?: string | null; }
export interface GithubRelease {
  version: string;
  tag: string;
  title: string;
  notes: string;
  htmlUrl: string;
  publishedAt: string | null;
  assets: GithubReleaseAsset[];
}
