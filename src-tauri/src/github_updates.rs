//! GameDraw 1.0.5 : GitHub Releases public (sans token ni exécution d'exécutable).
//! La future installation automatique exige les signatures Ed25519 du plugin Tauri.
use serde::{Deserialize, Serialize};
use std::io::Write;
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicBool, Ordering};
static DOWNLOAD_BUSY: AtomicBool = AtomicBool::new(false);
struct DownloadGuard;
impl Drop for DownloadGuard { fn drop(&mut self) { DOWNLOAD_BUSY.store(false, Ordering::Release); } }

#[tauri::command]
pub fn update_executable_path() -> Result<String, String> {
    std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).map_err(|e| e.to_string())
}
/// Tauri patches the native bundle marker in NSIS/MSI binaries. Unknown or renamed
/// standalone binaries remain an explicit choice; never infer an installed edition from a directory.
#[tauri::command]
pub fn update_runtime_edition() -> &'static str {
    if cfg!(debug_assertions) { return "development"; }
    #[cfg(target_os = "windows")]
    {
        use tauri::utils::{config::BundleType, platform::bundle_type};
        match bundle_type() {
            Some(BundleType::Msi) => return "msi",
            Some(BundleType::Nsis) => return "nsis",
            Some(_) => return "unknown",
            None => {}
        }
        if let Ok(exe) = std::env::current_exe() {
            if let Some(name) = exe.file_name().and_then(|n| n.to_str()) {
                let lower = name.to_ascii_lowercase();
                // Only suggest portable for our documented distribution name.
                if lower.starts_with("gamedraw-portablev") && asset_edition(&lower) == "portable" {
                    return "portable";
                }
            }
        }
    }
    "unknown"
}

/// Recheck a cached download before skipping it. No execution or authorisation to install.
fn cached_file_matches(directory: &std::path::Path, path: &std::path::Path, expected: &str, size: u64) -> bool {
    use std::io::Read;
    if size == 0 || size > MAX_DOWNLOAD { return false; }
    let (Ok(dir), Ok(real), Ok(metadata)) = (directory.canonicalize(), path.canonicalize(), std::fs::symlink_metadata(path)) else { return false; };
    if crate::backup_restore::reject_special(&metadata).is_err() || !metadata.is_file() || real.parent() != Some(dir.as_path()) || metadata.len() != size { return false; }
    if !path.file_name().and_then(|n| n.to_str()).is_some_and(acceptable_asset) { return false; }
    let Ok(file) = std::fs::File::open(&real) else { return false; };
    let mut reader = file.take(size + 1);
    let mut buffer = [0u8; 64 * 1024];
    let mut hash = Sha256::new();
    let mut count = 0u64;
    loop {
        match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => { count += n as u64; hash.update(&buffer[..n]); }
            Err(_) => return false,
        }
    }
    count == size && format!("{:x}", hash.finalize()) == expected
}

#[tauri::command]
pub async fn github_download_matches(app: AppHandle, path: String, digest: String, size: u64) -> Result<bool, String> {
    let directory = app.path().download_dir().map_err(|e| e.to_string())?;
    let expected = expected_sha256(Some(&digest))?;
    tauri::async_runtime::spawn_blocking(move || cached_file_matches(&directory, std::path::Path::new(&path), &expected, size))
        .await.map_err(|e| e.to_string())
}

fn expected_sha256(digest: Option<&str>) -> Result<String, String> {
    let hex = digest.and_then(|s| s.strip_prefix("sha256:")).ok_or("Empreinte SHA-256 GitHub absente : téléchargement intégré indisponible.")?;
    if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) { return Err("Empreinte SHA-256 GitHub invalide.".into()); }
    Ok(hex.to_ascii_lowercase())
}
use std::path::PathBuf;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

const MAX_DOWNLOAD: u64 = 600 * 1024 * 1024;

#[derive(Debug, Deserialize)]
struct ReleaseApi {
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    html_url: String,
    published_at: Option<String>,
    draft: bool,
    prerelease: bool,
    assets: Vec<AssetApi>,
}
#[derive(Debug, Deserialize)]
struct AssetApi {
    name: String,
    size: u64,
    browser_download_url: String,
    #[serde(default)]
    digest: Option<String>,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GithubReleaseAsset { name: String, size: u64, digest: Option<String> }
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct DownloadProgress { request_id: u64, received: u64, total: u64, phase: &'static str }
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GithubRelease {
    version: String,
    tag: String,
    title: String,
    notes: String,
    html_url: String,
    published_at: Option<String>,
    assets: Vec<GithubReleaseAsset>,
}

fn repo_parts(raw: &str) -> Result<(&str, &str), String> {
    let (owner, repo) = raw.trim().split_once('/').ok_or("Indiquer le dépôt comme propriétaire/nom (ex. organisation/gamedraw).")?;
    fn valid(s: &str) -> bool {
        !s.is_empty() && s.len() <= 100 && !s.starts_with('.') && !s.ends_with('.')
            && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_' || c == b'.')
    }
    if !valid(owner) || !valid(repo) { return Err("Nom de dépôt GitHub incorrect (format propriétaire/nom).".into()); }
    Ok((owner, repo))
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct Version { numbers: [u64; 3], prerelease: Option<Vec<String>> }
fn parse_version(raw: &str) -> Option<Version> {
    let raw = raw.trim().trim_start_matches('v');
    let (main, pre) = raw.split_once('-').map(|(a,b)|(a,Some(b))).unwrap_or((raw,None));
    let nums: Vec<_> = main.split('.').collect();
    if nums.len() != 3 { return None; }
    let numbers = [nums[0].parse().ok()?, nums[1].parse().ok()?, nums[2].parse().ok()?];
    let prerelease = match pre {
        None => None,
        Some(p) if !p.is_empty() && p.split('.').all(|x| !x.is_empty() && x.bytes().all(|c| c.is_ascii_alphanumeric() || c==b'-')) => Some(p.split('.').map(str::to_owned).collect()),
        _ => return None,
    };
    Some(Version { numbers, prerelease })
}
fn cmp_pre(a: &[String], b: &[String]) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    for (x,y) in a.iter().zip(b) {
        let result = match (x.parse::<u64>(),y.parse::<u64>()) {
            (Ok(i),Ok(j))=>i.cmp(&j), (Ok(_),Err(_))=>Ordering::Less,
            (Err(_),Ok(_))=>Ordering::Greater, (Err(_),Err(_))=>x.cmp(y),
        };
        if result != Ordering::Equal {return result;}
    }
    a.len().cmp(&b.len())
}
impl Ord for Version {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.numbers.cmp(&other.numbers).then_with(|| match (&self.prerelease,&other.prerelease) {
            (None,None) => std::cmp::Ordering::Equal,
            (None,Some(_)) => std::cmp::Ordering::Greater,
            (Some(_),None) => std::cmp::Ordering::Less,
            (Some(a),Some(b)) => cmp_pre(a,b),
        })
    }
}
impl PartialOrd for Version { fn partial_cmp(&self, other:&Self) -> Option<std::cmp::Ordering> {Some(self.cmp(other))} }

fn acceptable_asset(name: &str) -> bool {
    // La version provient du TAG GitHub, jamais du titre ni du nom de l'asset.
    // Les noms des binaires peuvent varier entre MSI, NSIS et portable ;
    // accepter les fichiers Windows provenant de la release officielle,
    // tout en refusant chemins et noms dangereux pour Windows.
    let lower = name.to_ascii_lowercase();
    if name.is_empty() || name.len() > 160 || (name.ends_with('.') || name.ends_with(' '))
        || name.contains('/') || name.contains('\\') || name.contains("..")
        || !name.bytes().all(|c| c.is_ascii_alphanumeric() || b"._-()+ ".contains(&c))
        || !(lower.ends_with(".exe") || lower.ends_with(".msi")) {
        return false;
    }
    let stem = lower.rsplit_once('.').map_or(lower.as_str(), |(base, _)| base);
    let first = stem.split('.').next().unwrap_or("").trim_end_matches(' ');
    // Noms de périphériques réservés, même avec extension : CON.EXE, LPT1.MSI…
    !matches!(first, "con" | "prn" | "aux" | "nul" | "com1" | "com2" | "com3" | "com4" |
        "com5" | "com6" | "com7" | "com8" | "com9" | "lpt1" | "lpt2" |
        "lpt3" | "lpt4" | "lpt5" | "lpt6" | "lpt7" | "lpt8" | "lpt9")
}
/// Same distribution classification as editionAsset in the frontend.
fn asset_edition(name: &str) -> &'static str {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".msi") { return "msi"; }
    let Some(stem) = lower.strip_suffix(".exe") else { return "unknown"; };
    if stem == "setup" || stem.ends_with("-setup") || stem.ends_with("_setup") || stem.ends_with(" setup") { return "nsis"; }
    for (index, _) in stem.char_indices() {
        if index != 0 && !matches!(stem.as_bytes()[index - 1], b'-' | b'_' | b' ') { continue; }
        if let Some(tail) = stem[index..].strip_prefix("portable") {
            let version = tail.strip_prefix('v').unwrap_or(tail);
            if tail.is_empty() || version.as_bytes().first().is_some_and(|c| c.is_ascii_digit()) { return "portable"; }
        }
    }
    "unknown"
}
fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder().https_only(true)
        .user_agent(concat!("GameDraw/", env!("CARGO_PKG_VERSION"), " (+GitHub Releases updater)"))
        .timeout(Duration::from_secs(90))
        .build().map_err(|e| format!("Client GitHub : {e}"))
}
async fn fetch_releases(repository: &str) -> Result<Vec<ReleaseApi>, String> {
    let (owner, name) = repo_parts(repository)?;
    let url = format!("https://api.github.com/repos/{owner}/{name}/releases?per_page=30");
    let response=client()?.get(&url).send().await.map_err(|e| format!("Connexion GitHub : {e}"))?;
    match response.status().as_u16() {
        404 => return Err("Dépôt introuvable ou privé. Indiquer un dépôt GitHub public.".into()),
        403 | 429 => return Err("GitHub limite les appels. Réessaie plus tard.".into()),
        status if !(200..300).contains(&status) => return Err(format!("GitHub Releases : HTTP {status}")),
        _ => {}
    }
    response.json::<Vec<ReleaseApi>>().await.map_err(|e| format!("Réponse GitHub illisible : {e}"))
}

#[tauri::command]
pub async fn github_release_check(repository: String, channel: String, current_version: String) -> Result<Option<GithubRelease>, String> {
    if repository != "FaboulousSan/GameDraw" { return Err("Dépôt non officiel.".into()); }
    let current=parse_version(&current_version).ok_or("Version GameDraw locale invalide.")?;
    if channel != "stable" && channel != "beta" { return Err("Canal invalide.".into()); }
    let releases=fetch_releases(&repository).await?;
    let selected=releases.into_iter().filter(|r| !r.draft && (channel == "beta" || !r.prerelease))
        .filter_map(|r| parse_version(&r.tag_name).map(|v|(v,r)))
        .filter(|(v,r)| v > &current && (channel == "beta" || (v.prerelease.is_none() && !r.prerelease)))
        .max_by(|a,b|a.0.cmp(&b.0));
    let result=selected.map(|(_,r)| GithubRelease {
        version: r.tag_name.trim_start_matches('v').to_owned(), tag: r.tag_name.clone(),
        title: r.name.unwrap_or_else(|| r.tag_name.clone()),
        notes: r.body.unwrap_or_default().chars().take(6000).collect(),
        html_url: r.html_url,
        published_at: r.published_at,
        assets: r.assets.into_iter().filter(|a| acceptable_asset(&a.name) && a.size <= MAX_DOWNLOAD)
            .map(|a|GithubReleaseAsset{name:a.name,size:a.size,digest:a.digest}).collect(),
    });
    Ok(result)
}

#[tauri::command]
pub async fn github_release_download(app: AppHandle, repository: String, tag: String, asset_name: String, expected_digest: String, expected_size: u64, channel: String, request_id: u64) -> Result<String, String> {
    let _operation = crate::data_operation(&app)?;
    if repository != "FaboulousSan/GameDraw" { return Err("Dépôt non officiel.".into()); }
    if DOWNLOAD_BUSY.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire).is_err() { return Err("Un téléchargement est déjà en cours.".into()); }
    let _guard = DownloadGuard;
    let _=repo_parts(&repository)?;
    if parse_version(&tag).is_none() || tag.contains('/') { return Err("Version GitHub incorrecte.".into()); }
    if !acceptable_asset(&asset_name) {return Err("Seuls les fichiers Windows .exe/.msi publiés par le dépôt configuré sont téléchargeables.".into());}
    // Installed editions are authoritative; no accidental NSIS/MSI/portable crossgrade.
    let native = update_runtime_edition();
    if matches!(native, "msi" | "nsis" | "portable") && asset_edition(&asset_name) != native {
        return Err("Ce fichier ne correspond pas à l'édition de GameDraw en cours.".into());
    }
    let current = parse_version(env!("CARGO_PKG_VERSION")).ok_or("Version locale invalide.")?;
    let target = parse_version(&tag).ok_or("Tag invalide.")?;
    if target <= current { return Err("La version demandée doit être supérieure à la version locale.".into()); }
    if channel != "stable" && channel != "beta" { return Err("Canal de mise à jour invalide.".into()); }
    if channel == "stable" && target.prerelease.is_some() { return Err("Une préversion est interdite sur le canal Stable.".into()); }
    // Revalider le nom + l'URL depuis l'API à chaque téléchargement : le frontend
    // ne fournit jamais une URL arbitraire à reqwest.
    let releases=fetch_releases(&repository).await?;
    let release=releases.into_iter().find(|r| !r.draft && r.tag_name == tag && (channel == "beta" || !r.prerelease)).ok_or("Release GitHub introuvable pour ce canal.")?;
    let asset=unique_release_asset(release.assets, &asset_name)?;
    if asset.size != expected_size || expected_sha256(asset.digest.as_deref())? != expected_sha256(Some(&expected_digest))? {
        return Err("Le livrable GitHub a changé depuis sa sélection. Relance la recherche avant de télécharger.".into());
    }
    let (owner,repo)=repo_parts(&repository)?;
    let expected_prefix=format!("https://github.com/{owner}/{repo}/releases/download/");
    if !asset.browser_download_url.starts_with(&expected_prefix) {
        return Err("L'URL de téléchargement ne provient pas du dépôt configuré.".into());
    }
    let path=app.path().download_dir().map_err(|e|format!("Dossier Téléchargements : {e}"))?;
    std::fs::create_dir_all(&path).map_err(|e|format!("Accès au dossier Téléchargements : {e}"))?;
    download_to_path(&app,&path,&asset,request_id).await
}

// A release selection must resolve to one asset, even if a duplicate has an invalid size.
fn unique_release_asset(assets: Vec<AssetApi>, name: &str) -> Result<AssetApi, String> {
    let mut matching = assets.into_iter().filter(|a| a.name == name);
    let asset = matching.next().ok_or("Installateur non disponible.")?;
    if matching.next().is_some() { return Err("Livrable GitHub ambigu : nom dupliqué.".into()); }
    if asset.size == 0 || asset.size > MAX_DOWNLOAD { return Err("Installateur vide ou trop volumineux.".into()); }
    Ok(asset)
}

fn download_part_path(path: &std::path::Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".part");
    PathBuf::from(name)
}

// Same primitive as the backup/cover engine: no replacing an existing file.
fn publish_download(part: &std::path::Path, dest: &std::path::Path) -> Result<(), String> {
    crate::backup_restore::publish_backup(part, dest).map_err(|e| format!("Finalisation du téléchargement sans écrasement : {e}"))?;
    // MoveFileW consumes the source on Windows; hard_link does not elsewhere.
    #[cfg(not(windows))]
    if let Err(e) = std::fs::remove_file(part) { eprintln!("GameDraw download temporary cleanup: {e}"); }
    Ok(())
}

// The cache may contain a numbered copy created by our no-clobber downloader.
// This is a naming check only: signature, hash, size and directory checks remain mandatory.
fn download_filename(asset: &str, index: u32) -> String {
    if index == 0 { return asset.to_owned(); }
    let dot = asset.rfind('.').unwrap_or(asset.len());
    format!("{} ({index}){}", &asset[..dot], &asset[dot..])
}
pub(crate) fn cache_name_matches(local: &std::path::Path, asset: &str) -> bool {
    if !acceptable_asset(asset) { return false; }
    let Some(name) = local.file_name().and_then(|n| n.to_str()) else { return false; };
    (0..50).any(|index| name == download_filename(asset, index))
}

async fn download_to_path(app:&AppHandle,directory:&std::path::Path,asset:&AssetApi,request_id:u64)->Result<String,String> {
    let expected_hash = expected_sha256(asset.digest.as_deref())?;
    let client=client()?;
    let mut resp=client.get(&asset.browser_download_url).timeout(Duration::from_secs(300))
        .send().await.map_err(|e|format!("Téléchargement GitHub : {e}"))?;
    if !resp.status().is_success() {return Err(format!("Téléchargement refusé : HTTP {}",resp.status()));}
    if resp.content_length().is_some_and(|size| size>MAX_DOWNLOAD) { return Err("Fichier trop volumineux.".into()); }
    // Chemin nouveau : ne jamais écraser un fichier utilisateur existant.
    let mut destination=None;
    for index in 0..50 {
        let filename=download_filename(&asset.name,index);
        let candidate=directory.join(filename);
        if !candidate.exists() && !download_part_path(&candidate).exists() {destination=Some(candidate);break;}
    }
    let final_path:PathBuf=destination.ok_or("Trop de fichiers du même nom dans Téléchargements.")?;
    let part_path=download_part_path(&final_path);
    let mut file=std::fs::OpenOptions::new().write(true).create_new(true).open(&part_path)
        .map_err(|e|format!("Impossible de préparer le téléchargement : {e}"))?;
    let result:Result<(),String>=async {
        let mut hash = Sha256::new();
        let mut bytes_total=0u64;
        let mut last_reported=0u64;
        // At most 200 intermediate progress notifications, plus the final byte count.
        let report_step = (asset.size / 200).max(512 * 1024);
        let _=app.emit("gamedraw:update-download-progress",DownloadProgress{request_id,received:0,total:asset.size,phase:"receiving"});
        while let Some(chunk)=resp.chunk().await.map_err(|e|format!("Lecture réseau interrompue : {e}"))? {
            bytes_total+=chunk.len() as u64;
            if bytes_total>MAX_DOWNLOAD || bytes_total>asset.size {return Err("Taille du fichier supérieure à celle annoncée.".into());}
            hash.update(&chunk);
            file.write_all(&chunk).map_err(|e|format!("Écriture disque : {e}"))?;
            if bytes_total.saturating_sub(last_reported)>=report_step || bytes_total==asset.size {
                let _=app.emit("gamedraw:update-download-progress",DownloadProgress{request_id,received:bytes_total,total:asset.size,phase:"receiving"});
                last_reported=bytes_total;
            }
        }
        if bytes_total==0 || bytes_total!=asset.size {
            return Err(format!("Taille inattendue : {bytes_total} octets au lieu de {}.",asset.size));
        }
        let _=app.emit("gamedraw:update-download-progress",DownloadProgress{request_id,received:bytes_total,total:asset.size,phase:"verifying"});
        if format!("{:x}", hash.finalize()) != expected_hash { return Err("Empreinte SHA-256 différente de GitHub : fichier refusé.".into()); }
        file.sync_all().map_err(|e|format!("Finalisation disque : {e}"))?;
        Ok(())
    }.await;
    drop(file);
    if let Err(err)=result {let _=std::fs::remove_file(&part_path);return Err(err);}
    // Preserve the verified temporary on publication failure, never touch the destination.
    publish_download(&part_path, &final_path)?;
    Ok(final_path.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn edition_classification_is_strict() {
        for (name, edition) in [("GameDraw-PortableV1.0.9.exe", "portable"), ("Portable.exe", "portable"), ("GameDraw_1.0.9_x64-setup.exe", "nsis"), ("setup.exe", "nsis"), ("GameDraw_1.0.9_x64_en-US.msi", "msi"), ("gamedraw.exe", "unknown"), ("notportable.exe", "unknown")] {
            assert_eq!(asset_edition(name), edition);
        }
    }
    #[test] fn cached_download_requires_correct_bytes_and_directory() {
        use std::fs;
        let root = std::env::temp_dir().join(format!("gamedraw-update-cache-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir_all(root.join("downloads")).unwrap();
        let dir = root.join("downloads");
        let path = dir.join("GameDraw-PortableV1.0.9.exe");
        let digest = format!("{:x}", Sha256::digest(b"example"));
        fs::write(&path, b"example").unwrap();
        assert!(cached_file_matches(&dir, &path, &digest, 7));
        assert!(!cached_file_matches(&dir, &path, &digest, 6));
        fs::write(&path, b"changed").unwrap();
        assert!(!cached_file_matches(&dir, &path, &digest, 7));
        let outside = root.join("outside.exe");
        fs::write(&outside, b"example").unwrap();
        assert!(!cached_file_matches(&dir, &outside, &digest, 7));
        fs::remove_dir_all(&root).unwrap();
        assert!(!cached_file_matches(&dir, &path, &digest, 7));
    }
    #[test] fn digest_validation() {
        let digest = format!("sha256:{}", "A".repeat(64));
        assert_eq!(expected_sha256(Some(&digest)).unwrap(), "a".repeat(64));
        assert!(expected_sha256(None).is_err());
        assert!(expected_sha256(Some("sha256:xyz")).is_err());
    }
    #[test] fn repository_validation(){assert!(repo_parts("owner/Repo").is_ok());for bad in ["","../bad","user/repo/other","user/x%2fmal","ftp://no"]{assert!(repo_parts(bad).is_err());}}
    #[test] fn stable_tag_is_not_a_prerelease() {
        assert!(parse_version("v1.0.9").unwrap().prerelease.is_none());
        assert!(parse_version("v1.0.9-beta.1").unwrap().prerelease.is_some());
        assert!(parse_version("v1.0.9-rc.2").unwrap().prerelease.is_some());
    }
    #[test] fn versions(){assert!(parse_version("v1.0.6").unwrap()>parse_version("1.0.5").unwrap());assert!(parse_version("1.0.5").unwrap()>parse_version("1.0.5-beta.2").unwrap());assert!(parse_version("1.0.5-beta.11").unwrap()>parse_version("1.0.5-beta.2").unwrap());}
    #[test] fn cache_names_match_only_downloaded_copies() {
        use std::path::Path;
        for asset in ["GameDraw-PortableV1.0.9.exe", "GameDraw_1.0.9_x64-setup.exe", "GameDraw_1.0.9_x64_en-US.msi"] {
            for i in 0..50 { assert!(cache_name_matches(Path::new(&download_filename(asset,i)),asset)); }
            for i in [50,100] { assert!(!cache_name_matches(Path::new(&download_filename(asset,i)),asset)); }
            assert!(!cache_name_matches(Path::new("other.exe"),asset));
            let wrong=download_filename(asset,1).replace(" (1)"," (01)");
            assert!(!cache_name_matches(Path::new(&wrong),asset));
        }
        assert!(!cache_name_matches(Path::new("CON.exe"),"CON.exe"));
    }
    #[test] fn download_publication_never_replaces_late_destination() {
        let root = std::env::temp_dir().join(format!("gd-download-publish-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir(&root).unwrap();
        let dest = root.join("GameDraw-PortableV1.0.9.exe");
        let part = download_part_path(&dest);
        std::fs::write(&part, b"verified").unwrap();
        std::fs::write(&dest, b"existing").unwrap();
        assert!(publish_download(&part, &dest).is_err());
        assert_eq!(std::fs::read(&dest).unwrap(), b"existing");
        assert_eq!(std::fs::read(&part).unwrap(), b"verified");
        std::fs::remove_file(&dest).unwrap();
        publish_download(&part, &dest).unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b"verified");
        assert!(!part.exists());
        std::fs::remove_dir_all(&root).unwrap();
    }
    #[test] fn release_selection_rejects_duplicate_and_invalid_assets() {
        let asset = |name: &str, size| AssetApi { name: name.into(), size, browser_download_url: String::new(), digest: None };
        let name = "GameDraw-PortableV1.0.9.exe";
        assert_eq!(unique_release_asset(vec![asset(name, 10), asset("other.exe", 20)], name).unwrap().size, 10);
        assert!(unique_release_asset(vec![asset(name, 10), asset(name, 0)], name).is_err());
        assert!(unique_release_asset(vec![asset(name, 0)], name).is_err());
        assert!(unique_release_asset(vec![asset(name, MAX_DOWNLOAD + 1)], name).is_err());
        assert!(unique_release_asset(vec![asset("other.exe", 10)], name).is_err());
    }
    #[test] fn asset_filter(){
        for name in ["GameDraw_1.0.7_x64-setup.exe", "GameDraw-PortableV1.0.7.exe", "MonInstallateur.exe", "Setup Windows.msi"] {
            assert!(acceptable_asset(name), "asset valide : {name}");
        }
        for name in ["GameDraw.bat", "../GameDraw.exe", "foo\\bar.exe", "CON.exe", "CON .exe", "LPT1.msi", "COM1 .exe", "unsafe..exe", "foo.exe ", "example.exe.zip"] {
            assert!(!acceptable_asset(name), "asset dangereux : {name}");
        }
    }
}
