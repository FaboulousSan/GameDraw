mod backup_restore;
mod data;
mod cover_utils;
mod library_archive;
mod steam_assets;
mod steam_portrait;
mod steamgriddb_public;
mod igdb;
mod github_updates;
mod persistence_guard;
mod update_receipt;
mod draw_transaction;
mod recovery_center;
mod windows_notifications;
mod performance_monitor;
mod christmas_desktop;
mod windows_startup;
mod window_close_bridge;
#[cfg(windows)]
mod window_placement;
#[cfg(windows)]
mod windows_instance_activation;

use data::{AppConfig, Badges, DrawSession, GameLibrary, Historique, Platform};
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, Manager, WindowEvent};

fn data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().app_data_dir().map_err(|e| e.to_string())
}

// The process lease is acquired before recovery; the gate covers native data commands.
fn data_operation(app: &AppHandle) -> Result<persistence_guard::OperationGuard, String> {
    app.state::<persistence_guard::OperationGate>().enter()
}
fn exclusive_data_operation(app: &AppHandle) -> Result<persistence_guard::OperationGuard, String> {
    app.state::<persistence_guard::OperationGate>().exclusive()
}
#[tauri::command]
fn native_persistence_status(app: AppHandle) -> Result<persistence_guard::NativeStatus, String> {
    // Snapshot only, not an installation permit.
    app.state::<persistence_guard::OperationGate>().status()
}

// T2C5: lease spans multiple IPC commands, including intervals between image and JSON.
#[tauri::command]
fn begin_composite_operation(app: AppHandle) -> Result<(), String> {
    app.state::<persistence_guard::CompositeLease>().begin(&app.state::<persistence_guard::OperationGate>())
}
#[tauri::command]
fn end_composite_operation(app: AppHandle) -> Result<(), String> {
    app.state::<persistence_guard::CompositeLease>().end()
}

// T2C4: acquire an exclusive reservation, not merely a status snapshot.
fn reserve_update_handoff(app: &AppHandle) -> Result<persistence_guard::OperationGuard, String> {
    let guard = exclusive_data_operation(app)?;
    let dir = data_dir(app)?;
    // Use the no-follow recovery check also used after a failed restore.
    if !backup_restore::can_resume(&dir)? { return Err("Données ou récupération à vérifier avant mise à jour.".into()); }
    let session: DrawSession = data::read_json_or_default(&data::session_path(&dir))?;
    if let Some(end) = session.ends_at {
        let end = chrono::DateTime::parse_from_rfc3339(&end).map_err(|_| "Date de session invalide ; vérifier les données.")?;
        if end > chrono::Utc::now() { return Err("Session de jeu active : attendre sa fin.".into()); }
    }
    Ok(guard)
}
#[tauri::command]
fn probe_update_handoff(app: AppHandle) -> Result<(), String> {
    let _reservation = reserve_update_handoff(&app)?;
    Ok(()) // rehearsal only; reservation released on return
}

// Read-only observation. No execution, no periodic check, no success claim.
#[tauri::command]
async fn last_update_observation(app: AppHandle) -> Result<Option<update_receipt::Observation>, String> {
    let operation = data_operation(&app)?;
    let root = data_dir(&app)?;
    let current_version = app.package_info().version.to_string();
    let edition = github_updates::update_runtime_edition().to_owned();
    let exe = std::env::current_exe().ok();
    tauri::async_runtime::spawn_blocking(move || {
        let _operation = operation;
        Ok::<_, String>(update_receipt::read(&root)?.map(|receipt| update_receipt::observe(receipt, current_version, edition, exe.as_deref())))
    }).await.map_err(|e| e.to_string())?
}

/// Journalise le résultat d'une commande dans error.log s'il s'agit d'une
/// erreur, puis le laisse passer tel quel vers l'appelant. Best-effort :
/// si le journal lui-même échoue à s'écrire, on ne fait pas planter la
/// commande d'origine pour autant.
fn logged<T>(app: &AppHandle, label: &str, result: Result<T, String>) -> Result<T, String> {
    if let Err(ref e) = result {
        // Logging must not recreate the root while a restore is moving it.
        if let Ok(_log_operation) = data_operation(app) {
            if let Ok(dir) = data_dir(app) {
                let _ = data::append_error_log(&dir, &format!("[{label}] {e}"));
            }
        } else { eprintln!("[GameDraw] [{label}] {e}"); }
    }
    result
}

#[tauri::command]
fn config_exists(app: AppHandle) -> Result<bool, String> {
    let _operation = data_operation(&app)?;
    let dir = data_dir(&app)?;
    Ok(data::config_path(&dir).exists())
}

#[tauri::command]
fn load_config(app: AppHandle) -> Result<AppConfig, String> {
    let _operation = data_operation(&app)?;
    let dir = data_dir(&app)?;
    logged(&app, "load_config", data::read_json_or_default(&data::config_path(&dir)))
}

#[tauri::command]
fn save_config(app: AppHandle, config: AppConfig) -> Result<(), String> {
    let _operation = data_operation(&app)?;
    let dir = data_dir(&app)?;
    logged(&app, "save_config", data::write_json(&data::config_path(&dir), &config))
}

#[tauri::command]
fn list_platforms(app: AppHandle) -> Result<Vec<Platform>, String> {
    let _operation = data_operation(&app)?;
    let dir = data_dir(&app)?;
    logged(&app, "list_platforms", data::read_json_or_default(&data::platforms_path(&dir)))
}

#[tauri::command]
fn save_platforms(app: AppHandle, platforms: Vec<Platform>) -> Result<(), String> {
    let _operation = data_operation(&app)?;
    let dir = data_dir(&app)?;
    logged(&app, "save_platforms", data::write_json(&data::platforms_path(&dir), &platforms))
}

#[tauri::command]
fn load_games(app: AppHandle, platform_id: String) -> Result<GameLibrary, String> {
    let _operation = data_operation(&app)?;
    let dir = data_dir(&app)?;
    cover_utils::safe_id(&platform_id)?;
    let path = data::games_path(&dir, &platform_id);
    if !path.exists() {
        return Ok(GameLibrary {
            schema_version: data::SCHEMA_VERSION,
            platform_id,
            jeux: vec![],
        });
    }
    logged(&app, "load_games", data::read_json_or_default(&path))
}

#[tauri::command]
fn save_games(app: AppHandle, library: GameLibrary) -> Result<(), String> {
    let _operation = data_operation(&app)?;
    let dir = data_dir(&app)?;
    cover_utils::safe_id(&library.platform_id)?;
    let path = data::games_path(&dir, &library.platform_id);
    logged(&app, "save_games", data::write_json(&path, &library))
}

// One native transaction, no other data operation may interleave.
#[tauri::command]
async fn commit_draw(app: AppHandle, transaction: draw_transaction::DrawTransaction) -> Result<(), String> {
    let reservation = exclusive_data_operation(&app)?;
    let root = data_dir(&app)?;
    transaction.validate()?;
    // Keep the reservation alive across disk syncs, off the UI thread.
    tauri::async_runtime::spawn_blocking(move || {
        if let Err(error) = draw_transaction::commit(&root, &transaction) {
            // If a committed journal may exist, prevent all subsequent access by
            // this renderer. Startup recovery owns the next attempt.
            if !matches!(draw_transaction::pending(&root), Ok(false)) {
                reservation.seal()?;
                return Err(format!("Tirage à récupérer : ferme et redémarre GameDraw. {error}"));
            }
            return Err(error);
        }
        Ok(())
    }).await.map_err(|e| format!("Tâche de tirage interrompue : {e}"))?
}

#[tauri::command]
fn load_session(app: AppHandle) -> Result<DrawSession, String> {
    let _operation = data_operation(&app)?;
    let dir = data_dir(&app)?;
    logged(&app, "load_session", data::read_json_or_default(&data::session_path(&dir)))
}

#[tauri::command]
fn save_session(app: AppHandle, session: DrawSession) -> Result<(), String> {
    let _operation = data_operation(&app)?;
    let dir = data_dir(&app)?;
    logged(&app, "save_session", data::write_json(&data::session_path(&dir), &session))
}

#[tauri::command]
fn load_historique(app: AppHandle) -> Result<Historique, String> {
    let _operation = data_operation(&app)?;
    let dir = data_dir(&app)?;
    logged(&app, "load_historique", data::read_json_or_default(&data::historique_path(&dir)))
}

#[tauri::command]
fn save_historique(app: AppHandle, historique: Historique) -> Result<(), String> {
    let _operation = data_operation(&app)?;
    let dir = data_dir(&app)?;
    logged(&app, "save_historique", data::write_json(&data::historique_path(&dir), &historique))
}

#[tauri::command]
fn load_badges(app: AppHandle) -> Result<Badges, String> {
    let _operation = data_operation(&app)?;
    let dir = data_dir(&app)?;
    logged(&app, "load_badges", data::read_json_or_default(&data::badges_path(&dir)))
}

#[tauri::command]
fn save_badges(app: AppHandle, badges: Badges) -> Result<(), String> {
    let _operation = data_operation(&app)?;
    let dir = data_dir(&app)?;
    logged(&app, "save_badges", data::write_json(&data::badges_path(&dir), &badges))
}

/// Permet au frontend de journaliser ses propres erreurs (catch JS, erreurs
/// non interceptées) dans le même error.log que le backend, avec un préfixe
/// distinct pour les repérer à la lecture.
#[tauri::command]
fn log_error(app: AppHandle, message: String) -> Result<(), String> {
    let Ok(_operation) = data_operation(&app) else { return Ok(()); };
    let dir = data_dir(&app)?;
    data::append_error_log(&dir, &format!("[frontend] {message}"))
}

// --- Branding Windows GameDraw 1.0.3 ---------------------------------------
// HF20 : les petites icones sont DESSINEES pour leur taille et non simplement
// reduites depuis l'illustration 1024px. ICO EXE multi-resolutions pour le
// ICO multiresolution pour le Bureau, PNG RGBA 256px pour la fenetre et
// sa barre des taches DPI (evite de remplacer l'icone haute resolution par
// un rendu 64px au lancement), 32px distinct pour la zone de notification.
// La taille physique de la barre des taches reste geree par Windows.
// Toutes les images sont RGBA alpha et embarquees sans fichiers runtime.
const ICONE_CLAIRE_RGBA: &[u8] = include_bytes!("../icons/icon-light-sizes/icon-light-256.png");
const ICONE_SOMBRE_RGBA: &[u8] = include_bytes!("../icons/icon-dark-sizes/icon-dark-256.png");
const ICONE_CLAIRE_TRAY_RGBA: &[u8] = include_bytes!("../icons/icon-light-sizes/icon-light-32.png");
const ICONE_SOMBRE_TRAY_RGBA: &[u8] = include_bytes!("../icons/icon-dark-sizes/icon-dark-32.png");
const ID_TRAY_GAMEDRAW: &str = "gamedraw-main";

fn image_icone_fenetre(variante: &str) -> Result<tauri::image::Image<'static>, String> {
    // Les anciens identifiants "bleu" et "v2" restent compatibles avec
    // config.json sans migration du schema (ils basculent vers la claire).
    let bytes: &[u8] = match variante { "noel-sombre" => include_bytes!("../icons/christmas/dark-256.png"), "noel-clair" => include_bytes!("../icons/christmas/light-256.png"), "sombre" => ICONE_SOMBRE_RGBA, _ => ICONE_CLAIRE_RGBA };
    tauri::image::Image::from_bytes(bytes)
        .map(|image| image.to_owned())
        .map_err(|e| format!("decodage icone RGBA : {e}"))
}

fn image_icone_tray(variante: &str) -> Result<tauri::image::Image<'static>, String> {
    let bytes: &[u8] = match variante { "noel-sombre" => include_bytes!("../icons/christmas/dark-32.png"), "noel-clair" => include_bytes!("../icons/christmas/light-32.png"), "sombre" => ICONE_SOMBRE_TRAY_RGBA, _ => ICONE_CLAIRE_TRAY_RGBA };
    tauri::image::Image::from_bytes(bytes)
        .map(|image| image.to_owned())
        .map_err(|e| format!("decodage icone tray RGBA : {e}"))
}

#[tauri::command]
fn definir_icone_fenetre(window: tauri::WebviewWindow, variante: String, festive_window: Option<bool>, festive_tray: Option<bool>) -> Result<(), String> {
    let window_variant = seasonal_variant(&variante, festive_window.unwrap_or(false));
    let tray_variant = seasonal_variant(&variante, festive_tray.unwrap_or(false));
    // La fenetre et le bouton dans la barre des taches partagent son icone.
    window
        .set_icon(image_icone_fenetre(window_variant)?)
        .map_err(|e| format!("application icone de fenetre : {e}"))?;
    // Si l'utilisateur active la reduction en barre systeme, conserver la
    // meme identite visuelle dans la zone de notification (sans recreer tray).
    if let Some(tray) = window.app_handle().tray_by_id(ID_TRAY_GAMEDRAW) {
        tray.set_icon(Some(image_icone_tray(tray_variant)?))
            .map_err(|e| format!("application icone de barre systeme : {e}"))?;
    }
    Ok(())
}

fn seasonal_variant(normal: &str, festive: bool) -> &str {
    match (normal == "sombre", festive) { (true,true) => "noel-sombre", (false,true) => "noel-clair", (true,false) => "sombre", _ => "defaut" }
}
#[cfg(test)]
#[test]
fn seasonal_icon_preserves_base_style() {
    assert_eq!(seasonal_variant("sombre", true), "noel-sombre");
    assert_eq!(seasonal_variant("defaut", true), "noel-clair");
    assert_eq!(seasonal_variant("sombre", false), "sombre");
    assert_eq!(seasonal_variant("defaut", false), "defaut");
}
fn startup_seasonal_icon(config: &AppConfig, key: &str) -> bool {
    use chrono::Datelike;
    let Some(p) = config.christmas.as_ref() else { return false; };
    let active = match p.get("mode").and_then(|v| v.as_str()) { Some("off") => false, Some("on") => true, _ => chrono::Local::now().month() == 12 };
    active && p.get(key).and_then(|v| v.as_bool()) == Some(true)
}
#[tauri::command]
async fn sync_christmas_desktop(app: AppHandle, enabled: bool, festive: bool, dark: bool) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || christmas_desktop::sync(&app, enabled, festive, dark)).await.map_err(|e| e.to_string())?
}

// --- RAWG (recherche de jaquette en ligne) — Phase 4 ------------------------
//
// Tout se fait côté Rust (reqwest), jamais via fetch() du frontend : ça évite
// d'avoir à autoriser api.rawg.io dans la CSP, et garde le webview aussi
// restreint que possible (principe déjà suivi pour le reste de l'app).

#[derive(serde::Deserialize)]
struct RawgSearchResponse {
    results: Vec<RawgGameRaw>,
}

#[derive(serde::Deserialize)]
struct RawgGameRaw {
    id: i64,
    name: String,
    background_image: Option<String>,
}

#[derive(serde::Serialize, Clone)]
pub struct RawgGame {
    pub id: i64,
    pub nom: String,
    #[serde(rename = "coverUrl")]
    pub cover_url: Option<String>,
}

#[tauri::command]
async fn rawg_search(app: AppHandle, api_key: String, query: String) -> Result<Vec<RawgGame>, String> {
    if api_key.trim().is_empty() {
        return Err("Clé API RAWG manquante.".into());
    }
    let url = format!(
        "https://api.rawg.io/api/games?key={}&search={}&page_size=8",
        data::url_encode(&api_key),
        data::url_encode(&query)
    );
    let result: Result<Vec<RawgGame>, String> = async {
        let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(20)).build().map_err(|_| "Client RAWG indisponible.")?;
        let resp = client.get(&url).send().await.map_err(|_| "Recherche RAWG impossible (réseau ou délai dépassé).")?;
        if !resp.status().is_success() {
            return Err(format!("RAWG a répondu {}", resp.status()));
        }
        let data: RawgSearchResponse = resp.json().await.map_err(|_| "Réponse RAWG illisible.")?;
        Ok(data
            .results
            .into_iter()
            .map(|g| RawgGame { id: g.id, nom: g.name, cover_url: g.background_image })
            .collect())
    }
    .await;
    logged(&app, "rawg_search", result)
}

// --- Recherche de jaquette sans clé API — endpoint public Steam -------------
// store.steampowered.com/api/storesearch n'exige aucune clé/inscription
// (utilisé par de nombreux outils tiers), contrairement à RAWG. Réutilise le
// type RawgGame comme forme de résultat commune (id/nom/coverUrl) plutôt que
// de dupliquer un type quasi identique côté TS.
// ⚠️ Endpoint non officiel/non documenté par Valve — sa forme de réponse
// exacte n'a pas pu être vérifiée avec certitude absolue (pas d'accès à un
// exemple de réponse réelle ici) ; à tester en conditions réelles.
#[derive(serde::Deserialize)]
struct SteamStoreSearchResponse {
    #[serde(default)]
    items: Vec<SteamStoreItemRaw>,
}
#[derive(serde::Deserialize)]
struct SteamStoreItemRaw {
    id: i64,
    name: String,

}

#[tauri::command]
async fn steam_store_search(app: AppHandle, query: String) -> Result<Vec<RawgGame>, String> {
    let url = format!(
        "https://store.steampowered.com/api/storesearch/?term={}&l=french&cc=FR",
        data::url_encode(&query)
    );
    let result: Result<Vec<RawgGame>, String> = async {
        let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(20)).build().map_err(|_| "Client Steam indisponible.")?;
        let resp = client.get(&url).send().await.map_err(|_| "Recherche Steam impossible (réseau ou délai dépassé).")?;
        if !resp.status().is_success() {
            return Err(format!("Steam a répondu {}", resp.status()));
        }
        let data: SteamStoreSearchResponse = resp.json().await.map_err(|e| format!("réponse Steam : {e}"))?;
        let items: Vec<_> = data.items.into_iter().filter(|item| item.id > 0).take(20).collect();
        let ids: Vec<_> = items.iter().map(|item| item.id).collect();
        let metadata = steam_asset_metadata(&ids).await;
        Ok(items.into_iter().map(|it| {
            let portrait = metadata.as_ref().and_then(|payload| steam_assets::portrait_urls(it.id, payload).into_iter().next());
            RawgGame { id: it.id, nom: it.name, cover_url: portrait.or_else(|| steam_assets::legacy_portrait_urls(it.id).into_iter().nth(1)) }
        }).collect())
    }
    .await;
    logged(&app, "steam_store_search", result)
}

// SteamGridDB HF5 : 2 étapes explicites (jeu puis galerie). Aucune WebView
// tierce ni récupération systématique de 5 galeries à chaque saisie.
// L'authentification reste dans Rust ; les clés et corps d'erreur HTTP ne sont
// jamais envoyés aux journaux. Les filtres sont une liste blanche côté backend.
#[derive(serde::Deserialize)]
struct SgdbSearchResponse {
    #[serde(default)]
    data: Vec<SgdbGameRaw>,
}
#[derive(serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct SgdbGameRaw {
    id: i64,
    name: String,
}
#[derive(serde::Deserialize)]
struct SgdbGridsResponse {
    #[serde(default)]
    data: Vec<SgdbGridRaw>,
    #[serde(default)]
    total: u32,
}
#[derive(serde::Deserialize)]
struct SgdbGridRaw {
    id: i64,
    url: Option<String>,
    thumb: Option<String>,
    style: Option<String>,
    author: Option<SgdbAuthorRaw>,
}
#[derive(serde::Deserialize)]
struct SgdbAuthorRaw {
    name: Option<String>,
}
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct SgdbArtwork {
    id: i64,
    url: String,
    thumb: String,
    style: Option<String>,
    author_name: Option<String>,
}
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct SgdbArtworkPage {
    images: Vec<SgdbArtwork>,
    page: u32,
    total: u32,
}

fn steamgriddb_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(8))
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|_| "Impossible de préparer la connexion SteamGridDB.".to_owned())
}

fn steamgriddb_key(key: &str) -> Result<&str, String> {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        return Err("Clé SteamGridDB absente : configure-la dans Options → Connexion.".into());
    }
    if trimmed.len() > 512 || trimmed.chars().any(char::is_whitespace) {
        return Err("Format de clé SteamGridDB incorrect : colle uniquement la clé API, sans 'Bearer' ni espaces.".into());
    }
    Ok(trimmed)
}

async fn steamgriddb_response(resp: reqwest::Response) -> Result<reqwest::Response, String> {
    match resp.status() {
        reqwest::StatusCode::UNAUTHORIZED => Err("SteamGridDB HTTP 401 : clé API refusée. Vérifie la clé SteamGridDB dans Options → Connexion.".into()),
        reqwest::StatusCode::FORBIDDEN => Err("SteamGridDB HTTP 403 : accès refusé pour cette clé API.".into()),
        reqwest::StatusCode::TOO_MANY_REQUESTS => Err("SteamGridDB HTTP 429 : limite de requêtes atteinte. Réessaie plus tard.".into()),
        reqwest::StatusCode::NOT_FOUND => Err("SteamGridDB HTTP 404 : ressource introuvable. Essaie un autre titre ou jeu.".into()),
        status if status.is_server_error() => Err(format!("SteamGridDB HTTP {status} : service indisponible pour le moment.")),
        status if !status.is_success() => Err(format!("SteamGridDB HTTP {status} : recherche impossible.")),
        _ => Ok(resp),
    }
}

#[tauri::command]
async fn steamgriddb_games(app: AppHandle, api_key: String, query: String) -> Result<Vec<SgdbGameRaw>, String> {
    let result: Result<Vec<SgdbGameRaw>, String> = async {
        let key = steamgriddb_key(&api_key)?;
        let term = query.trim();
        if term.is_empty() || term.chars().count() > 120 {
            return Err("Indique un titre de jeu de 1 à 120 caractères.".into());
        }
        let url = format!("https://www.steamgriddb.com/api/v2/search/autocomplete/{}", data::url_encode(term));
        let resp = steamgriddb_client()?.get(url).bearer_auth(key).send().await
            .map_err(|_| "Connexion à SteamGridDB impossible ou délai dépassé (20 s).".to_owned())?;
        // Une recherche sans résultat peut retourner 404 selon le service.
        if resp.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(vec![]);
        }
        let resp = steamgriddb_response(resp).await?;
        let parsed: SgdbSearchResponse = resp.json().await
            .map_err(|_| "Réponse de recherche SteamGridDB illisible.".to_owned())?;
        Ok(parsed.data.into_iter().take(20).collect())
    }.await;
    logged(&app, "steamgriddb_games", result)
}

#[tauri::command]
async fn steamgriddb_artworks(
    app: AppHandle, api_key: String, game_id: i64, format: String, page: u32,
) -> Result<SgdbArtworkPage, String> {
    let result: Result<SgdbArtworkPage, String> = async {
        let key = steamgriddb_key(&api_key)?;
        if game_id <= 0 { return Err("Identifiant SteamGridDB invalide.".into()); }
        if page > 100 { return Err("Limite de pagination atteinte.".into()); }
        let dimensions = match format.as_str() {
            "portrait" => "600x900,342x482,660x930",
            "landscape" => "460x215,920x430",
            "square" => "512x512,1024x1024",
            _ => return Err("Format de jaquette inconnu.".into()),
        };
        let url = format!("https://www.steamgriddb.com/api/v2/grids/game/{game_id}");
        let page_text = page.to_string();
        let resp = steamgriddb_client()?.get(url)
            .query(&[("dimensions", dimensions), ("types", "static"), ("nsfw", "false"),
                ("humor", "false"), ("epilepsy", "false"), ("limit", "24"), ("page", page_text.as_str())])
            .bearer_auth(key)
            .send().await
            .map_err(|_| "Impossible de charger les jaquettes SteamGridDB (délai 20 s).".to_owned())?;
        let resp = steamgriddb_response(resp).await?;
        let parsed: SgdbGridsResponse = resp.json().await
            .map_err(|_| "Réponse de galerie SteamGridDB illisible.".to_owned())?;
        let images = parsed.data.into_iter().filter_map(|item| {
            // Ne jamais fournir un lien non HTTPS au navigateur ou au téléchargeur.
            let url = item.url?;
            if !url.starts_with("https://") { return None; }
            let thumb = item.thumb.filter(|t| t.starts_with("https://")).unwrap_or_else(|| url.clone());
            Some(SgdbArtwork {
                id: item.id, url, thumb, style: item.style,
                author_name: item.author.and_then(|a| a.name),
            })
        }).collect();
        Ok(SgdbArtworkPage { images, total: parsed.total, page })
    }.await;
    logged(&app, "steamgriddb_artworks", result)
}

// Compatibilité de l'ancienne commande pour les installations HF4 qui
// l'utiliseraient encore : elle n'est plus appelée par la nouvelle interface.
#[tauri::command]
async fn steamgriddb_search(app: AppHandle, api_key: String, query: String) -> Result<Vec<RawgGame>, String> {
    let games = steamgriddb_games(app.clone(), api_key.clone(), query).await?;
    let mut result = Vec::new();
    for game in games.into_iter().take(5) {
        let cover_url = steamgriddb_artworks(app.clone(), api_key.clone(), game.id, "portrait".into(), 0)
            .await.ok().and_then(|r| r.images.into_iter().next()).map(|a| a.url);
        result.push(RawgGame { id: game.id, nom: game.name, cover_url });
    }
    Ok(result)
}

#[cfg(test)]
mod steamgriddb_hf5_tests {
    use super::*;

    #[test]
    fn rejects_missing_or_spaced_keys_without_leaking_them() {
        assert!(steamgriddb_key(" ").is_err());
        assert!(steamgriddb_key("Bearer invalid").is_err());
        assert_eq!(steamgriddb_key("  sgdb-test-key  ").unwrap(), "sgdb-test-key");
    }

    #[test]
    fn parses_game_matches_and_artwork_page_samples() {
        let games: SgdbSearchResponse = serde_json::from_str(
            r#"{"success":true,"data":[{"id":11,"name":"Portal"},{"id":22,"name":"Portal 2"}]}"#
        ).unwrap();
        assert_eq!(games.data.len(), 2);
        let images: SgdbGridsResponse = serde_json::from_str(
            r#"{"total":2,"data":[{"id":123,"url":"https://cdn.example.org/original.png","thumb":"https://cdn.example.org/thumbnail.png","style":"alternate","author":{"name":"Artist"}}]}"#
        ).unwrap();
        assert_eq!(images.total, 2);
        assert_eq!(images.data[0].author.as_ref().unwrap().name.as_deref(), Some("Artist"));
    }
}

/// Télécharge et valide une jaquette. La réponse doit être une vraie image.
/// Les chemins générés changent à chaque mise à jour pour contourner le cache WebView2.
#[tauri::command]
async fn download_cover(app: AppHandle, platform_id: String, game_id: String, url: String) -> Result<String, String> {
    let _operation = data_operation(&app)?;
    let result = download_cover_with_policy(&app, &platform_id, &game_id, &url, false).await;
    logged(&app, "download_cover", result)
}

// The caller holds a data operation guard throughout the transfer and publication.
async fn download_cover_with_policy(app: &AppHandle, platform_id: &str, game_id: &str, url: &str, steam_only: bool) -> Result<String, String> {
        cover_utils::safe_id(platform_id)?;
        cover_utils::safe_id(game_id)?;
        let parsed = reqwest::Url::parse(url).map_err(|e| format!("Adresse de jaquette incorrecte: {e}"))?;
        if !["https", "http"].contains(&parsed.scheme()) {
            return Err("Les jaquettes distantes doivent utiliser HTTP ou HTTPS.".into());
        }
        if parsed.host_str().is_none() || !parsed.username().is_empty() || parsed.password().is_some() {
            return Err("L'adresse de jaquette n'est pas autorisée.".into());
        }
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(25))
            .build().map_err(|e| format!("Client HTTP: {e}"))?;
        let resp = client.get(parsed).header(reqwest::header::ACCEPT, "image/jpeg,image/png,image/webp,image/gif;q=0.9,*/*;q=0.1").send().await.map_err(|_| "Téléchargement de jaquette impossible. Vérifie le réseau et réessaie.".to_string())?;
        if !resp.status().is_success() {
            return Err(format!("Image non accessible (HTTP {}). Essaie une autre source ou un fichier local.", resp.status()));
        }
        if resp.content_length().is_some_and(|size| size > cover_utils::MAX_COVER_BYTES as u64) {
            return Err("Jaquette trop volumineuse (limite 15 Mio).".into());
        }
        // Content-Length peut être absent ou mensonger : plafonner pendant le transfert.
        let mut stream = resp;
        let mut bytes = Vec::new();
        while let Some(chunk) = stream.chunk().await.map_err(|_| "Lecture de l’image interrompue. Réessaie.".to_string())? {
            if chunk.len() > cover_utils::MAX_COVER_BYTES.saturating_sub(bytes.len()) {
                return Err("Jaquette trop volumineuse pendant le transfert (limite 15 Mio).".into());
            }
            bytes.extend_from_slice(&chunk);
        }
        if steam_only { steam_portrait::validate(&bytes)?; }
        let dir = data_dir(app)?;
        cover_utils::store_managed_image(&dir, platform_id, game_id, &bytes)
}

/// Métadonnées d'assets Steam : les nouveaux jeux peuvent utiliser un chemin
/// de contenu haché que l'ancienne URL fixe ne connaît pas. L'API est publique,
/// sans compte ni clé ; si elle échoue, on retente les anciennes URL de jaquette.
async fn steam_asset_metadata(app_ids: &[i64]) -> Option<serde_json::Value> {
    let ids: Vec<_> = app_ids.iter().copied().filter(|id| *id > 0).take(20).map(|id| serde_json::json!({"appid": id})).collect();
    if ids.is_empty() { return None; }
    let input = serde_json::json!({
        "ids": ids,
        "context": {"language": "english", "country_code": "FR", "steam_realm": 1},
        "data_request": {"include_assets": true}
    });
    let client = match reqwest::Client::builder().timeout(std::time::Duration::from_secs(9)).build() {
        Ok(client) => client,
        Err(_) => return None,
    };
    let response = match client
        .get("https://api.steampowered.com/IStoreBrowseService/GetItems/v1/")
        .query(&[("input_json", input.to_string())]).send().await
    {
        Ok(response) if response.status().is_success() => response,
        _ => return None,
    };
    // Les métadonnées ont une taille très limitée, même sans Content-Length.
    const MAX_METADATA_BYTES: usize = 512 * 1024;
    if response.content_length().is_some_and(|len| len > MAX_METADATA_BYTES as u64) { return None; }
    let mut stream = response;
    let mut bytes = Vec::new();
    loop {
        match stream.chunk().await {
            Ok(Some(chunk)) if chunk.len() <= MAX_METADATA_BYTES.saturating_sub(bytes.len()) => bytes.extend_from_slice(&chunk),
            Ok(None) => break,
            _ => return None,
        }
    }
    serde_json::from_slice::<serde_json::Value>(&bytes).ok()
}

async fn steam_asset_urls(app_id: i64) -> Vec<String> {
    steam_asset_metadata(&[app_id]).await.map(|payload| steam_assets::portrait_urls(app_id, &payload)).unwrap_or_default()
}

/// Sans clé SteamGridDB : en premier, la jaquette Steam HD issue du vrai chemin
/// officiel (incluant les chemins hachés), puis les anciennes URL portrait.
/// Ne jamais remplacer automatiquement une jaquette par une bannière.
#[tauri::command]
async fn download_steam_cover(app: AppHandle, platform_id: String, game_id: String, steam_app_id: i64) -> Result<String, String> {
    let _operation = data_operation(&app)?;
    cover_utils::safe_id(&platform_id)?;
    cover_utils::safe_id(&game_id)?;
    if !(1..=u32::MAX as i64).contains(&steam_app_id) { return Err("Identifiant Steam invalide.".into()); }
    let mut urls = steam_asset_urls(steam_app_id).await;
    urls.extend(steam_assets::legacy_portrait_urls(steam_app_id));
    let mut deja_vus = std::collections::HashSet::new();
    for url in urls {
        if !deja_vus.insert(url.clone()) { continue; }
        match download_cover_with_policy(&app, &platform_id, &game_id, &url, true).await {
            Ok(path) => return Ok(path),
            Err(message) if message.contains("Téléchargement de jaquette impossible") => {
                return Err(format!("Réseau Steam indisponible : {message}"));
            }
            Err(_) => continue, // 404, absence de fichier, format invalide : suivant.
        }
    }
    Err("Aucune jaquette Steam publique disponible pour ce jeu. Utilise SteamGridDB (site public) ou une image locale.".into())
}

/// Import local : même validation de format, mêmes chemins et même politique de cache.
#[tauri::command]
fn save_local_cover(app: AppHandle, platform_id: String, game_id: String, source_path: String) -> Result<String, String> {
    let _operation = data_operation(&app)?;
    let result: Result<String, String> = (|| {
        cover_utils::safe_id(&platform_id)?;
        cover_utils::safe_id(&game_id)?;
        let source = std::path::Path::new(&source_path);
        let bytes = cover_utils::read_bounded_cover(source)?;
        let dir = data_dir(&app)?;
        cover_utils::store_managed_image(&dir, &platform_id, &game_id, &bytes)
    })();
    logged(&app, "save_local_cover", result)
}

/// Import de l'image réellement copiée par l'utilisateur (SteamGridDB public ou autre site).
/// Le presse-papiers est lu UNIQUEMENT par le frontend suite à un clic explicite ;
/// cette commande reçoit des octets PNG/JPEG/WEBP/GIF et applique la même validation locale.
#[tauri::command]
fn save_clipboard_cover(app: AppHandle, platform_id: String, game_id: String, image_base64: String) -> Result<String, String> {
    let _operation = data_operation(&app)?;
    use base64::Engine as _;
    let result: Result<String, String> = (|| {
        cover_utils::safe_id(&platform_id)?;
        cover_utils::safe_id(&game_id)?;
        let max_encoded = cover_utils::MAX_COVER_BYTES.div_ceil(3) * 4 + 4;
        if image_base64.len() > max_encoded {
            return Err("Image du presse-papiers trop volumineuse (15 Mio maximum).".into());
        }
        let bytes = base64::engine::general_purpose::STANDARD.decode(image_base64)
            .map_err(|_| "Image du presse-papiers illisible.".to_owned())?;
        if bytes.len() > cover_utils::MAX_COVER_BYTES {
            return Err("Image du presse-papiers trop volumineuse.".into());
        }
        let dir = data_dir(&app)?;
        cover_utils::store_managed_image(&dir, &platform_id, &game_id, &bytes)
    })();
    logged(&app, "save_clipboard_cover", result)
}

/// Secours ciblé lorsque l'asset protocol WebView2 n'affiche pas un ancien chemin.
/// N'accepte que des fichiers contenus dans le dossier GameDraw ; aucun chemin arbitraire.
#[tauri::command]
fn read_cover_data_url(app: AppHandle, path: String) -> Result<String, String> {
    let _operation = data_operation(&app)?;
    let result: Result<String, String> = (|| {
        let dir = std::fs::canonicalize(data_dir(&app)?).map_err(|e| format!("Données GameDraw introuvables: {e}"))?;
        let file = std::fs::canonicalize(&path).map_err(|e| format!("Jaquette introuvable: {e}"))?;
        if !file.starts_with(&dir.join("images")) {
            return Err("Accès refusé : la jaquette doit appartenir à GameDraw.".into());
        }
        let bytes = cover_utils::read_bounded_cover(&file)?;
        let (_, mime) = cover_utils::format_image(&bytes)?;
        Ok(cover_utils::cover_data_url(&bytes, mime))
    })();
    logged(&app, "read_cover_data_url", result)
}

/// Lit un fichier texte choisi par l'utilisateur (import CSV) — en Rust
/// plutôt que via le plugin `fs` JS, pour ne pas avoir à calibrer un scope
/// de permission fs supplémentaire ; cohérent avec save_local_cover qui
/// fait déjà de l'I/O disque brute côté Rust pour un fichier choisi par
/// dialogue natif.
#[tauri::command]
fn read_text_file(app: AppHandle, path: String) -> Result<String, String> {
    const MAX_IMPORT_TEXT_BYTES: u64 = 5 * 1024 * 1024;
    let result = (|| {
        let taille = std::fs::metadata(&path)
            .map_err(|e| format!("Fichier d'import inaccessible : {e}"))?.len();
        if taille > MAX_IMPORT_TEXT_BYTES {
            return Err("Liste TXT/CSV trop volumineuse (maximum 5 Mio).".to_string());
        }
        // Les fichiers Excel/Bloc-notes peuvent contenir un BOM UTF-8.
        let contenu = std::fs::read_to_string(&path)
            .map_err(|e| format!("Lecture TXT/CSV impossible (UTF-8 requis) : {e}"))?;
        Ok(contenu.trim_start_matches('\u{feff}').to_string())
    })();
    logged(&app, "read_text_file", result)
}

// --- Steam (import de bibliothèque) — Phase 5 -------------------------------
// Même principe que RAWG : tout côté Rust, jamais de fetch() frontend.

#[derive(serde::Deserialize)]
struct SteamOwnedGamesResponse {
    response: SteamResponseInner,
}
#[derive(serde::Deserialize, Default)]
struct SteamResponseInner {
    games: Option<Vec<SteamGameRaw>>,
}
#[derive(serde::Deserialize)]
struct SteamGameRaw {
    appid: i64,
    name: String,
}

#[derive(serde::Serialize, Clone)]
pub struct SteamGame {
    pub appid: i64,
    pub nom: String,
}

#[tauri::command]
async fn steam_owned_games(app: AppHandle, api_key: String, steam_id: String) -> Result<Vec<SteamGame>, String> {
    if api_key.trim().is_empty() || steam_id.trim().is_empty() {
        return Err("Clé API Steam ou SteamID64 manquant.".into());
    }
    let url = format!(
        "https://api.steampowered.com/IPlayerService/GetOwnedGames/v0001/?key={}&steamid={}&format=json&include_appinfo=true",
        data::url_encode(&api_key),
        data::url_encode(&steam_id)
    );
    let result: Result<Vec<SteamGame>, String> = async {
        let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(20)).build().map_err(|_| "Client Steam indisponible.")?;
        let resp = client.get(&url).send().await.map_err(|_| "Recherche Steam impossible (réseau ou délai dépassé).")?;
        if !resp.status().is_success() {
            return Err(format!(
                "Steam a répondu {} (vérifie la clé API et que le profil Steam est public)",
                resp.status()
            ));
        }
        let data: SteamOwnedGamesResponse = resp.json().await.map_err(|e| format!("réponse Steam : {e}"))?;
        Ok(data
            .response
            .games
            .unwrap_or_default()
            .into_iter()
            .map(|g| SteamGame { appid: g.appid, nom: g.name })
            .collect())
    }
    .await;
    logged(&app, "steam_owned_games", result)
}

// --- Export / import de bibliothèque en .zip — Phase 5 ----------------------

/// Exporte les jeux d'une plateforme + leurs jaquettes en une archive .zip
/// portable : `games.json` (chemins de jaquette rendus RELATIFS à l'archive,
/// jamais des chemins absolus qui n'auraient aucun sens sur un autre PC) +
/// `covers/<id>.<ext>` pour chaque jaquette référencée.
#[tauri::command]
async fn export_library_zip(app: AppHandle, platform_id: String, dest_path: String) -> Result<(), String> {
    let operation = exclusive_data_operation(&app)?;
    let dir = data_dir(&app)?;
    let result = tauri::async_runtime::spawn_blocking(move || {
        let _operation = operation;
        library_archive::export_library(&dir, &platform_id, std::path::Path::new(&dest_path))
    }).await.map_err(|e| format!("Export ZIP interrompu : {e}"))?;
    logged(&app, "export_library_zip", result)
}

/// Import ZIP : fusion et commit dans une seule opération native exclusive.
#[derive(serde::Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
enum LibraryImportOutcome {
    Committed { result: library_archive::ImportResult },
    Rejected { message: String },
}
#[tauri::command]
async fn import_library_zip(app: AppHandle, platform_id: String, source_path: String) -> Result<LibraryImportOutcome, String> {
    let operation = match exclusive_data_operation(&app) {
        Ok(guard) => guard,
        Err(message) => return Ok(LibraryImportOutcome::Rejected { message }),
    };
    let dir = data_dir(&app)?;
    let result = tauri::async_runtime::spawn_blocking(move || {
        let _operation = operation;
        let result = library_archive::import_library(&dir, &platform_id, std::path::Path::new(&source_path));
        if matches!(&result, Err(library_archive::ImportFailure::Uncertain(_))) {
            _operation.seal().map_err(library_archive::ImportFailure::Uncertain)?;
        }
        result
    }).await.map_err(|e| format!("Import ZIP interrompu : {e}"))?;
    match result {
        Ok(result) => Ok(LibraryImportOutcome::Committed { result }),
        Err(library_archive::ImportFailure::Rejected(message)) => Ok(LibraryImportOutcome::Rejected { message }),
        Err(library_archive::ImportFailure::Uncertain(message)) => Err(message),
    }
}

// --- Sauvegarde / restauration complète (Options > Données) — suite Phase 7 -

/// Sauvegarde TOUT le dossier de données (config, plateformes, toutes les
/// bibliothèques + jaquettes, historique, session) en une seule archive
/// .zip — contrairement à export_library_zip qui ne fait qu'une plateforme.
/// Chemins relatifs préservés tels quels (pas de remise en forme "portable"
/// comme pour l'export par plateforme) : cette sauvegarde est prévue pour
/// revenir sur GameDraw, pas pour être mélangée à une autre bibliothèque.
///
/// Efface TOUTES les données de l'application (config, plateformes,
/// bibliothèques, session, historique, succès, jaquettes téléchargées).
/// IRRÉVERSIBLE — la double confirmation est gérée côté frontend.
///
/// Supprime le contenu du dossier de données plutôt que le dossier lui-même :
/// Tauri l'a déjà résolu au démarrage, le supprimer laisserait un chemin
/// invalide en mémoire pour le reste de la session.
#[tauri::command]
fn effacer_toutes_donnees(app: AppHandle) -> Result<(), String> {
    let operation = exclusive_data_operation(&app)?;
    // Reset may fail after partially removing data: seal before any deletion.
    operation.seal()?;
    let dir = data_dir(&app)?;
    let result: Result<(), String> = (|| {
        let entries = std::fs::read_dir(&dir).map_err(|e| format!("lecture du dossier : {e}"))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("entrée illisible : {e}"))?;
            let chemin = entry.path();
            // Le journal d'erreurs est conservé : c'est justement ce qui
            // permet de diagnostiquer un souci survenu pendant l'effacement.
            if chemin.file_name().and_then(|n| n.to_str()) == Some("error.log") {
                continue;
            }
            if chemin.is_dir() {
                std::fs::remove_dir_all(&chemin).map_err(|e| format!("suppression dossier : {e}"))?;
            } else {
                std::fs::remove_file(&chemin).map_err(|e| format!("suppression fichier : {e}"))?;
            }
        }
        Ok(())
    })();
    logged(&app, "effacer_toutes_donnees", result)
}

/// Export cohérent et vérifié hors AppData, sans écrasement de sauvegarde.
// Read-only diagnostic after queued writes settle; no caller-supplied path.
#[tauri::command]
async fn inspect_library_recovery(app: AppHandle) -> Result<recovery_center::Report, String> {
    let operation = exclusive_data_operation(&app)?;
    let root = data_dir(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _operation = operation;
        recovery_center::inspect(&root)
    }).await.map_err(|e| e.to_string())?
}

// Diagnostic local : aucun log disque, aucune extraction, aucun scellement.
#[tauri::command]
async fn inspect_backup(app: AppHandle, source_path: String, password: Option<String>) -> Result<backup_restore::BackupInspection, String> {
    let operation = exclusive_data_operation(&app)?;
    let root = data_dir(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _operation = operation;
        let report = backup_restore::inspect_backup(std::path::Path::new(&source_path), password.as_deref())?;
        Ok(report.compare_with_profile(&root))
    }).await.map_err(|_| "Diagnostic de sauvegarde interrompu".to_string())?
}

#[tauri::command]
async fn export_backup(app: AppHandle, dest_path: String, password: Option<String>) -> Result<(), String> {
    let operation = exclusive_data_operation(&app)?;
    let dir = data_dir(&app)?;
    let result = tauri::async_runtime::spawn_blocking(move || {
        let _operation = operation;
        backup_restore::export_backup(&dir, std::path::Path::new(&dest_path), password.as_deref())
    }).await.map_err(|e| format!("Tâche de sauvegarde interrompue : {e}"))?;
    logged(&app, "export_backup", result)
}

/// Validation intégrale dans un dossier temporaire avant bascule sur disque.
/// Les anciennes données sont conservées à côté du répertoire actif afin de
/// permettre une récupération même après réussite. Redémarrer après succès.
#[tauri::command]
async fn import_backup(app: AppHandle, source_path: String, password: Option<String>) -> Result<String, String> {
    let operation = exclusive_data_operation(&app)?;
    let dir = data_dir(&app)?;
    // Extraire plusieurs Gio ne doit pas bloquer le thread WebView2.
    let result: Result<String, String> = tauri::async_runtime::spawn_blocking(move || {
        let result = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(||
            backup_restore::import_backup(&dir, std::path::Path::new(&source_path), password.as_deref()))) {
            Ok(result) => result,
            Err(_) => {
                operation.seal()?;
                return Err("Restauration interrompue : redémarrage nécessaire, données de récupération conservées.".into());
            }
        };
        // If a recovery marker remains, even a failed restore is potentially partial.
        if result.is_ok() || !backup_restore::can_resume(&dir).unwrap_or(false) {
            operation.seal()?;
        }
        let recovery = result?;
        Ok(recovery.map(|path| format!("Anciennes données conservées : {}", path.display()))
            .unwrap_or_else(|| "Aucune donnée précédente à protéger".into()))
    }).await.map_err(|e| format!("Tâche de restauration interrompue : {e}"))?;
    logged(&app, "import_backup", result)
}

/// Read-only recovery decision after a failed/ambiguous restore IPC. The
/// exclusive guard ensures a pending native restore cannot pass the probe.
#[tauri::command]
fn can_resume_after_restore_error(app: AppHandle) -> Result<bool, String> {
    let _operation = exclusive_data_operation(&app)?;
    let root = data_dir(&app)?;
    backup_restore::can_resume(&root)
}

/// Une fenêtre configurée pour le tray peut intercepter Window.close().
/// Après une restauration validée, quitter vraiment le processus évite
/// qu'une ancienne session réécrive les nouvelles données sur disque.
#[tauri::command]
fn quitter_apres_restauration(app: AppHandle) -> Result<(), String> {
    let status = app.state::<persistence_guard::OperationGate>().status()?;
    if !status.sealed || status.active != 0 || status.exclusive {
        return Err("Aucune récupération terminée ou opération encore active.".into());
    }
    app.exit(0);
    Ok(())
}

/// A renderer acknowledges readiness only after its close listener is installed.
#[tauri::command]
fn register_close_listener(window: tauri::WebviewWindow) -> Result<bool, String> {
    if window.label() != "main" { return Err("Fenêtre principale requise.".into()); }
    window.app_handle().state::<window_close_bridge::CloseBridge>().register()
}

/// Only renderer-authorized close requests reach this command. No executable
/// is launched; the same native gate protects writes and recovery journals.
#[tauri::command]
fn finish_window_close(app: AppHandle, quit: bool) -> Result<(), String> {
    let status = app.state::<persistence_guard::OperationGate>().status()?;
    if status.sealed {
        if !quit || status.active != 0 || status.exclusive {
            return Err("Récupération en cours : fermeture refusée.".into());
        }
        // A sealed gate refuses every new data operation. Keep its journal for restart.
        app.exit(0);
        return Ok(());
    }
    let guard = exclusive_data_operation(&app)?;
    #[cfg(windows)]
    if let Some(window) = app.get_webview_window("main") {
        let _ = logged(&app, "window-placement-save", window_placement::save(&app, &window));
    }
    if !quit && app.tray_by_id(ID_TRAY_GAMEDRAW).is_some() {
        let window = app.get_webview_window("main").ok_or("Fenêtre principale indisponible.")?;
        return window.hide().map_err(|e| e.to_string());
    }
    guard.seal()?;
    app.exit(0);
    Ok(())
}

// Opening from the tray must also restore a window minimized by Windows.
// Keep the existing renderer close guard authoritative for Quit.
fn restore_tray_window(app: &AppHandle) -> Result<(), String> {
    let window = app.get_webview_window("main").ok_or("Fenêtre principale indisponible.")?;
    #[cfg(windows)]
    let _ = logged(app, "window-placement-tray-prepare", window_placement::prepare_first_tray_show(app, &window));
    window.show().map_err(|e| e.to_string())?;
    if window.is_minimized().map_err(|e| e.to_string())? {
        window.unminimize().map_err(|e| e.to_string())?;
    }
    #[cfg(windows)]
    let _ = logged(app, "window-placement-activate", window_placement::activate(app, &window));
    #[cfg(windows)]
    let _ = logged(app, "window-placement-reopen-repair", window_placement::repair_unreachable(app, &window));
    // Windows may refuse foreground activation. The visible window remains usable.
    let _ = logged(app, "tray-focus", window.set_focus().map_err(|e| e.to_string()));
    Ok(())
}

// The diagnostic is read-only and exposes no monitor name, path or game data.
#[tauri::command]
fn window_placement_diagnostic(app: AppHandle) -> Result<serde_json::Value,String> {
    #[cfg(windows)]
    {
        let window=app.get_webview_window("main").ok_or("Fenêtre principale indisponible.")?;
        return serde_json::to_value(window_placement::diagnostic(&window)?).map_err(|e|e.to_string());
    }
    #[cfg(not(windows))]
    { let _=app; Ok(serde_json::Value::Null) }
}
#[tauri::command]
fn recenter_main_window(app:AppHandle)->Result<bool,String> {
    #[cfg(windows)]
    {
        let status=app.state::<persistence_guard::OperationGate>().status()?;
        if status.sealed || status.exclusive {return Err("Opération exclusive en cours.".into());}
        let window=app.get_webview_window("main").ok_or("Fenêtre principale indisponible.")?;
        return window_placement::recenter(&app,&window);
    }
    #[cfg(not(windows))]
    { let _=app; Ok(false) }
}

fn persistence_guard_startup_message(message: &str) {
    eprintln!("{message}");
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        extern "system" { fn MessageBoxW(hwnd: *mut std::ffi::c_void, text: *const u16, caption: *const u16, flags: u32) -> i32; }
        let text: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
        let title: Vec<u16> = "GameDraw".encode_utf16().chain(std::iter::once(0)).collect();
        unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), 0x10); }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let root = data_dir(app.handle())?;
            let lease = match persistence_guard::InstanceLease::acquire(&root) {
                Ok(lease) => lease,
                Err(e) => {
                    #[cfg(windows)]
                    if windows_instance_activation::is_contention(&e) {
                        // A scheduled tray launch must not unexpectedly bring the app forward.
                        if windows_startup::tray_requested() { std::process::exit(0); }
                        match windows_instance_activation::signal(&root) {
                            Ok(()) => std::process::exit(0), // no lease acquired; no profile writes
                            Err(wake_error) => eprintln!("[instance-wake] {wake_error}"),
                        }
                    }
                    let message = format!("GameDraw : impossible de verrouiller les données. Ferme les autres instances (y compris la barre système) et vérifie les droits.\n{e}");
                    persistence_guard_startup_message(&message);
                    return Err(Box::<dyn std::error::Error>::from(std::io::Error::new(e.kind(), message)));
                }
            };
            #[cfg(windows)]
            let activation = match windows_instance_activation::Activation::create(&root) {
                Ok(value) => Some(value),
                Err(e) => { eprintln!("[instance-wake] création : {e}"); None }
            };
            app.manage(lease);
            app.manage(persistence_guard::OperationGate::default());
            app.manage(persistence_guard::CompositeLease::default());
            app.manage(window_close_bridge::CloseBridge::default());
            // Restaure le dossier précédent si une interruption a eu lieu
            // entre les deux renames de l'import. Aucun écrasement de données.
            if let Ok(dir) = app.handle().path().app_data_dir() {
                if let Err(e) = backup_restore::recover_if_interrupted(&dir) {
                    persistence_guard_startup_message(&format!("GameDraw : récupération après restauration interrompue impossible. Ne supprime pas les copies de récupération.\n{e}"));
                    // Bloquer le démarrage : sinon l'application recréerait
                    // une bibliothèque vierge au-dessus des données déplacées.
                    return Err(Box::<dyn std::error::Error>::from(std::io::Error::new(
                        std::io::ErrorKind::Other, e)));
                }
            }
            // The instance lease is still held; no renderer has read data yet.
            if let Err(e) = draw_transaction::recover(&root) {
                let message = format!("GameDraw : récupération du tirage impossible. Journal conservé ; ne pas effacer les données.\n{e}");
                persistence_guard_startup_message(&message);
                return Err(Box::<dyn std::error::Error>::from(std::io::Error::new(std::io::ErrorKind::Other, message)));
            }
            // Hook de panic Rust : capture les panics natives (pas seulement
            // les erreurs métier retournées en Result) dans error.log, avec
            // le chemin du dossier de données figé une fois au démarrage.
            if let Ok(dir) = app.handle().path().app_data_dir() {
                let gate = app.state::<persistence_guard::OperationGate>().inner().clone();
                std::panic::set_hook(Box::new(move |info| {
                    if let Ok(_operation) = gate.enter() {
                        let _ = data::append_error_log(&dir, &format!("[panic] {info}"));
                    } else { eprintln!("[GameDraw] [panic] {info}"); }
                }));
            }

            // Barre système (Options > Apparence) — RÉACTIVÉE en v23.
            //
            // La vraie cause du plantage au démarrage (exit 101, aucun message)
            // n'était PAS cette fonctionnalité : c'était la ligne
            // read_json_or_default() ci-dessous qui échouait à parser un
            // config.json à l'ancien format (objectifParDefaut: 30.0, un
            // nombre brut au lieu de { valeur, unite }). Une erreur retournée
            // depuis setup() fait paniquer Tauri sans message exploitable.
            // Retirer tray-icon avait supprimé cette lecture par effet de
            // bord, d'où le faux diagnostic. Le Deserialize tolérant sur
            // ObjectifSession (v22) corrige la vraie cause.
            //
            // Sécurité en plus : la lecture de config ne peut PLUS faire
            // échouer setup(). En cas d'erreur, on journalise et on continue
            // avec les valeurs par défaut — une config illisible ne doit
            // jamais empêcher l'app de démarrer.
            let dir = data_dir(app.handle())?;
            let config: AppConfig = match data::read_json_or_default(&data::config_path(&dir)) {
                Ok(c) => c,
                Err(e) => {
                    let _ = data::append_error_log(
                        &dir,
                        &format!("[setup] config illisible ({e}) — démarrage avec les valeurs par défaut"),
                    );
                    AppConfig::default()
                }
            };

            // Icône claire par defaut AVANT toute initialisation frontend.
            // Si la configuration choisit la sombre, elle s'applique aussi
            // immediatement au demarrage, sans flash d'une ancienne icone.
            if let Some(w) = app.get_webview_window("main") {
                if let Err(e) = image_icone_fenetre(seasonal_variant(&config.icone_fenetre, startup_seasonal_icon(&config, "taskbarIcon"))).and_then(|icon| w.set_icon(icon).map_err(|e| e.to_string())) {
                    let _ = data::append_error_log(&dir, &format!("[setup] icone de fenetre : {e}"));
                }
            }

            let mut tray_ready = false;
            if config.reduire_barre_systeme {
                use tauri::{
                    menu::{MenuBuilder, MenuItemBuilder},
                    tray::TrayIconBuilder,
                };

                // Ne PAS paniquer si l'icône par défaut est indisponible — la
                // barre système est une commodité, pas une fonctionnalité
                // essentielle.
                if let Some(icone) = image_icone_tray(seasonal_variant(&config.icone_fenetre, startup_seasonal_icon(&config, "trayIcon")))
                    .ok()
                    .or_else(|| app.default_window_icon().cloned())
                {
                    let tray_result: tauri::Result<()> = (|| {
                    let (open_label, quit_label) = if config.langue == "en" { ("Open", "Quit") } else { ("Ouvrir", "Quitter") };
                    let ouvrir = MenuItemBuilder::with_id("ouvrir", open_label).build(app)?;
                    let quitter = MenuItemBuilder::with_id("quitter", quit_label).build(app)?;
                    let menu = MenuBuilder::new(app).items(&[&ouvrir, &quitter]).build()?;

                    TrayIconBuilder::with_id(ID_TRAY_GAMEDRAW)
                        .icon(icone)
                        .menu(&menu)
                        .show_menu_on_left_click(false)
                        .tooltip("GameDraw")
                        .on_menu_event(|app, event| match event.id().as_ref() {
                            "ouvrir" => {
                                if let Err(e) = logged(app, "tray-open", restore_tray_window(app)) {
                                    persistence_guard_startup_message(&format!("Ouverture impossible : {e}"));
                                }
                            }
                            "quitter" => {
                                // The renderer also owns pending writes not yet submitted to Rust.
                                if let Err(e) = logged(app, "tray-quit", restore_tray_window(app)) {
                                    persistence_guard_startup_message(&format!("Fermeture impossible : {e}"));
                                    return;
                                }
                                match app.state::<window_close_bridge::CloseBridge>().can_emit() {
                                    Ok(true) => {},
                                    Ok(false) => return,
                                    Err(e) => { persistence_guard_startup_message(&e); return; }
                                }
                                if let Err(e) = app.emit("gamedraw:close-request", true) {
                                    persistence_guard_startup_message(&format!("Fermeture impossible : {e}"));
                                }
                            },
                            _ => {}
                        })
                        .on_tray_icon_event(|tray, event| {
                            if let tauri::tray::TrayIconEvent::Click {
                                button: tauri::tray::MouseButton::Left,
                                button_state: tauri::tray::MouseButtonState::Up,
                                ..
                            } = event
                            {
                                let app = tray.app_handle();
                                if let Err(e) = logged(app, "tray-open", restore_tray_window(app)) {
                                    persistence_guard_startup_message(&format!("Ouverture impossible : {e}"));
                                }
                            }
                        })
                        .build(app)?;
                    Ok(())
                    })();
                    if let Err(e) = tray_result {
                        let _ = data::append_error_log(&dir, &format!("[setup] barre système indisponible : {e}"));
                    } else {
                        tray_ready = true;
                    }
                } else {
                    let _ = data::append_error_log(
                        &dir,
                        "[setup] icône par défaut introuvable — barre système désactivée pour cette session",
                    );
                }
            }

            #[cfg(windows)]
            {
                let mut placement_plan = None;
                if let Some(window) = app.get_webview_window("main") {
                    match window_placement::restore(app.handle(), &window) {
                        Ok(plan) => placement_plan = plan,
                        Err(e) => {
                            let _ = data::append_error_log(&dir, &format!("[setup] position fenêtre : {e}"));
                            let _ = window.center();
                        }
                    }
                }
                window_placement::initialize(app.handle(), placement_plan);
            }
            // Main window is created hidden to avoid flashing on the wrong screen.
            // Always show it after placement unless an explicit tray launch has a working icon.
            if windows_startup::tray_requested() && tray_ready && app.tray_by_id(ID_TRAY_GAMEDRAW).is_some() {
                if let Some(window) = app.get_webview_window("main") {
                    if let Err(e) = window.hide() {
                        let _ = data::append_error_log(&dir, &format!("[setup] démarrage tray impossible : {e}"));
                        window.show()?;
                        #[cfg(windows)]
                        let _ = logged(app.handle(), "window-placement-activate", window_placement::activate(app.handle(), &window));
                    }
                }
            } else if let Some(window) = app.get_webview_window("main") {
                window.show()?;
                #[cfg(windows)]
                let _ = logged(app.handle(), "window-placement-activate", window_placement::activate(app.handle(), &window));
            }
            #[cfg(windows)]
            if let Some(activation) = activation {
                if let Err(e) = activation.listen(app.handle().clone()) { eprintln!("[instance-wake] écoute : {e}"); }
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" {
                #[cfg(windows)]
                if matches!(event, WindowEvent::Moved(_) | WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } | WindowEvent::Focused(false)) {
                    if let Some(main) = window.app_handle().get_webview_window("main") {
                        let force = matches!(event, WindowEvent::Focused(false));
                        if let Err(e) = window_placement::observe(window.app_handle(), &main, force) {
                            // Avoid log amplification during a drag; close still reports errors.
                            if force { eprintln!("[window-placement] {e}"); }
                        }
                    }
                }
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    match window.app_handle().state::<window_close_bridge::CloseBridge>().can_emit() {
                        Ok(true) => {},
                        Ok(false) => return,
                        Err(e) => { persistence_guard_startup_message(&e); return; }
                    }
                    if let Err(e) = window.app_handle().emit("gamedraw:close-request", false) {
                        persistence_guard_startup_message(&format!("Fermeture impossible : {e}"));
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            finish_window_close,
            register_close_listener,
            window_placement_diagnostic,
            recenter_main_window,
            windows_notifications::windows_notification_status,
            windows_notifications::windows_notification_policy,
            windows_notifications::windows_notification_open_settings,
            windows_notifications::windows_notification_configure,
            windows_notifications::windows_notification_send,
            github_updates::update_executable_path,
            github_updates::update_runtime_edition,
            github_updates::github_download_matches,
            github_updates::github_release_check,
            github_updates::github_release_download,
            performance_monitor::performance_snapshot,
            native_persistence_status,
            begin_composite_operation,
            end_composite_operation,
            probe_update_handoff,
            last_update_observation,
            config_exists,
            load_config,
            save_config,
            list_platforms,
            save_platforms,
            load_games,
            save_games,
            commit_draw,
            load_session,
            save_session,
            load_historique,
            save_historique,
            load_badges,
            save_badges,
            log_error,
            definir_icone_fenetre,
            sync_christmas_desktop,
            windows_startup::windows_startup_status,
            windows_startup::set_windows_startup,
            rawg_search,
            download_cover,
            download_steam_cover,
            save_local_cover,
            save_clipboard_cover,
            read_cover_data_url,
            read_text_file,
            steam_owned_games,
            export_library_zip,
            import_library_zip,
            effacer_toutes_donnees,
            inspect_library_recovery,
            inspect_backup,
            export_backup,
            import_backup,
            can_resume_after_restore_error,
            quitter_apres_restauration,
            steam_store_search,
            igdb::igdb_search,
            steamgriddb_search,
            steamgriddb_games,
            steamgriddb_artworks,
            steamgriddb_public::steamgriddb_public_grid_image,
            steamgriddb_public::steamgriddb_opened_grid_page,
        ])
        .run(tauri::generate_context!())
        .expect("erreur au lancement de GameDraw");
}
