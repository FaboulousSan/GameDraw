//! Restauration de sauvegardes GameDraw : extraction preflight et bascule de dossier.
//! C5 / v1.0.7 : aucune écriture dans les données actives avant la validation complète.
//! Le ZIP est une sauvegarde complète du dossier app_data_dir, pas un ZIP de bibliothèque.
use std::collections::{HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_ENTRIES: usize = 20_000;
const MAX_FILE_BYTES: u64 = 512 * 1024 * 1024;
const MAX_TOTAL_BYTES: u64 = 4 * 1024 * 1024 * 1024;
const MAX_REL_PATH_BYTES: usize = 768;
const MAX_DEPTH: usize = 32;

#[derive(Clone)]
struct EntryPlan { index: usize, rel: PathBuf, is_dir: bool, size: u64 }

/// Nettoie un chemin d'archive portable y compris sur Windows. Rejette aussi
/// les collisions de casse et chemins qui deviennent des noms spéciaux Win32.
pub(crate) fn valid_rel(name: &str) -> Result<(PathBuf, String), String> {
    if name.is_empty() || name.len() > MAX_REL_PATH_BYTES || name.starts_with('/') ||
        name.contains('\\') || name.contains('\0') { return Err(format!("Chemin ZIP dangereux ou trop long : {name:?}")); }
    let mut rel = PathBuf::new();
    let mut normalized = Vec::new();
    for part in name.trim_end_matches('/').split('/') {
        if part.is_empty() || part == "." || part == ".." || part.len() > 240 ||
            part.ends_with('.') || part.ends_with(' ') ||
            part.chars().any(|c| c.is_control() || "<>:\"|?*".contains(c)) {
            return Err(format!("Chemin ZIP non portable : {name:?}"));
        }
        let device = part.split('.').next().unwrap_or("").to_ascii_uppercase();
        if matches!(device.as_str(), "CON" | "PRN" | "AUX" | "NUL" |
            "COM1" | "COM2" | "COM3" | "COM4" | "COM5" | "COM6" | "COM7" | "COM8" | "COM9" |
            "LPT1" | "LPT2" | "LPT3" | "LPT4" | "LPT5" | "LPT6" | "LPT7" | "LPT8" | "LPT9") {
            return Err(format!("Nom réservé Windows dans le ZIP : {name:?}"));
        }
        rel.push(part);
        normalized.push(part.to_lowercase());
        if normalized.len() > MAX_DEPTH { return Err("Archive ZIP : dossiers imbriqués trop profondément".into()); }
    }
    if normalized.is_empty() { return Err("Chemin ZIP vide".into()); }
    Ok((rel, normalized.join("/")))
}

const ROOT_JSON: [&str; 5] = ["config.json", "plateformes.json", "session.json", "historique.json", "badges.json"];

// A nested JSON cannot establish that this is a GameDraw profile. Reject
// directories (including implicit parents) occupying an expected file slot.
fn profile_entry(key: &str, is_dir: bool) -> Result<bool, String> {
    let parts: Vec<&str> = key.split('/').collect();
    if ROOT_JSON.contains(&parts[0]) {
        if is_dir || parts.len() != 1 { return Err("Fichier JSON de profil attendu".into()); }
        return Ok(true);
    }
    if parts[0] == "jeux" {
        if parts.len() == 1 {
            if !is_dir { return Err("Dossier jeux attendu".into()); }
        } else if parts[1].ends_with(".json") {
            if is_dir || parts.len() != 2 { return Err("Fichier de bibliothèque attendu".into()); }
            return Ok(true);
        }
    }
    Ok(false)
}

fn inspect_zip<R: Read + io::Seek>(archive: &mut zip::ZipArchive<R>) -> Result<Vec<EntryPlan>, String> {
    if archive.len() == 0 || archive.len() > MAX_ENTRIES { return Err("Archive ZIP vide ou trop de fichiers".into()); }
    let mut entries = Vec::with_capacity(archive.len());
    let mut total: u64 = 0;
    // true = dossier (explicite/implicite), false = fichier
    let mut seen: HashMap<String, bool> = HashMap::new();
    let mut explicit = HashSet::new();
    let mut recognized = false;
    for i in 0..archive.len() {
        // by_index_raw lit seulement les métadonnées : compatible avec entrées AES.
        let entry = archive.by_index_raw(i).map_err(|e| format!("Entrée ZIP #{i} illisible : {e}"))?;
        if entry.unix_mode().is_some_and(|m| {
            let kind = m & 0o170000;
            kind != 0 && kind != 0o040000 && kind != 0o100000
        }) { return Err(format!("Liens et fichiers spéciaux interdits : {}", entry.name())); }
        let is_dir = entry.is_dir();
        let (rel, key) = valid_rel(entry.name())?;
        // A normal backup is taken outside the exclusive draw commit. Never
        // install a pending journal from an imported backup over active data.
        if key == ".gamedraw-draw-pending.json" {
            return Err("Sauvegarde contenant un tirage inachevé : récupère-le dans son dossier d’origine avant export.".into());
        }
        if entry.enclosed_name().is_none() { return Err(format!("Chemin hors dossier : {}", entry.name())); }
        if !explicit.insert(key.clone()) { return Err(format!("Nom dupliqué dans le ZIP : {}", entry.name())); }
        recognized |= profile_entry(&key, is_dir)?;
        let parts: Vec<&str> = key.split('/').collect();
        for depth in 1..parts.len() {
            let parent = parts[..depth].join("/");
            if matches!(seen.get(&parent), Some(false)) {
                return Err(format!("Conflit fichier/dossier ZIP : {}", entry.name()));
            }
            seen.insert(parent, true);
        }
        if seen.contains_key(&key) && !is_dir { return Err(format!("Conflit dossier/fichier ZIP : {}", entry.name())); }
        if seen.insert(key.clone(), is_dir).is_some_and(|prev| !prev) {
            return Err(format!("Conflit ZIP : {}", entry.name()));
        }
        if !is_dir {
            if entry.size() > MAX_FILE_BYTES { return Err(format!("Fichier ZIP trop gros : {}", entry.name())); }
            total = total.checked_add(entry.size()).ok_or("Taille ZIP trop importante")?;
            if total > MAX_TOTAL_BYTES { return Err("Archive décompressée trop volumineuse (4 Gio max)".into()); }
        }
        entries.push(EntryPlan { index: i, rel, is_dir, size: entry.size() });
    }
    if !recognized { return Err("Cette archive ne ressemble pas à une sauvegarde complète GameDraw (fichiers attendus absents).".into()); }
    Ok(entries)
}

pub(crate) fn new_sibling(root: &Path, label: &str, create: bool) -> Result<PathBuf, String> {
    let parent = root.parent().ok_or("Dossier de données sans parent")?;
    let basename = root.file_name().and_then(|s| s.to_str()).ok_or("Dossier de données invalide")?;
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_nanos();
    for index in 0..100 {
        let path = parent.join(format!(".{basename}-{label}-{}-{nanos}-{index}", std::process::id()));
        if create {
            match fs::create_dir(&path) {
                Ok(()) => return Ok(path),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(format!("Création dossier de préparation : {e}")),
            }
        } else if !path.exists() { return Ok(path); }
    }
    Err("Impossible de réserver un dossier de restauration unique".into())
}

fn validate_json(stage: &Path) -> Result<(), String> {
    for name in ["config.json", "plateformes.json", "session.json", "historique.json", "badges.json"] {
        let path = stage.join(name);
        if path.exists() {
            let f = File::open(&path).map_err(|e| e.to_string())?;
            let value: serde_json::Value = serde_json::from_reader(io::BufReader::new(f))
                .map_err(|e| format!("{name} invalide : {e}"))?;
            let correct = if name == "plateformes.json" { value.is_array() } else { value.is_object() };
            if !correct { return Err(format!("{name} : structure JSON inattendue")); }
        }
    }
    let games = stage.join("jeux");
    if games.exists() {
        for item in fs::read_dir(&games).map_err(|e| e.to_string())? {
            let item = item.map_err(|e| e.to_string())?;
            if item.path().file_name().and_then(|name| name.to_str()).is_some_and(|name| name.to_ascii_lowercase().ends_with(".json")) {
                let value: serde_json::Value = serde_json::from_reader(io::BufReader::new(File::open(item.path()).map_err(|e| e.to_string())?))
                    .map_err(|e| format!("Bibliothèque {:?} invalide : {e}", item.file_name()))?;
                if !value.get("jeux").is_some_and(|v| v.is_array()) {
                    return Err(format!("Bibliothèque {:?} : champ jeux manquant", item.file_name()));
                }
            }
        }
    }
    Ok(())
}

pub(crate) fn pending_marker(root: &Path) -> Result<PathBuf, String> {
    let parent = root.parent().ok_or("Dossier de données sans parent")?;
    let basename = root.file_name().and_then(|s| s.to_str()).ok_or("Nom de données invalide")?;
    Ok(parent.join(format!(".{basename}-restore-pending")))
}

/// Écrit et synchronise le marqueur avec un descripteur OUVERT EN ÉCRITURE.
/// Sur Windows, FlushFileBuffers (sync_all) appelé sur File::open (lecture seule)
/// peut renvoyer ERROR_ACCESS_DENIED (os error 5).
/// create_new interdit de remplacer un marqueur de récupération existant.
fn write_pending_marker(marker: &Path, previous: &Path) -> Result<(), String> {
    let name = previous.file_name().ok_or("Nom de récupération invalide")?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(marker)
        .map_err(|e| format!("Création du marqueur de récupération : {e}"))?;
    let result = file.write_all(name.to_string_lossy().as_bytes())
        .and_then(|_| file.sync_all());
    // Libérer le handle avant toute suppression ou bascule de dossiers Windows.
    drop(file);
    if let Err(e) = result {
        let _ = fs::remove_file(marker);
        return Err(format!("Synchronisation du marqueur de récupération : {e}"));
    }
    Ok(())
}

/// Publish a completed file without replacing an existing backup, even if it
/// appeared after preflight. Both names are in the same destination directory.
#[cfg(windows)]
pub(crate) fn publish_backup(source: &Path, dest: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    extern "system" { fn MoveFileW(existing: *const u16, new: *const u16) -> i32; }
    let wide = |p: &Path| p.as_os_str().encode_wide().chain(std::iter::once(0)).collect::<Vec<_>>();
    let a = wide(source); let b = wide(dest);
    if unsafe { MoveFileW(a.as_ptr(), b.as_ptr()) } == 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
}
#[cfg(not(windows))]
pub(crate) fn publish_backup(source: &Path, dest: &Path) -> io::Result<()> {
    fs::hard_link(source, dest)
}

pub(crate) fn path_within(path: &Path, root: &Path) -> bool {
    #[cfg(windows)]
    { let p = path.to_string_lossy().to_lowercase(); let r = root.to_string_lossy().to_lowercase();
      p == r || p.starts_with(&format!("{}\\", r.trim_end_matches('\\'))) }
    #[cfg(not(windows))]
    { path.starts_with(root) }
}

pub(crate) fn reject_special(metadata: &fs::Metadata) -> Result<(), String> {
    if metadata.file_type().is_symlink() || !(metadata.is_file() || metadata.is_dir()) {
        return Err("Lien ou fichier spécial interdit dans la sauvegarde".into());
    }
    #[cfg(windows)]
    { use std::os::windows::fs::MetadataExt;
      if metadata.file_attributes() & 0x400 != 0 { return Err("Point de réanalyse Windows interdit dans la sauvegarde".into()); } }
    Ok(())
}

/// The caller holds the exclusive data gate for the entire operation. Never
/// write inside AppData, never truncate an older backup, and verify the actual
/// completed archive (including decryption and CRC) before publishing it.
pub fn export_backup(root: &Path, destination: &Path, password: Option<&str>) -> Result<(), String> {
    if present_metadata(&pending_marker(root)?)?.is_some() || crate::draw_transaction::pending(root)? {
        return Err("Récupération des données nécessaire avant sauvegarde".into());
    }
    if !real_directory(root)? { return Err("Dossier de données absent".into()); }
    let root = fs::canonicalize(root).map_err(|e| format!("Dossier de données : {e}"))?;
    let parent = destination.parent().filter(|p| !p.as_os_str().is_empty()).ok_or("Destination absolue requise")?;
    if !destination.is_absolute() { return Err("Destination absolue requise".into()); }
    let parent = fs::canonicalize(parent).map_err(|e| format!("Dossier de destination : {e}"))?;
    if path_within(&parent, &root) { return Err("Choisis un dossier hors des données GameDraw".into()); }
    let name = destination.file_name().and_then(|n| n.to_str()).ok_or("Nom de sauvegarde invalide")?;
    valid_rel(name)?;
    if !name.to_ascii_lowercase().ends_with(".zip") { return Err("Extension .zip requise".into()); }
    let destination = parent.join(name);
    match fs::symlink_metadata(&destination) {
        Ok(_) => return Err("Une sauvegarde ou un fichier existe déjà : choisis un autre nom".into()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => (),
        Err(e) => return Err(format!("Destination inaccessible : {e}")),
    }
    let password = password.filter(|p| !p.trim().is_empty());
    let stage = new_sibling(&destination, "export-stage", true)?;
    let temporary = stage.join("backup.part");
    let result = (|| -> Result<(), String> {
        let file = OpenOptions::new().write(true).create_new(true).open(&temporary).map_err(|e| e.to_string())?;
        let mut zip = zip::ZipWriter::new(file);
        let options: zip::write::FileOptions<()> = zip::write::FileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        let mut count = 0usize;
        let mut total = 0u64;
        for entry in walkdir::WalkDir::new(&root).min_depth(1).follow_links(false) {
            let entry = entry.map_err(|e| format!("Parcours incomplet : {e}"))?;
            let meta = fs::symlink_metadata(entry.path()).map_err(|e| e.to_string())?;
            reject_special(&meta)?;
            let rel = entry.path().strip_prefix(&root).map_err(|e| e.to_string())?;
            let name = rel.to_str().ok_or("Nom non Unicode dans les données")?.replace('\\', "/");
            valid_rel(&name)?;
            count += 1;
            if count > MAX_ENTRIES { return Err("Trop de fichiers pour une sauvegarde restaurable".into()); }
            if meta.is_dir() {
                zip.add_directory(format!("{name}/"), options.clone()).map_err(|e| e.to_string())?;
            } else {
                if meta.len() > MAX_FILE_BYTES { return Err(format!("Fichier trop volumineux : {name}")); }
                total = total.checked_add(meta.len()).ok_or("Taille ZIP trop importante")?;
                if total > MAX_TOTAL_BYTES { return Err("Sauvegarde décompressée trop volumineuse (4 Gio max)".into()); }
                let file = File::open(entry.path()).map_err(|e| e.to_string())?;
                let opt = match password { Some(pw) => options.clone().with_aes_encryption(zip::AesMode::Aes256, pw), None => options.clone() };
                zip.start_file(&name, opt).map_err(|e| e.to_string())?;
                let copied = io::copy(&mut file.take(meta.len() + 1), &mut zip).map_err(|e| e.to_string())?;
                if copied != meta.len() { return Err(format!("Fichier modifié pendant la sauvegarde : {name}")); }
            }
        }
        validate_json(&root)?;
        let file = zip.finish().map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
        drop(file);
        let mut archive = zip::ZipArchive::new(File::open(&temporary).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        let plan = inspect_zip(&mut archive)?;
        for item in plan.iter().filter(|item| !item.is_dir) {
            let mut entry = match password {
                Some(pw) => archive.by_index_decrypt(item.index, pw.as_bytes()),
                None => archive.by_index(item.index),
            }.map_err(|e| format!("Vérification de la sauvegarde : {e}"))?;
            let copied = io::copy(&mut entry.by_ref().take(item.size + 1), &mut io::sink()).map_err(|e| e.to_string())?;
            if copied != item.size { return Err("Taille incohérente après relecture du ZIP".into()); }
        }
        drop(archive);
        publish_backup(&temporary, &destination).map_err(|e| format!("Publication sans écrasement impossible : {e}"))?;
        Ok(())
    })();
    // The final destination is never removed, even after a publishing error.
    let _ = fs::remove_dir_all(&stage);
    result
}

/// Diagnostic autonome en lecture seule. Ne crée ni stage, ni journal de restauration.
/// Le résultat n'est pas une autorisation de restaurer : import_backup revalide le ZIP.
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInspection {
    pub files: usize,
    pub directories: usize,
    pub bytes: u64,
    pub json_checked: usize,
    pub libraries: usize,
    pub games: u64,
    pub has_config: bool,
    pub has_platforms: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comparison: Option<BackupComparison>,
    #[serde(skip)]
    identities: Option<LibraryIdentities>,
}

// Diagnostic volontairement borné : les archives avec JSON plus volumineux
// restent restaurables selon les règles historiques, mais ne sont pas certifiées ici.
const INSPECTION_MAX_JSON_BYTES: u64 = 32 * 1024 * 1024;

// Compare membership and selected stored fields, without retaining their raw values.
// This optional preview must not weaken the existing ZIP inspection contract.
const COMPARISON_MAX_GAMES: usize = 20_000;
const COMPARISON_MAX_JSON_TOTAL: u64 = 64 * 1024 * 1024;
#[derive(Debug, Default)]
struct LibraryIdentities {
    libraries: HashSet<String>,
    games: HashSet<(String, String)>,
    details: HashMap<(String, String), GameFieldFingerprints>,
}
// Fixed-size fingerprints bound memory even for very long comments. Missing,
// null and explicit defaults are distinct: this is a stored-field comparison,
// not an emulation of frontend migrations. No fingerprints are serialized.
const GAME_FIELD_GROUPS: [&[&str]; 6] = [
    &["envieDeFaire", "coupDeCoeur"],
    &["statut", "dejaFait", "typeFin", "complete100", "defis"],
    &["note"],
    &["heuresJouees"],
    &["cover", "steamAppId", "steamGridArtworkId"],
    &["nom", "tags", "description", "commentaire"],
];
type GameFieldFingerprints = [[u8; 32]; 6];
fn canonical_game_field(value: &serde_json::Value) -> serde_json::Value {
    use serde_json::Value;
    match value {
        Value::Array(values) => Value::Array(values.iter().map(canonical_game_field).collect()),
        Value::Object(map) => {
            // Sort explicitly even when a transitive crate enables preserve_order.
            let mut keys: Vec<_> = map.keys().collect();
            keys.sort_unstable();
            Value::Object(keys.into_iter().map(|key| (key.clone(), canonical_game_field(&map[key]))).collect())
        }
        other => other.clone(),
    }
}
fn game_field_fingerprints(game: &serde_json::Value) -> Result<GameFieldFingerprints, String> {
    use sha2::{Digest, Sha256};
    let mut result = [[0u8; 32]; 6];
    for (index, fields) in GAME_FIELD_GROUPS.iter().enumerate() {
        let values: Vec<_> = fields.iter().map(|field| {
            let value = game.get(*field);
            (value.is_some(), value.map(canonical_game_field))
        }).collect();
        let bytes = serde_json::to_vec(&values).map_err(|_| "Champs non comparables".to_string())?;
        result[index] = Sha256::digest(&bytes).into();
    }
    Ok(result)
}
#[derive(Debug, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct BackupFieldComparison {
    compared_games: usize,
    changed_games: usize,
    unchanged_games: usize,
    favorites: usize,
    progress: usize,
    ratings: usize,
    playtime: usize,
    cover_references: usize,
    game_information: usize,
}
impl BackupFieldComparison {
    fn add(&mut self, backup: &GameFieldFingerprints, current: &GameFieldFingerprints) {
        self.compared_games += 1;
        let changes: [usize; 6] = std::array::from_fn(|i| if backup[i] != current[i] { 1 } else { 0 });
        self.favorites += changes[0]; self.progress += changes[1]; self.ratings += changes[2];
        self.playtime += changes[3]; self.cover_references += changes[4]; self.game_information += changes[5];
        if changes.contains(&1) { self.changed_games += 1; } else { self.unchanged_games += 1; }
    }
}
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupComparison {
    current_libraries: usize,
    current_games: usize,
    common_libraries: usize,
    current_only_libraries: usize,
    backup_only_libraries: usize,
    common_games: usize,
    current_only_games: usize,
    backup_only_games: usize,
    fields: BackupFieldComparison,
}
impl LibraryIdentities {
    fn add(&mut self, filename: &str, value: &serde_json::Value) -> Result<(), String> {
        let invalid = || "Identités de bibliothèque non comparables".to_string();
        let (platform, extension) = filename.rsplit_once('.').ok_or_else(invalid)?;
        if !extension.eq_ignore_ascii_case("json") { return Err(invalid()); }
        crate::cover_utils::safe_id(platform)?;
        if value.get("platformId").and_then(|v| v.as_str()) != Some(platform) { return Err(invalid()); }
        let games = value.get("jeux").and_then(|v| v.as_array()).ok_or_else(invalid)?;
        if self.libraries.len() >= MAX_ENTRIES || games.len() > COMPARISON_MAX_GAMES.saturating_sub(self.games.len()) { return Err(invalid()); }
        if !self.libraries.insert(platform.to_owned()) { return Err(invalid()); }
        // Reject case aliases conservatively, including on Linux, instead of guessing.
        let mut folded = HashSet::new();
        for game in games {
            let id = game.get("id").and_then(|v| v.as_str()).ok_or_else(invalid)?;
            crate::cover_utils::safe_id(id)?;
            if !folded.insert(id.to_ascii_lowercase()) || !self.games.insert((platform.to_owned(), id.to_owned())) { return Err(invalid()); }
            self.details.insert((platform.to_owned(), id.to_owned()), game_field_fingerprints(game)?);
        }
        Ok(())
    }
    fn compare(&self, current: &Self) -> BackupComparison {
        let common_libraries = self.libraries.intersection(&current.libraries).count();
        let common_games = self.games.intersection(&current.games).count();
        let mut fields = BackupFieldComparison::default();
        for identity in self.games.intersection(&current.games) {
            // add() constructs both indices together; failed snapshots are discarded.
            fields.add(&self.details[identity], &current.details[identity]);
        }
        BackupComparison {
            fields,
            current_libraries: current.libraries.len(), current_games: current.games.len(),
            common_libraries, current_only_libraries: current.libraries.len() - common_libraries,
            backup_only_libraries: self.libraries.len() - common_libraries,
            common_games, current_only_games: current.games.len() - common_games,
            backup_only_games: self.games.len() - common_games,
        }
    }
}
fn current_identities(root: &Path) -> Result<LibraryIdentities, String> {
    if !can_resume(root)? { return Err("Profil non disponible pour la comparaison".into()); }
    let mut identities = LibraryIdentities::default();
    let mut budget = COMPARISON_MAX_JSON_TOTAL;
    let dir = root.join("jeux");
    if !real_directory(&dir)? { return Ok(identities); }
    let mut folded = HashSet::new();
    for (index, item) in fs::read_dir(&dir).map_err(|e| e.to_string())?.enumerate() {
        if index >= MAX_ENTRIES { return Err("Trop de fichiers de bibliothèque".into()); }
        let path = item.map_err(|e| e.to_string())?.path();
        let meta = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
        reject_special(&meta)?;
        if !meta.is_file() { return Err("Entrée de bibliothèque inattendue".into()); }
        let filename = path.file_name().and_then(|n| n.to_str()).ok_or("Nom non UTF-8")?;
        if !filename.to_ascii_lowercase().ends_with(".json") { continue; }
        if !folded.insert(filename.to_ascii_lowercase()) || meta.len() > INSPECTION_MAX_JSON_BYTES || meta.len() > budget {
            return Err("Limite ou collision de bibliothèque".into());
        }
        let mut file = File::open(&path).map_err(|e| e.to_string())?;
        let before = file.metadata().map_err(|e| e.to_string())?;
        if before.len() != meta.len() { return Err("Bibliothèque modifiée".into()); }
        let mut raw = Vec::new();
        (&mut file).take(meta.len() + 1).read_to_end(&mut raw).map_err(|e| e.to_string())?;
        let after = file.metadata().map_err(|e| e.to_string())?;
        if raw.len() as u64 != meta.len() || before.len() != after.len() || before.modified().ok() != after.modified().ok() { return Err("Bibliothèque modifiée".into()); }
        budget -= meta.len();
        let value = serde_json::from_slice(&raw).map_err(|_| "JSON de bibliothèque invalide")?;
        identities.add(filename, &value)?;
    }
    if !can_resume(root)? { return Err("Profil en récupération".into()); }
    Ok(identities)
}
impl BackupInspection {
    // Caller holds the same exclusive native gate for both reads. No paths or IDs
    // are serialized; a failed optional comparison leaves the ZIP check intact.
    pub fn compare_with_profile(mut self, root: &Path) -> Self {
        if let Some(identities) = self.identities.take() {
            if let Ok(current) = current_identities(root) {
                self.comparison = Some(identities.compare(&current));
            }
        }
        self
    }
}

pub fn inspect_backup(source: &Path, password: Option<&str>) -> Result<BackupInspection, String> {
    if !source.is_absolute() { return Err("Chemin absolu de sauvegarde requis".into()); }
    let meta = fs::symlink_metadata(source).map_err(|_| "Sauvegarde inaccessible")?;
    reject_special(&meta)?;
    if !meta.is_file() { return Err("Fichier de sauvegarde attendu".into()); }
    let file = File::open(source).map_err(|_| "Ouverture de sauvegarde impossible")?;
    let before = file.metadata().map_err(|_| "Métadonnées de sauvegarde indisponibles")?;
    let mut archive = zip::ZipArchive::new(file).map_err(|_| "ZIP illisible")?;
    let plan = inspect_zip(&mut archive).map_err(|_| "Structure ZIP non admissible")?;
    let mut report = BackupInspection { files: 0, directories: 0, bytes: 0, json_checked: 0,
        libraries: 0, games: 0, has_config: false, has_platforms: false, comparison: None, identities: Some(LibraryIdentities::default()) };
    for item in &plan {
        if item.is_dir { report.directories += 1; continue; }
        let key = item.rel.to_string_lossy().replace('\\', "/").to_lowercase();
        let library = key.starts_with("jeux/") && key.ends_with(".json") && key.split('/').count() == 2;
        let known_json = library || ["config.json", "plateformes.json", "session.json", "historique.json", "badges.json"].contains(&key.as_str());
        if known_json && item.size > INSPECTION_MAX_JSON_BYTES {
            return Err("Diagnostic incomplet : JSON supérieur à 32 Mio".into());
        }
        let entry = match password.filter(|p| !p.trim().is_empty()) {
            Some(pw) => archive.by_index_decrypt(item.index, pw.as_bytes()),
            None => archive.by_index(item.index),
        }.map_err(|_| "Lecture ou déchiffrement ZIP impossible")?;
        let mut reader = entry.take(item.size + 1);
        let count = if known_json {
            let mut raw = Vec::new();
            let count = reader.read_to_end(&mut raw).map_err(|_| "Contenu ZIP illisible ou altéré")? as u64;
            if count != item.size { return Err("Taille ZIP incohérente".into()); }
            let value: serde_json::Value = serde_json::from_slice(&raw).map_err(|_| "JSON de sauvegarde invalide")?;
            if library {
                let games = value.get("jeux").and_then(|v| v.as_array()).ok_or("Bibliothèque sans tableau jeux")?;
                report.libraries += 1;
                report.games = report.games.checked_add(games.len() as u64).ok_or("Compteur de jeux trop important")?;
                if let Some(mut identities) = report.identities.take() {
                    if let Some(filename) = item.rel.file_name().and_then(|n| n.to_str()) {
                        if identities.add(filename, &value).is_ok() { report.identities = Some(identities); }
                    }
                }
            } else if key == "plateformes.json" {
                if !value.is_array() { return Err("Structure des plateformes invalide".into()); }
                report.has_platforms = true;
            } else {
                if !value.is_object() { return Err("Structure JSON inattendue".into()); }
                if key == "config.json" { report.has_config = true; }
            }
            report.json_checked += 1;
            count
        } else {
            io::copy(&mut reader, &mut io::sink()).map_err(|_| "Contenu ZIP illisible ou altéré")?
        };
        if count != item.size { return Err("Taille ZIP incohérente".into()); }
        report.files += 1;
        report.bytes = report.bytes.checked_add(count).ok_or("Taille ZIP excessive")?;
    }
    let after = archive.into_inner().metadata().map_err(|_| "Métadonnées de sauvegarde indisponibles")?;
    if before.len() != after.len() || before.modified().ok() != after.modified().ok() {
        return Err("Sauvegarde modifiée pendant le diagnostic".into());
    }
    Ok(report)
}

/// Réserve une copie de repli du dossier actif. La copie n'est pas supprimée
/// après succès et reste réutilisable manuellement. Bascule par renames sur le
/// même volume ; si Windows bloque la bascule, les données actives sont intactes.
pub fn import_backup(root: &Path, source: &Path, password: Option<&str>) -> Result<Option<PathBuf>, String> {
    if present_metadata(&pending_marker(root)?)?.is_some() || crate::draw_transaction::pending(root)? {
        return Err("Récupération des données nécessaire avant restauration".into());
    }
    real_directory(root)?;
    let parent = root.parent().ok_or("Dossier GameDraw invalide")?;
    fs::create_dir_all(parent).map_err(|e| format!("Accès au dossier de données : {e}"))?;
    if !source.is_absolute() { return Err("Chemin absolu de sauvegarde requis".into()); }
    let meta = fs::symlink_metadata(source).map_err(|_| "Sauvegarde inaccessible")?;
    reject_special(&meta)?;
    if !meta.is_file() { return Err("Fichier de sauvegarde attendu".into()); }
    let file = File::open(source).map_err(|e| format!("Ouverture du ZIP : {e}"))?;
    let before = file.metadata().map_err(|_| "Métadonnées de sauvegarde indisponibles")?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("Lecture ZIP : {e}"))?;
    let plan = inspect_zip(&mut archive)?;
    let stage = new_sibling(root, "restore-stage", true)?;
    // La fermeture du stage est best-effort si la validation ou la décompression échoue.
    let stage_result: Result<(), String> = (|| {
        let mut written = 0u64;
        for entry_plan in &plan {
            let dest = stage.join(&entry_plan.rel);
            if entry_plan.is_dir {
                fs::create_dir_all(&dest).map_err(|e| format!("Dossier ZIP : {e}"))?;
                continue;
            }
            let mut entry = match password.filter(|p| !p.trim().is_empty()) {
                Some(pw) => archive.by_index_decrypt(entry_plan.index, pw.as_bytes())
                    .map_err(|e| format!("Déchiffrement ZIP impossible (mot de passe ?) : {e}"))?,
                None => archive.by_index(entry_plan.index)
                    .map_err(|e| format!("Lecture ZIP impossible (archive chiffrée sans mot de passe ?) : {e}"))?,
            };
            if let Some(parent) = dest.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
            let mut out = File::create(&dest).map_err(|e| format!("Écriture préparation : {e}"))?;
            // Ne jamais accepter plus d'octets que le maximum déclaré ; lecture en flux.
            let allowed = entry_plan.size.min(MAX_FILE_BYTES);
            let count = io::copy(&mut entry.by_ref().take(allowed + 1), &mut out)
                .map_err(|e| format!("ZIP corrompu ou mauvais mot de passe ({:?}) : {e}", entry_plan.rel))?;
            if count != entry_plan.size { return Err(format!("Taille ZIP incohérente : {:?}", entry_plan.rel)); }
            written = written.checked_add(count).ok_or("Données ZIP trop volumineuses")?;
            if written > MAX_TOTAL_BYTES { return Err("Limite ZIP décompressée atteinte".into()); }
            out.sync_all().map_err(|e| format!("Synchronisation fichier extrait : {e}"))?;
        }
        if !known_data_exists(&stage)? { return Err("Aucune donnée GameDraw reconnue après extraction".into()); }
        validate_json(&stage)?;
        let after = archive.into_inner().metadata().map_err(|_| "Métadonnées de sauvegarde indisponibles")?;
        if before.len() != after.len() || before.modified().ok() != after.modified().ok() {
            return Err("Sauvegarde modifiée pendant la préparation".into());
        }
        Ok(())
    })();
    if let Err(e) = stage_result {
        let _ = fs::remove_dir_all(&stage);
        return Err(format!("Restauration annulée avant modification des données : {e}"));
    }

    let rollback = if root.exists() {
        match new_sibling(root, "pre-restore", false) {
            Ok(previous) => Some(previous),
            Err(e) => { let _ = fs::remove_dir_all(&stage); return Err(e); }
        }
    } else { None };
    let marker = match pending_marker(root) {
        Ok(marker) => marker,
        Err(e) => { let _ = fs::remove_dir_all(&stage); return Err(e); }
    };
    if let Some(previous) = &rollback {
        // Marqueur de transaction durable : ne jamais écraser un marqueur existant.
        // Utiliser le MÊME handle inscriptible pour écrire et sync_all (Windows).
        if let Err(e) = write_pending_marker(&marker, previous) {
            let _ = fs::remove_dir_all(&stage);
            return Err(format!("Données actuelles non modifiées : {e}"));
        }
        if let Err(e) = fs::rename(root, previous) {
            let _ = fs::remove_file(&marker);
            let _ = fs::remove_dir_all(&stage);
            return Err(format!("Données actuelles non modifiées : déplacement de protection impossible : {e}"));
        }
    }
    if let Err(e) = fs::rename(&stage, root) {
        let _ = fs::remove_dir_all(&stage);
        if let Some(previous) = &rollback {
            if let Err(recovery_error) = fs::rename(previous, root) {
                return Err(format!("ÉCHEC CRITIQUE : activation impossible ({e}). Données précédentes conservées dans {previous:?}, récupération automatique impossible ({recovery_error}). Ne pas relancer l'application avant récupération manuelle."));
            }
        }
        let _ = fs::remove_file(&marker);
        return Err(format!("Restauration annulée, anciennes données conservées : {e}"));
    }
    if rollback.is_some() {
        // Activation has already committed. Do not turn cleanup failure into
        // a retryable restore error: the caller must seal and restart.
        if let Err(e) = fs::remove_file(&marker) {
            eprintln!("[GameDraw] Données activées ; nettoyage du marqueur : {e}. Redémarrage nécessaire.");
        }
    }

    Ok(rollback)
}

/// Distinguish missing from inaccessible, and do not follow a symlink.
fn present_metadata(path: &Path) -> Result<Option<fs::Metadata>, String> {
    match fs::symlink_metadata(path) {
        Ok(meta) => Ok(Some(meta)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("Accès à {path:?} : {e}")),
    }
}
fn real_directory(path: &Path) -> Result<bool, String> {
    match present_metadata(path)? {
        Some(meta) => { reject_special(&meta)?; if !meta.is_dir() { return Err(format!("Dossier attendu : {path:?}")); } Ok(true) },
        None => Ok(false),
    }
}
fn known_data_exists(root: &Path) -> Result<bool, String> {
    let mut found = false;
    for name in ["config.json", "plateformes.json", "session.json", "historique.json", "badges.json"] {
        if let Some(meta) = present_metadata(&root.join(name))? {
            reject_special(&meta)?;
            if !meta.is_file() { return Err(format!("Fichier de données attendu : {name}")); }
            found = true;
        }
    }
    let games = root.join("jeux");
    if real_directory(&games)? {
        for item in fs::read_dir(games).map_err(|e| e.to_string())? {
            let item = item.map_err(|e| e.to_string())?;
            let meta = fs::symlink_metadata(item.path()).map_err(|e| e.to_string())?;
            reject_special(&meta)?;
            if item.path().file_name().and_then(|name| name.to_str()).is_some_and(|name| name.to_ascii_lowercase().ends_with(".json")) {
                if !meta.is_file() { return Err(format!("Bibliothèque attendue : {:?}", item.path())); }
                found = true;
            }
        }
    }
    Ok(found)
}
/// A failed transport/restore may only reopen the renderer when native state
/// has no recovery marker. Caller owns the native exclusive guard.
pub fn can_resume(root: &Path) -> Result<bool, String> {
    Ok(real_directory(root)? && present_metadata(&pending_marker(root)?)?.is_none()
        && !crate::draw_transaction::pending(root)?)
}
fn read_recovery_name(root: &Path, marker: &Path, meta: &fs::Metadata) -> Result<String, String> {
    reject_special(meta)?;
    if !meta.is_file() || meta.len() == 0 || meta.len() > 1024 { return Err("Marqueur de récupération invalide".into()); }
    let mut name = String::new();
    File::open(marker).map_err(|e| e.to_string())?.take(1025).read_to_string(&mut name).map_err(|e| format!("Lecture marqueur : {e}"))?;
    let basename = root.file_name().and_then(|s| s.to_str()).ok_or("Nom du dossier de données invalide")?;
    let prefix = format!(".{basename}-pre-restore-");
    let suffix = name.strip_prefix(&prefix).ok_or("Marqueur de récupération illisible ou dangereux")?;
    let parts: Vec<_> = suffix.split('-').collect();
    if name.len() > 1024 || parts.len() != 3 || parts.iter().any(|p| p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit())) {
        return Err("Marqueur de récupération illisible ou dangereux".into());
    }
    Ok(name)
}
/// Never delete a marker simply because AppData exists. An empty directory
/// could have been recreated by another process after an interrupted swap.
/// Preserve both folders and stop startup when evidence is ambiguous.
pub fn recover_if_interrupted(root: &Path) -> Result<(), String> {
    let marker = pending_marker(root)?;
    let Some(meta) = present_metadata(&marker)? else { return Ok(()); };
    let name = read_recovery_name(root, &marker, &meta)?;
    let parent = root.parent().ok_or("Dossier de données invalide")?;
    let previous = parent.join(name);
    let active_exists = real_directory(root)?;
    let previous_exists = real_directory(&previous)?;
    if active_exists {
        if !known_data_exists(root)? {
            return Err(format!("Dossier actif vide ou non reconnu ; marqueur et copie conservés : {previous:?}"));
        }
        // Even a missing previous copy cannot justify clearing an invalid active root.
        validate_json(root)?;
    } else {
        if !previous_exists { return Err(format!("Copie de récupération manquante : {previous:?}")); }
        if !known_data_exists(&previous)? {
            return Err(format!("Copie de récupération vide ou non reconnue : {previous:?}"));
        }
        validate_json(&previous)?;
        fs::rename(&previous, root).map_err(|e| format!("Récupération interrompue : {e} ; données conservées dans {previous:?}"))?;
    }
    fs::remove_file(&marker).map_err(|e| format!("Impossible de retirer le marqueur après récupération : {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn unsafe_zip_paths() {
        for bad in ["../x", "a/../x", "/absolute", "C:/data", "a\\b", "CON.txt", "x/NUL", "a//b", "a/./b", "a/", "a/b "] {
            if bad == "a/" { assert!(valid_rel(bad).is_ok()); } else { assert!(valid_rel(bad).is_err(), "{bad}"); }
        }
        assert!(valid_rel("jeux/steam.json").is_ok());
    }
    #[test] fn accepts_standard_paths() {
        assert!(valid_rel("images/steam/abc.jpg").is_ok());
        assert!(valid_rel("plateformes.json").is_ok());
    }
}

#[cfg(test)]
mod integration_tests {
    use super::*;
    use std::io::Write;

    struct Fixture { base: PathBuf }
    impl Fixture {
        fn new() -> Self {
            let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
            let base = std::env::temp_dir().join(format!("gamedraw-c5-{}-{nonce}", std::process::id()));
            fs::create_dir(&base).unwrap();
            Self { base }
        }
        fn root(&self) -> PathBuf { self.base.join("GameDrawData") }
        fn zip(&self, files: &[(&str, &str)]) -> PathBuf {
            let zip_path = self.base.join("backup.zip");
            let mut writer = zip::ZipWriter::new(File::create(&zip_path).unwrap());
            let options: zip::write::FileOptions<()> = zip::write::FileOptions::default();
            for (name, content) in files {
                writer.start_file(*name, options.clone()).unwrap();
                writer.write_all(content.as_bytes()).unwrap();
            }
            writer.finish().unwrap();
            zip_path
        }
    }
    impl Drop for Fixture { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.base); } }

    fn export_fixture(fixture: &Fixture) -> PathBuf {
        let root = fixture.root();
        fs::create_dir_all(root.join("images/steam")).unwrap();
        fs::create_dir_all(root.join("jeux")).unwrap();
        fs::write(root.join("config.json"), r#"{"langue":"fr"}"#).unwrap();
        fs::write(root.join("plateformes.json"), "[]").unwrap();
        for name in ["session.json", "historique.json", "badges.json"] { fs::write(root.join(name), "{}").unwrap(); }
        fs::write(root.join("jeux/steam.json"), r#"{"jeux":[]}"#).unwrap();
        fs::write(root.join("images/steam/cover.png"), [0, 1, 2, 255]).unwrap();
        root
    }
    #[test]
    fn compare_backup_same_totals_different_membership() {
        let f = Fixture::new(); let root = export_fixture(&f);
        fs::write(root.join("jeux/steam.json"), r#"{"platformId":"steam","jeux":[{"id":"shared"},{"id":"current"}]}"#).unwrap();
        let dest = f.zip(&[("jeux/steam.json", r#"{"platformId":"steam","jeux":[{"id":"shared"},{"id":"backup"}]}"#)]);
        let before = fs::read(root.join("jeux/steam.json")).unwrap();
        let report = inspect_backup(&dest, None).unwrap().compare_with_profile(&root);
        let d = report.comparison.as_ref().unwrap();
        assert_eq!((d.current_games, d.common_games, d.current_only_games, d.backup_only_games), (2,1,1,1));
        let wire = serde_json::to_string(&report).unwrap();
        assert!(!wire.contains("shared") && !wire.contains("identities"));
        assert_eq!(fs::read(root.join("jeux/steam.json")).unwrap(), before);
    }
    #[test]
    fn compare_backup_fields_counts_only_shared_games_and_never_leaks_values() {
        let f = Fixture::new(); let root = export_fixture(&f);
        let current = r#"{"platformId":"steam","jeux":[{"id":"a","note":5,"coupDeCoeur":true,"commentaire":"SECRET_CURRENT","heuresJouees":42,"cover":"PRIVATE_PATH","statut":"Termine"},{"id":"b","note":2},{"id":"current-only","note":4}]}"#;
        fs::write(root.join("jeux/steam.json"), current).unwrap();
        let dest = f.zip(&[("jeux/steam.json", r#"{"platformId":"steam","jeux":[{"id":"a","note":1,"coupDeCoeur":false,"commentaire":"SECRET_BACKUP","heuresJouees":1,"cover":"OTHER_PATH","statut":"NonCommence"},{"note":2,"id":"b"},{"id":"backup-only","note":1}]}"#)]);
        let report = inspect_backup(&dest,None).unwrap().compare_with_profile(&root);
        let d = &report.comparison.as_ref().unwrap().fields;
        assert_eq!((d.compared_games,d.changed_games,d.unchanged_games),(2,1,1));
        assert_eq!([d.favorites,d.progress,d.ratings,d.playtime,d.cover_references,d.game_information],[1;6]);
        let wire = serde_json::to_string(&report).unwrap();
        for secret in ["SECRET", "PRIVATE_PATH", "OTHER_PATH", "current-only", "backup-only", "fingerprint"] { assert!(!wire.contains(secret)); }
        assert_eq!(fs::read_to_string(root.join("jeux/steam.json")).unwrap(),current);
    }
    #[test]
    fn compare_backup_fields_distinguishes_missing_null_and_default() {
        let a = game_field_fingerprints(&serde_json::json!({})).unwrap();
        let b = game_field_fingerprints(&serde_json::json!({"heuresJouees":null,"coupDeCoeur":false})).unwrap();
        let mut d = BackupFieldComparison::default(); d.add(&a,&b);
        assert_eq!((d.changed_games,d.favorites,d.playtime,d.ratings),(1,1,1,0));
    }
    #[test]
    fn compare_backup_fields_ignores_unknown_fields_and_object_key_order() {
        let a = game_field_fingerprints(&serde_json::json!({"defis":[{"id":"a","complete":true}],"unknown":1})).unwrap();
        let b = game_field_fingerprints(&serde_json::json!({"defis":[{"complete":true,"id":"a"}],"unknown":2})).unwrap();
        let mut d = BackupFieldComparison::default(); d.add(&a,&b);
        assert_eq!((d.changed_games,d.unchanged_games),(0,1));
    }
    #[test]
    fn compare_backup_distinguishes_same_game_id_across_platforms() {
        let f = Fixture::new(); let root = export_fixture(&f);
        fs::write(root.join("jeux/steam.json"), r#"{"platformId":"steam","jeux":[{"id":"shared"}]}"#).unwrap();
        let dest = f.zip(&[("jeux/switch.json", r#"{"platformId":"switch","jeux":[{"id":"shared"}]}"#)]);
        let report = inspect_backup(&dest, None).unwrap().compare_with_profile(&root);
        let d = report.comparison.unwrap();
        assert_eq!((d.common_libraries,d.current_only_libraries,d.backup_only_libraries,d.common_games,d.current_only_games,d.backup_only_games),(0,1,1,0,1,1));
    }
    #[test]
    fn compare_backup_invalid_identity_is_optional_not_a_zip_failure() {
        let f = Fixture::new(); let root = export_fixture(&f);
        for raw in [r#"{"jeux":[{}]}"#,r#"{"platformId":"wrong","jeux":[]}"#,r#"{"platformId":"steam","jeux":[{"id":"a"},{"id":"A"}]}"#] {
            let dest = f.zip(&[("jeux/steam.json", raw)]);
            let report = inspect_backup(&dest,None).unwrap().compare_with_profile(&root);
            assert!(report.comparison.is_none());
            assert_eq!(report.libraries,1);
        }
    }
    #[test]
    fn compare_backup_bad_current_profile_does_not_invalidate_archive() {
        let f = Fixture::new(); let root = export_fixture(&f);
        fs::write(root.join("jeux/steam.json"), "not-json").unwrap();
        let dest = f.zip(&[("jeux/steam.json", r#"{"platformId":"steam","jeux":[{"id":"a"}]}"#)]);
        let report = inspect_backup(&dest,None).unwrap().compare_with_profile(&root);
        assert!(report.comparison.is_none());
        assert_eq!(report.games,1);
    }

    #[test]
    fn inspect_backup_plain_and_encrypted_without_mutation() {
        for password in [None, Some("clé test ,;#")] {
            let f = Fixture::new(); let root = export_fixture(&f);
            let dest = f.base.join("export.zip");
            export_backup(&root, &dest, password).unwrap();
            let before = fs::read(&dest).unwrap();
            let config = fs::read(root.join("config.json")).unwrap();
            let entries = fs::read_dir(&f.base).unwrap().count();
            let report = inspect_backup(&dest, password).unwrap();
            assert_eq!(report.files, 7); assert_eq!(report.json_checked, 6);
            assert_eq!(report.libraries, 1); assert_eq!(report.games, 0);
            assert!(report.has_config && report.has_platforms);
            assert_eq!(fs::read(&dest).unwrap(), before);
            assert_eq!(fs::read(root.join("config.json")).unwrap(), config);
            assert_eq!(fs::read_dir(&f.base).unwrap().count(), entries);
            if password.is_some() {
                assert!(inspect_backup(&dest, None).is_err());
                assert!(inspect_backup(&dest, Some("wrong")).is_err());
            }
        }
    }
    #[test]
    fn inspect_backup_rejects_malformed_json_and_wrong_structure() {
        for files in [vec![("config.json", "not json")], vec![("plateformes.json", "{}")], vec![("jeux/steam.json", "{}")]] {
            let f = Fixture::new(); let dest = f.zip(&files);
            assert!(inspect_backup(&dest, None).is_err());
            assert!(!f.root().exists());
        }
    }
    #[test]
    fn inspect_backup_reports_partial_profile_and_counts_games() {
        let f = Fixture::new(); let dest = f.zip(&[("jeux/steam.json", r#"{"jeux":[{},{}]}"#)]);
        let report = inspect_backup(&dest, None).unwrap();
        assert_eq!(report.games, 2); assert_eq!(report.libraries, 1);
        assert!(!report.has_config && !report.has_platforms);
        assert!(!f.root().exists());
    }
    #[test]
    fn inspect_backup_rejects_corrupted_stored_content() {
        let f = Fixture::new(); let dest = f.base.join("stored.zip");
        let mut writer = zip::ZipWriter::new(File::create(&dest).unwrap());
        let options: zip::write::FileOptions<()> = zip::write::FileOptions::default().compression_method(zip::CompressionMethod::Stored);
        writer.start_file("config.json", options.clone()).unwrap(); writer.write_all(b"{}").unwrap();
        writer.start_file("images/test.png", options).unwrap(); writer.write_all(b"UNIQUE_PAYLOAD_TEST").unwrap(); writer.finish().unwrap();
        let mut raw = fs::read(&dest).unwrap();
        let pos = raw.windows(b"UNIQUE_PAYLOAD_TEST".len()).position(|w| w == b"UNIQUE_PAYLOAD_TEST").unwrap();
        raw[pos] ^= 1; fs::write(&dest, raw).unwrap();
        assert!(inspect_backup(&dest, None).is_err());
    }
    #[test]
    fn inspect_backup_reuses_path_and_pending_journal_guards() {
        for files in [vec![("config.json", "{}"), ("../escape", "bad")], vec![("config.json", "{}"), (".gamedraw-draw-pending.json", "{}")]] {
            let f = Fixture::new(); let dest = f.zip(&files);
            assert!(inspect_backup(&dest, None).is_err());
        }
    }

    #[test]
    fn export_roundtrip_plain_and_encrypted_preserves_bytes() {
        for password in [None, Some("clé test ,;#")] {
            let f = Fixture::new(); let root = export_fixture(&f);
            let dest = f.base.join("export.zip");
            export_backup(&root, &dest, password).unwrap();
            let restored = f.base.join("restored");
            import_backup(&restored, &dest, password).unwrap();
            for item in ["config.json", "plateformes.json", "session.json", "historique.json", "badges.json", "jeux/steam.json", "images/steam/cover.png"] {
                assert_eq!(fs::read(root.join(item)).unwrap(), fs::read(restored.join(item)).unwrap());
            }
        }
    }
    #[test]
    fn export_never_overwrites_or_writes_inside_data() {
        let f = Fixture::new(); let root = export_fixture(&f);
        let dest = f.base.join("existing.zip"); fs::write(&dest, "SAFE").unwrap();
        assert!(export_backup(&root, &dest, None).is_err());
        assert_eq!(fs::read(&dest).unwrap(), b"SAFE");
        assert!(export_backup(&root, &root.join("inside.zip"), None).is_err());
        assert!(!root.join("inside.zip").exists());
    }
    #[test]
    fn export_refuses_pending_recovery_and_invalid_json() {
        let f = Fixture::new(); let root = export_fixture(&f); let dest = f.base.join("export.zip");
        let marker = root.join(".gamedraw-draw-pending.json"); fs::write(&marker, "{}").unwrap();
        assert!(export_backup(&root, &dest, None).is_err()); fs::remove_file(marker).unwrap();
        fs::write(root.join("config.json"), "not json").unwrap();
        assert!(export_backup(&root, &dest, None).is_err()); assert!(!dest.exists());
        assert!(!fs::read_dir(&f.base).unwrap().any(|e| e.unwrap().file_name().to_string_lossy().contains("export-stage")));
    }
    #[test]
    fn publish_backup_refuses_destination_created_after_preflight() {
        let f = Fixture::new(); let old = f.base.join("old.zip"); let new = f.base.join("staged.part");
        fs::write(&old, "SAFE").unwrap(); fs::write(&new, "NEW").unwrap();
        assert!(publish_backup(&new, &old).is_err());
        assert_eq!(fs::read(&old).unwrap(), b"SAFE"); assert_eq!(fs::read(&new).unwrap(), b"NEW");
    }
    #[test]
    fn export_refuses_file_exceeding_restore_budget() {
        let f = Fixture::new(); let root = export_fixture(&f); let dest = f.base.join("export.zip");
        File::create(root.join("oversize.bin")).unwrap().set_len(MAX_FILE_BYTES + 1).unwrap();
        assert!(export_backup(&root, &dest, None).is_err()); assert!(!dest.exists());
    }
    #[cfg(unix)]
    #[test]
    fn export_refuses_symlink() {
        let f = Fixture::new(); let root = export_fixture(&f); let dest = f.base.join("export.zip");
        std::os::unix::fs::symlink(root.join("config.json"), root.join("linked.json")).unwrap();
        assert!(export_backup(&root, &dest, None).is_err()); assert!(!dest.exists());
    }

    #[test]
    fn pending_draw_in_import_is_refused_before_replacement() {
        let fixture = Fixture::new();
        let root = fixture.root();
        fs::create_dir(&root).unwrap();
        fs::write(root.join("config.json"), r#"{"langue":"fr"}"#).unwrap();
        let archive = fixture.zip(&[("config.json", r#"{"langue":"en"}"#), (".gamedraw-draw-pending.json", "{}")]);
        assert!(import_backup(&root, &archive, None).is_err());
        assert_eq!(fs::read_to_string(root.join("config.json")).unwrap(), r#"{"langue":"fr"}"#);
    }

    #[test]
    fn rejects_nested_only_and_wrong_profile_entry_types() {
        for files in [vec![("jeux/nested/steam.json", "{}")],
                      vec![("config.json/child", "{}"), ("plateformes.json", "[]")],
                      vec![("jeux", "{}"), ("config.json", "{}")],
                      vec![("jeux/steam.json/child", "{}"), ("config.json", "{}")]] {
            let f = Fixture::new(); let root = f.root();
            fs::create_dir(&root).unwrap(); fs::write(root.join("config.json"), "{}").unwrap();
            let zip = f.zip(&files);
            assert!(inspect_backup(&zip, None).is_err());
            assert!(import_backup(&root, &zip, None).is_err());
            assert_eq!(fs::read_to_string(root.join("config.json")).unwrap(), "{}");
            assert_eq!(fs::read_dir(&f.base).unwrap().count(), 2);
        }
    }
    #[test]
    fn profile_entry_layout_preserves_partial_and_extra_files() {
        assert_eq!(profile_entry("jeux/steam.json", false), Ok(true));
        assert_eq!(profile_entry("config.json", false), Ok(true));
        assert_eq!(profile_entry("jeux", true), Ok(false));
        assert_eq!(profile_entry("jeux/extra/file.json", false), Ok(false));
        assert!(profile_entry("config.json", true).is_err());
        assert!(profile_entry("jeux/steam.json", true).is_err());
        let f = Fixture::new(); let zip = f.zip(&[("config.json", "{}"), ("jeux/extra/file.json", "not profile data")]);
        assert!(inspect_backup(&zip, None).is_ok());
        assert!(import_backup(&f.root(), &zip, None).is_ok());
    }
    #[test]
    fn rejects_invalid_uppercase_library_extension() {
        let f = Fixture::new(); let root = f.root();
        fs::create_dir(&root).unwrap(); fs::write(root.join("config.json"), "{}").unwrap();
        let zip = f.zip(&[("config.json", "{}"), ("jeux/steam.JSON", "invalid")]);
        assert!(inspect_backup(&zip, None).is_err());
        assert!(import_backup(&root, &zip, None).is_err());
        assert_eq!(fs::read_to_string(root.join("config.json")).unwrap(), "{}");
    }
    #[cfg(unix)]
    #[test]
    fn import_refuses_symlink_source() {
        let f = Fixture::new(); let zip = f.zip(&[("config.json", "{}")]);
        let link = f.base.join("alias.zip"); std::os::unix::fs::symlink(zip, &link).unwrap();
        assert!(import_backup(&f.root(), &link, None).is_err());
        assert!(!f.root().exists());
    }

    #[test]
    fn old_data_preserved_after_success() {
        let fixture = Fixture::new();
        let root = fixture.root();
        fs::create_dir(&root).unwrap();
        fs::write(root.join("config.json"), r#"{"langue":"fr"}"#).unwrap();
        fs::write(root.join("old-secret.txt"), "OLD").unwrap();
        let zip = fixture.zip(&[("config.json", r#"{"langue":"en"}"#),
            ("jeux/steam.json", r#"{"jeux":[]}"#)]);
        let backup = import_backup(&root, &zip, None).unwrap().unwrap();
        assert!(root.join("jeux/steam.json").exists());
        assert!(!root.join("old-secret.txt").exists());
        assert_eq!(fs::read_to_string(backup.join("old-secret.txt")).unwrap(), "OLD");
    }

    #[test]
    fn writable_marker_is_synced_and_existing_marker_is_not_overwritten() {
        let fixture = Fixture::new();
        let root = fixture.root();
        let marker = pending_marker(&root).unwrap();
        let previous = new_sibling(&root, "pre-restore", false).unwrap();
        write_pending_marker(&marker, &previous).unwrap();
        let expected = previous.file_name().unwrap().to_string_lossy().to_string();
        assert_eq!(fs::read_to_string(&marker).unwrap(), expected);
        assert!(write_pending_marker(&marker, &previous).is_err());
        assert_eq!(fs::read_to_string(&marker).unwrap(), expected);
    }

    #[test]
    fn existing_marker_refuses_restore_without_leaking_a_stage() {
        let fixture = Fixture::new();
        let root = fixture.root();
        fs::create_dir(&root).unwrap();
        fs::write(root.join("config.json"), r#"{"langue":"fr"}"#).unwrap();
        let marker = pending_marker(&root).unwrap();
        fs::write(&marker, "MARQUEUR_EXISTANT").unwrap();
        let zip = fixture.zip(&[("config.json", r#"{"langue":"en"}"#)]);
        assert!(import_backup(&root, &zip, None).is_err());
        assert_eq!(fs::read_to_string(root.join("config.json")).unwrap(), r#"{"langue":"fr"}"#);
        assert_eq!(fs::read_to_string(&marker).unwrap(), "MARQUEUR_EXISTANT");
        assert!(!fs::read_dir(&fixture.base).unwrap().any(|entry| {
            entry.unwrap().file_name().to_string_lossy().contains("restore-stage")
        }));
    }

    #[test]
    fn bad_json_cannot_replace_old_data() {
        let fixture = Fixture::new();
        let root = fixture.root();
        fs::create_dir(&root).unwrap();
        fs::write(root.join("unchanged.txt"), "SAFE").unwrap();
        let zip = fixture.zip(&[("config.json", "garbage")]);
        assert!(import_backup(&root, &zip, None).is_err());
        assert_eq!(fs::read_to_string(root.join("unchanged.txt")).unwrap(), "SAFE");
    }

    #[test]
    fn rejects_traversal_and_duplicates_without_touching_data() {
        let fixture = Fixture::new();
        let root = fixture.root();
        fs::create_dir(&root).unwrap();
        fs::write(root.join("safe.txt"), "SAFE").unwrap();
        let zip = fixture.zip(&[("config.json", "{}"), ("../evil", "oops")]);
        assert!(import_backup(&root, &zip, None).is_err());
        assert_eq!(fs::read_to_string(root.join("safe.txt")).unwrap(), "SAFE");
        let zip2 = fixture.zip(&[("config.json", "{}"), ("CONFIG.JSON", "{}")]);
        assert!(import_backup(&root, &zip2, None).is_err());
        assert_eq!(fs::read_to_string(root.join("safe.txt")).unwrap(), "SAFE");
    }

    #[test]
    fn wrong_password_never_replaces_current_data() {
        let fixture = Fixture::new();
        let root = fixture.root();
        fs::create_dir(&root).unwrap();
        fs::write(root.join("unchanged.txt"), "SAFE").unwrap();
        let zip_path = fixture.base.join("backup.zip");
        let mut writer = zip::ZipWriter::new(File::create(&zip_path).unwrap());
        let options: zip::write::FileOptions<()> = zip::write::FileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .with_aes_encryption(zip::AesMode::Aes256, "correct");
        writer.start_file("config.json", options).unwrap();
        writer.write_all(br#"{"langue":"fr"}"#).unwrap();
        writer.finish().unwrap();
        assert!(import_backup(&root, &zip_path, Some("incorrect")).is_err());
        assert_eq!(fs::read_to_string(root.join("unchanged.txt")).unwrap(), "SAFE");
        // Une archive chiffrée sans mot de passe ne doit rien modifier non plus.
        assert!(import_backup(&root, &zip_path, None).is_err());
        assert_eq!(fs::read_to_string(root.join("unchanged.txt")).unwrap(), "SAFE");
    }

    #[test]
    fn recovers_interrupted_directory_swap() {
        let fixture = Fixture::new();
        let root = fixture.root();
        fs::create_dir(&root).unwrap();
        fs::write(root.join("config.json"), "{}").unwrap();
        let backup = new_sibling(&root, "pre-restore", false).unwrap();
        fs::write(pending_marker(&root).unwrap(), backup.file_name().unwrap().to_string_lossy().as_bytes()).unwrap();
        fs::rename(&root, &backup).unwrap();
        recover_if_interrupted(&root).unwrap();
        assert!(root.join("config.json").exists());
        assert!(!backup.exists());
    }
    #[test]
    fn recovery_refuses_empty_active_directory_and_preserves_previous() {
        let f = Fixture::new(); let root = f.root(); fs::create_dir(&root).unwrap();
        let previous = new_sibling(&root, "pre-restore", true).unwrap();
        fs::write(previous.join("config.json"), "{}").unwrap();
        let marker = pending_marker(&root).unwrap(); write_pending_marker(&marker, &previous).unwrap();
        assert!(recover_if_interrupted(&root).is_err());
        assert!(marker.exists()); assert!(previous.join("config.json").exists());
        assert!(!root.join("config.json").exists()); assert!(!can_resume(&root).unwrap());
    }
    #[test]
    fn recovery_rejects_malformed_marker_even_with_active_data() {
        let f = Fixture::new(); let root = export_fixture(&f); let marker = pending_marker(&root).unwrap();
        for bad in ["../escape", ".GameDrawData-pre-restore-invalid", ""] {
            fs::write(&marker, bad).unwrap(); assert!(recover_if_interrupted(&root).is_err());
            assert_eq!(fs::read_to_string(&marker).unwrap(), bad);
        }
        fs::write(&marker, "9".repeat(1025)).unwrap(); assert!(recover_if_interrupted(&root).is_err());
        assert!(marker.exists());
    }
    #[test]
    fn recovery_acknowledges_recognized_active_and_keeps_old_copy() {
        let f = Fixture::new(); let root = export_fixture(&f);
        let previous = new_sibling(&root, "pre-restore", true).unwrap();
        fs::write(previous.join("config.json"), r#"{"langue":"en"}"#).unwrap();
        let marker = pending_marker(&root).unwrap(); write_pending_marker(&marker, &previous).unwrap();
        recover_if_interrupted(&root).unwrap(); assert!(!marker.exists());
        assert_eq!(fs::read_to_string(previous.join("config.json")).unwrap(), r#"{"langue":"en"}"#);
        assert!(can_resume(&root).unwrap());
    }
    #[test]
    fn recovery_refuses_invalid_active_json_after_swap() {
        let f = Fixture::new(); let root = export_fixture(&f);
        let previous = new_sibling(&root, "pre-restore", true).unwrap();
        fs::write(previous.join("config.json"), "{}").unwrap();
        let marker = pending_marker(&root).unwrap(); write_pending_marker(&marker, &previous).unwrap();
        fs::write(root.join("config.json"), "bad").unwrap(); assert!(recover_if_interrupted(&root).is_err());
        assert!(marker.exists()); assert!(previous.exists());
    }
    #[test]
    fn recovery_refuses_empty_or_invalid_previous_before_rename() {
        let f = Fixture::new(); let root = f.root();
        let previous = new_sibling(&root, "pre-restore", true).unwrap();
        let marker = pending_marker(&root).unwrap(); write_pending_marker(&marker, &previous).unwrap();
        assert!(recover_if_interrupted(&root).is_err());
        assert!(!root.exists()); assert!(previous.exists()); assert!(marker.exists());
        fs::write(previous.join("config.json"), "bad").unwrap();
        assert!(recover_if_interrupted(&root).is_err());
        assert!(!root.exists()); assert!(marker.exists());
        assert_eq!(fs::read_to_string(previous.join("config.json")).unwrap(), "bad");
    }
    #[test]
    fn recovery_validates_active_even_if_previous_not_present() {
        let f = Fixture::new(); let root = export_fixture(&f);
        let previous = new_sibling(&root, "pre-restore", false).unwrap();
        let marker = pending_marker(&root).unwrap(); write_pending_marker(&marker, &previous).unwrap();
        fs::write(root.join("config.json"), "bad").unwrap();
        assert!(recover_if_interrupted(&root).is_err()); assert!(marker.exists());
        fs::write(root.join("config.json"), "{}").unwrap();
        recover_if_interrupted(&root).unwrap(); assert!(!marker.exists());
    }
    #[cfg(unix)]
    #[test]
    fn export_refuses_symlink_root_and_dangling_marker() {
        let f = Fixture::new(); let root = export_fixture(&f);
        let alias = f.base.join("alias");
        std::os::unix::fs::symlink(&root, &alias).unwrap();
        let dest = f.base.join("alias-export.zip");
        assert!(export_backup(&alias, &dest, None).is_err()); assert!(!dest.exists());
        let marker = pending_marker(&root).unwrap();
        std::os::unix::fs::symlink(f.base.join("missing"), &marker).unwrap();
        assert!(export_backup(&root, &dest, None).is_err()); assert!(!dest.exists());
        assert!(fs::symlink_metadata(&marker).is_ok());
    }
    #[test]
    fn import_refuses_pending_marker_even_when_root_missing() {
        let f = Fixture::new(); let root = f.root(); let previous = new_sibling(&root, "pre-restore", true).unwrap();
        let marker = pending_marker(&root).unwrap(); write_pending_marker(&marker, &previous).unwrap();
        let archive = f.zip(&[("config.json", "{}")]);
        assert!(import_backup(&root, &archive, None).is_err()); assert!(!root.exists());
        assert!(marker.exists()); assert!(previous.exists()); assert!(!can_resume(&root).unwrap());
    }
    #[test]
    fn resume_refuses_pending_draw() {
        let f = Fixture::new(); let root = export_fixture(&f); assert!(can_resume(&root).unwrap());
        fs::write(root.join(".gamedraw-draw-pending.json"), "{}").unwrap(); assert!(!can_resume(&root).unwrap());
    }
    #[cfg(unix)]
    #[test]
    fn recovery_refuses_symlinked_previous() {
        let f = Fixture::new(); let root = f.root(); let previous = new_sibling(&root, "pre-restore", false).unwrap();
        std::os::unix::fs::symlink(&f.base, &previous).unwrap();
        let marker = pending_marker(&root).unwrap(); write_pending_marker(&marker, &previous).unwrap();
        assert!(recover_if_interrupted(&root).is_err()); assert!(marker.exists()); assert!(!root.exists());
    }

}
