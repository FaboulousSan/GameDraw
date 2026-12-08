//! STAB-C6 : import des bibliothèques ZIP par plateforme, distinct des backups C5.
//! Inspection complète et décompression bornée avant de toucher aux jaquettes actives.
use crate::cover_utils;
use crate::data::{self, GameLibrary};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_ZIP_BYTES: u64 = 640 * 1024 * 1024;
const MAX_ENTRIES: usize = 20_002;
const MAX_GAMES: usize = 20_000;
const MAX_JSON_BYTES: u64 = 16 * 1024 * 1024;
const MAX_TOTAL_BYTES: u64 = 512 * 1024 * 1024;

fn cover_key(value: &str) -> Result<String, String> {
    // Les exports GameDraw utilisent exclusivement covers/<identifiant>.<extension>.
    // Ne jamais interpréter un chemin contenu dans games.json comme un chemin disque.
    if value.is_empty() || value.len() > 220 || value.contains('\\') || value.contains('\0') {
        return Err("Chemin de jaquette ZIP invalide".into());
    }
    let Some(file) = value.strip_prefix("covers/") else {
        return Err("Une jaquette du ZIP doit se trouver dans covers/".into());
    };
    let Some((stem, ext)) = file.rsplit_once('.') else {
        return Err("Nom de jaquette ZIP sans extension".into());
    };
    cover_utils::safe_id(stem)?;
    if !["jpg", "jpeg", "png", "webp", "gif"].contains(&ext.to_ascii_lowercase().as_str()) {
        return Err("Extension de jaquette ZIP non prise en charge".into());
    }
    Ok(value.to_ascii_lowercase())
}

/// Retourne l'index de l'unique games.json et les index des couvertures validées.
/// Aucun nom externe n'est joint à un chemin du système de fichiers.
fn inspect_zip<R: Read + Seek>(archive: &mut zip::ZipArchive<R>) -> Result<(usize, HashMap<String, usize>), String> {
    if archive.len() == 0 || archive.len() > MAX_ENTRIES {
        return Err("ZIP bibliothèque vide ou trop de fichiers".into());
    }
    let mut games_idx = None;
    let mut covers = HashMap::new();
    let mut seen = HashSet::new();
    let mut total = 0u64;
    for idx in 0..archive.len() {
        let entry = archive.by_index_raw(idx).map_err(|e| format!("Entrée ZIP #{idx} illisible : {e}"))?;
        if entry.enclosed_name().is_none() || entry.name().starts_with('/') || entry.name().contains('\\') {
            return Err(format!("Chemin ZIP dangereux : {}", entry.name()));
        }
        if entry.unix_mode().is_some_and(|mode| {
            let kind = mode & 0o170000;
            kind != 0 && kind != 0o040000 && kind != 0o100000
        }) {
            return Err(format!("Lien ou fichier spécial interdit : {}", entry.name()));
        }
        // Ancien format exporté : dossier covers/ explicite facultatif.
        if entry.is_dir() && entry.name() == "covers/" {
            if !seen.insert("covers/".to_owned()) { return Err("Dossier covers/ dupliqué".into()); }
            continue;
        }
        if entry.is_dir() { return Err(format!("Dossier ZIP inattendu : {}", entry.name())); }
        let name = entry.name();
        let key = if name == "games.json" {
            "games.json".to_string()
        } else {
            cover_key(name)?
        };
        if !seen.insert(key.clone()) { return Err(format!("Doublon ou collision de casse dans le ZIP : {name}")); }
        let limit = if key == "games.json" { MAX_JSON_BYTES } else { cover_utils::MAX_COVER_BYTES as u64 };
        if entry.size() > limit { return Err(format!("Fichier ZIP trop volumineux : {name}")); }
        total = total.checked_add(entry.size()).ok_or("Tailles ZIP incohérentes")?;
        if total > MAX_TOTAL_BYTES { return Err("ZIP décompressé trop volumineux (512 Mio max)".into()); }
        if key == "games.json" { games_idx = Some(idx); }
        else { covers.insert(key, idx); }
    }
    let idx = games_idx.ok_or("games.json absent du ZIP GameDraw")?;
    Ok((idx, covers))
}

fn read_bounded<R: Read>(reader: &mut R, expected: u64, max: u64, label: &str) -> Result<Vec<u8>, String> {
    if expected > max { return Err(format!("{label} dépasse la limite autorisée")); }
    let mut output = Vec::with_capacity(expected.min(1024 * 1024) as usize);
    let count = reader.take(expected + 1).read_to_end(&mut output)
        .map_err(|e| format!("Lecture ZIP défectueuse ({label}) : {e}"))? as u64;
    if count != expected { return Err(format!("Taille réelle incohérente pour {label}")); }
    Ok(output)
}

// Check each direct component before creating or reading underneath it.
// This is a cooperative data-root guard, not protection against external races.
pub(crate) fn ordinary_dir(path: &Path, create: bool) -> Result<bool, String> {
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && !create => return Ok(false),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir(path).map_err(|e| format!("Création dossier {path:?} : {e}"))?;
            fs::symlink_metadata(path).map_err(|e| e.to_string())?
        }
        Err(e) => return Err(format!("Dossier inaccessible {path:?} : {e}")),
    };
    crate::backup_restore::reject_special(&meta)?;
    if !meta.is_dir() { return Err(format!("Dossier attendu : {path:?}")); }
    Ok(true)
}

fn existing_library(root: &Path, platform_id: &str) -> Result<GameLibrary, String> {
    if !ordinary_dir(&root.join("jeux"), false)? { return Ok(GameLibrary::default()); }
    let path = data::games_path(root, platform_id);
    let meta = match fs::symlink_metadata(&path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(GameLibrary::default()),
        Err(e) => return Err(format!("Bibliothèque inaccessible : {e}")),
    };
    crate::backup_restore::reject_special(&meta)?;
    if !meta.is_file() { return Err("Bibliothèque cible invalide".into()); }
    let bytes = read_bounded(&mut File::open(&path).map_err(|e| e.to_string())?, meta.len(), MAX_JSON_BYTES, "Bibliothèque cible")?;
    let library: GameLibrary = serde_json::from_slice(&bytes).map_err(|e| format!("Bibliothèque cible invalide : {e}"))?;
    if library.platform_id != platform_id { return Err("Identifiant de bibliothèque cible incohérent".into()); }
    Ok(library)
}

fn create_stage(images: &Path) -> Result<PathBuf, String> {
    if !ordinary_dir(images, false)? { return Err("Dossier images absent".into()); }
    let time = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_nanos();
    for i in 0..100 {
        let candidate = images.join(format!(".import-stage-{}-{time}-{i}", std::process::id()));
        match fs::create_dir(&candidate) {
            Ok(()) => return Ok(candidate),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("Préparation de l'import ZIP : {e}")),
        }
    }
    Err("Impossible de créer un dossier d'import unique".into())
}

/// Export on an exclusive data gate, with a staged, re-read archive. A failed
/// export must never replace a previous ZIP or silently discard a cover.
pub fn export_library(root: &Path, platform_id: &str, destination: &Path) -> Result<(), String> {
    use crate::backup_restore::{can_resume, new_sibling, path_within, publish_backup, reject_special, valid_rel};
    use sha2::{Digest, Sha256};
    use std::io::Write;
    cover_utils::safe_id(platform_id)?;
    if !can_resume(root)? { return Err("Récupération des données nécessaire avant export".into()); }
    let root = fs::canonicalize(root).map_err(|e| e.to_string())?;
    let games = root.join("jeux");
    let meta = fs::symlink_metadata(&games).map_err(|e| format!("Dossier bibliothèque : {e}"))?;
    reject_special(&meta)?;
    if !meta.is_dir() { return Err("Dossier bibliothèque invalide".into()); }
    let source = data::games_path(&root, platform_id);
    let meta = fs::symlink_metadata(&source).map_err(|e| format!("Bibliothèque non enregistrée : {e}"))?;
    reject_special(&meta)?;
    if !meta.is_file() { return Err("Bibliothèque invalide".into()); }
    let raw = read_bounded(&mut File::open(&source).map_err(|e| e.to_string())?, meta.len(), MAX_JSON_BYTES, "Bibliothèque")?;
    let mut library: GameLibrary = serde_json::from_slice(&raw).map_err(|e| format!("Bibliothèque invalide : {e}"))?;
    if library.platform_id != platform_id || library.jeux.len() > MAX_GAMES { return Err("Identifiant ou taille de bibliothèque incohérents".into()); }
    if !destination.is_absolute() { return Err("Destination absolue requise".into()); }
    let parent = fs::canonicalize(destination.parent().ok_or("Dossier de destination absent")?).map_err(|e| e.to_string())?;
    if path_within(&parent, &root) { return Err("Choisis un dossier hors des données GameDraw".into()); }
    let name = destination.file_name().and_then(|n| n.to_str()).ok_or("Nom d'archive invalide")?;
    valid_rel(name)?;
    if !name.to_ascii_lowercase().ends_with(".zip") { return Err("Extension .zip requise".into()); }
    let destination = parent.join(name);
    match fs::symlink_metadata(&destination) {
        Ok(_) => return Err("Un fichier existe déjà : choisis un autre nom".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
        Err(e) => return Err(format!("Destination inaccessible : {e}")),
    }
    let stage = new_sibling(&destination, "library-export", true)?;
    let temporary = stage.join("library.part");
    let result = (|| -> Result<(), String> {
        let file = fs::OpenOptions::new().write(true).create_new(true).open(&temporary).map_err(|e| e.to_string())?;
        let mut zip = zip::ZipWriter::new(file);
        let options: zip::write::FileOptions<()> = zip::write::FileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        let mut hashes = HashMap::<String, [u8; 32]>::new();
        let mut total = 0u64;
        for (index, game) in library.jeux.iter_mut().enumerate() {
            if let Some(cover) = game.cover.as_deref() {
                let source = Path::new(cover);
                if !source.is_absolute() { return Err(format!("Chemin de jaquette non absolu : {}", game.nom)); }
                let meta = fs::symlink_metadata(source).map_err(|e| format!("Jaquette inaccessible ({}): {e}", game.nom))?;
                reject_special(&meta)?;
                if !meta.is_file() { return Err(format!("Jaquette invalide : {}", game.nom)); }
                let bytes = read_bounded(&mut File::open(source).map_err(|e| e.to_string())?, meta.len(), cover_utils::MAX_COVER_BYTES as u64, "Jaquette")?;
                let (extension, _) = cover_utils::format_image(&bytes)?;
                total = total.checked_add(bytes.len() as u64).ok_or("Taille ZIP incohérente")?;
                if total > MAX_TOTAL_BYTES { return Err("ZIP décompressé trop volumineux (512 Mio max)".into()); }
                // Archive names are independent of potentially duplicated legacy IDs.
                let relative = format!("covers/cover-{index}.{extension}");
                zip.start_file(&relative, options.clone()).map_err(|e| e.to_string())?;
                zip.write_all(&bytes).map_err(|e| e.to_string())?;
                hashes.insert(relative.clone(), Sha256::digest(&bytes).into());
                game.cover = Some(relative);
            }
        }
        let json = serde_json::to_vec_pretty(&library).map_err(|e| e.to_string())?;
        if json.len() as u64 > MAX_JSON_BYTES || total + json.len() as u64 > MAX_TOTAL_BYTES { return Err("Bibliothèque trop volumineuse pour un ZIP réimportable".into()); }
        zip.start_file("games.json", options).map_err(|e| e.to_string())?;
        zip.write_all(&json).map_err(|e| e.to_string())?;
        hashes.insert("games.json".into(), Sha256::digest(&json).into());
        let file = zip.finish().map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
        drop(file);
        if fs::metadata(&temporary).map_err(|e| e.to_string())?.len() > MAX_ZIP_BYTES { return Err("Archive ZIP trop volumineuse".into()); }
        let mut archive = zip::ZipArchive::new(File::open(&temporary).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        let (games_idx, covers) = inspect_zip(&mut archive)?;
        if covers.len() + 1 != hashes.len() { return Err("Inventaire ZIP incohérent".into()); }
        for (name, index) in std::iter::once(("games.json".to_owned(), games_idx)).chain(covers.into_iter()) {
            let mut entry = archive.by_index(index).map_err(|e| e.to_string())?;
            let size = entry.size();
            let limit = if name == "games.json" { MAX_JSON_BYTES } else { cover_utils::MAX_COVER_BYTES as u64 };
            let bytes = read_bounded(&mut entry, size, limit, &name)?;
            let actual: [u8; 32] = Sha256::digest(&bytes).into();
            if hashes.get(&name) != Some(&actual) { return Err(format!("Empreinte ZIP différente : {name}")); }
        }
        drop(archive);
        publish_backup(&temporary, &destination).map_err(|e| format!("Publication sans écrasement impossible : {e}"))?;
        Ok(())
    })();
    // Never delete the final destination, including after a publication error.
    let _ = fs::remove_dir_all(&stage);
    result
}

// Keep in sync with the renderer's library schema; the native SCHEMA_VERSION
// is only the default for empty/legacy data, not the maximum supported schema.
const LIBRARY_SCHEMA_VERSION: u32 = 29;
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult { pub library: GameLibrary, pub added: usize, pub ignored: usize }

fn import_name_key(name: &str) -> String {
    // ECMAScript trim set (not Rust is_whitespace: includes BOM, excludes NEL).
    name.trim_matches(|c: char| matches!(c, '\u{0009}'..='\u{000D}' | '\u{0020}' | '\u{00A0}' | '\u{1680}' | '\u{2000}'..='\u{200A}' | '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}' | '\u{FEFF}')).to_lowercase()
}

fn normalize_library(library: &mut GameLibrary) -> Result<(), String> {
    if library.schema_version > LIBRARY_SCHEMA_VERSION {
        return Err("Bibliothèque issue d’une version plus récente de GameDraw".into());
    }
    // Rust deserializes absent legacy fields to defaults. The one non-empty
    // default in the renderer migration is the initial status (v3).
    if library.schema_version < 3 {
        for game in &mut library.jeux {
            if game.statut.is_empty() { game.statut = "NonCommence".into(); }
        }
    }
    library.schema_version = LIBRARY_SCHEMA_VERSION;
    Ok(())
}

// One native exclusive operation owns deduplication, covers and JSON commit.
// A crash before JSON publication can leave unused covers, never a new JSON
// pointing at covers that have not yet been published.
pub fn import_library(root: &Path, platform_id: &str, source: &Path) -> Result<ImportResult, ImportFailure> {
    import_library_with_commit(root, platform_id, source, |path, library| data::write_json(path, library))
}

#[derive(Debug)]
pub enum ImportFailure { Rejected(String), Uncertain(String) }
impl From<String> for ImportFailure { fn from(message: String) -> Self { Self::Rejected(message) } }
impl From<&str> for ImportFailure { fn from(message: &str) -> Self { Self::Rejected(message.to_owned()) } }

fn import_library_with_commit(root: &Path, platform_id: &str, source: &Path,
    commit: impl FnOnce(&Path, &GameLibrary) -> Result<(), String>) -> Result<ImportResult, ImportFailure> {
    cover_utils::safe_id(platform_id)?;
    if !crate::backup_restore::can_resume(root)? { return Err("Récupération des données nécessaire avant import".into()); }
    let meta = fs::symlink_metadata(source).map_err(|e| format!("Archive inaccessible : {e}"))?;
    crate::backup_restore::reject_special(&meta)?;
    if !meta.is_file() { return Err("Archive ZIP invalide".into()); }
    let size = meta.len();
    if size > MAX_ZIP_BYTES { return Err("Archive ZIP trop volumineuse (640 Mio max)".into()); }
    let mut archive = zip::ZipArchive::new(File::open(source).map_err(|e| format!("Ouverture ZIP : {e}"))?)
        .map_err(|e| format!("Archive ZIP illisible : {e}"))?;
    let (games_idx, covers) = inspect_zip(&mut archive)?;
    let mut entry = archive.by_index(games_idx).map_err(|e| format!("games.json inaccessible : {e}"))?;
    let expected_json_size = entry.size();
    let json = read_bounded(&mut entry, expected_json_size, MAX_JSON_BYTES, "games.json")?;
    drop(entry);
    let mut imported: GameLibrary = serde_json::from_slice(&json)
        .map_err(|e| format!("games.json invalide : {e}"))?;
    normalize_library(&mut imported)?;
    if imported.jeux.len() > MAX_GAMES { return Err("Trop de jeux à importer (20 000 max)".into()); }

    // Préflight des références avant toute création de fichier.
    let mut refs = Vec::with_capacity(imported.jeux.len());
    for game in &imported.jeux {
        let reference = match game.cover.as_deref() {
            Some(path) => {
                let key = cover_key(path)?;
                let index = covers.get(&key).ok_or_else(|| format!("Jaquette manquante dans le ZIP : {key}"))?;
                Some(*index)
            }
            None => None,
        };
        refs.push(reference);
    }
    let mut existing = existing_library(root, platform_id)?;
    normalize_library(&mut existing)?;
    existing.platform_id = platform_id.to_owned();
    let mut names: HashSet<String> = existing.jeux.iter().map(|j| import_name_key(&j.nom)).collect();
    let mut ids: HashSet<String> = existing.jeux.iter().map(|j| j.id.clone()).collect();
    let accepted: Vec<usize> = imported.jeux.iter().enumerate().filter_map(|(i, game)| {
        let key = import_name_key(&game.nom);
        (!key.is_empty() && names.insert(key)).then_some(i)
    }).collect();
    let added = accepted.len();
    let ignored = imported.jeux.len() - added;
    if added == 0 { return Ok(ImportResult { library: existing, added, ignored }); }
    if existing.jeux.len().saturating_add(added) > MAX_GAMES {
        return Err("Bibliothèque fusionnée trop volumineuse (20 000 jeux max)".into());
    }
    let needed: Vec<usize> = accepted.iter().copied().filter(|&i| refs[i].is_some()).collect();
    ordinary_dir(&root.join("jeux"), true)?;
    ordinary_dir(&root.join("images"), true)?;
    let images = data::images_dir(root, platform_id);
    ordinary_dir(&images, true)?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_nanos();
    let stage = create_stage(&images)?;
    let prefix = format!("{stamp:x}-{}", std::process::id());
    let mut transfers: Vec<(PathBuf, PathBuf, usize)> = Vec::new();
    let prepared: Result<(), String> = (|| {
        for &i in &accepted {
            let id = format!("{prefix}-{i}");
            if !ids.insert(id.clone()) { return Err("Collision d’identifiant d’import".into()); }
            imported.jeux[i].id = id;
        }
        for i in needed {
            let idx = refs[i].ok_or("Référence interne absente")?;
            let mut image = archive.by_index(idx).map_err(|e| format!("Jaquette ZIP corrompue : {e}"))?;
            let expected_image_size = image.size();
            let bytes = read_bounded(&mut image, expected_image_size, cover_utils::MAX_COVER_BYTES as u64, "jaquette")?;
            let (extension, _) = cover_utils::format_image(&bytes)?;
            let file = format!("{prefix}-{i}.{extension}");
            let staged = stage.join(&file);
            let target = images.join(&file);
            let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&staged).map_err(|e| format!("Préparation jaquette : {e}"))?;
            file.write_all(&bytes).and_then(|_| file.sync_all()).map_err(|e| format!("Synchronisation jaquette : {e}"))?;
            drop(file);
            imported.jeux[i].cover = Some(target.to_string_lossy().into_owned());
            transfers.push((staged, target, i));
        }
        for &i in &accepted { existing.jeux.push(imported.jeux[i].clone()); }
        let merged = serde_json::to_vec_pretty(&existing).map_err(|e| e.to_string())?;
        if merged.len() as u64 > MAX_JSON_BYTES { return Err("Bibliothèque fusionnée trop volumineuse".into()); }
        Ok(())
    })();
    if let Err(err) = prepared {
        let _ = fs::remove_dir_all(&stage);
        return Err(format!("Import annulé avant toute modification des jaquettes : {err}").into());
    }
    let mut moved = Vec::new();
    for (staged, target, _) in &transfers {
        // Atomic no-replace publication (MoveFileW / hard_link), even if a
        // file appeared since preparation. Roll back only our own publications.
        if let Err(e) = crate::backup_restore::publish_backup(staged, target) {
            let mut cleanup_failed = false;
            for path in moved { if fs::remove_file(path).is_err() { cleanup_failed = true; } }
            if fs::remove_dir_all(&stage).is_err() { cleanup_failed = true; }
            return Err(format!("Import annulé : {e}{}", if cleanup_failed { " ; fichiers de préparation à vérifier" } else { "" }).into());
        }
        moved.push(target.clone());
    }
    let _ = fs::remove_dir_all(&stage);
    // Atomic JSON replacement is the commit point. If it fails, keep all
    // newly published covers: never delete a cover after a commit attempt.
    commit(&data::games_path(root, platform_id), &existing)
        .map_err(|e| ImportFailure::Uncertain(format!("État du commit incertain ; jaquettes conservées ; redémarre GameDraw : {e}")))?;
    Ok(ImportResult { library: existing, added, ignored })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    struct Fixture { root: PathBuf }
    impl Fixture {
        fn new() -> Self {
            let id = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
            let root = std::env::temp_dir().join(format!("gamedraw-c6-{}-{id}", std::process::id()));
            fs::create_dir_all(&root).unwrap();
            Self { root }
        }
        fn zip(&self, items: &[(&str, &[u8])]) -> PathBuf {
            let path = self.root.join("sample.zip");
            let mut out = zip::ZipWriter::new(File::create(&path).unwrap());
            let options: zip::write::FileOptions<()> = zip::write::FileOptions::default();
            for (name, contents) in items { out.start_file(*name, options.clone()).unwrap(); out.write_all(contents).unwrap(); }
            out.finish().unwrap(); path
        }
    }
    impl Drop for Fixture { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.root); } }
    fn json(cover: &str) -> Vec<u8> {
        format!(r#"{{"schemaVersion":1,"platformId":"pc","jeux":[{{"id":"abc","nom":"Jeu test","dejaFait":false,"cover":{cover}}}]}}"#).into_bytes()
    }
    fn fake_png() -> Vec<u8> { let mut b=b"\x89PNG\r\n\x1a\n".to_vec(); b.extend_from_slice(&[1;40]); b }
    fn export_fixture(f: &Fixture, cover: Option<&Path>) -> PathBuf {
        let root = f.root.join("appdata");
        let mut lib: GameLibrary = serde_json::from_slice(&json("null")).unwrap();
        lib.jeux[0].cover = cover.map(|p| p.to_string_lossy().into_owned());
        data::write_json(&data::games_path(&root, "pc"), &lib).unwrap();
        root
    }
    #[test] fn export_preserves_cover_bytes_and_is_reimportable() {
        let f = Fixture::new(); let cover = f.root.join("original.jpg"); let bytes = fake_png();
        fs::write(&cover, &bytes).unwrap(); let root = export_fixture(&f, Some(&cover));
        let before = fs::read(data::games_path(&root,"pc")).unwrap(); let dest = f.root.join("export.zip");
        export_library(&root,"pc",&dest).unwrap();
        let target = f.root.join("imported"); fs::create_dir(&target).unwrap(); let lib = import_library(&target,"pc",&dest).unwrap().library;
        assert_eq!(fs::read(lib.jeux[0].cover.as_ref().unwrap()).unwrap(),bytes);
        assert_eq!(fs::read(data::games_path(&root,"pc")).unwrap(),before);
        assert_eq!(fs::read(cover).unwrap(),bytes);
    }
    #[test] fn export_refuses_existing_and_internal_destination() {
        let f = Fixture::new(); let root = export_fixture(&f,None); let dest = f.root.join("old.zip");
        fs::write(&dest,b"old").unwrap(); assert!(export_library(&root,"pc",&dest).is_err());
        assert_eq!(fs::read(dest).unwrap(),b"old"); let inside = root.join("inside.zip");
        assert!(export_library(&root,"pc",&inside).is_err()); assert!(!inside.exists());
    }
    #[test] fn export_missing_cover_fails_without_partial_zip_or_stage() {
        let f = Fixture::new(); let missing = f.root.join("missing.png"); let root = export_fixture(&f,Some(&missing));
        let dest = f.root.join("missing.zip"); assert!(export_library(&root,"pc",&dest).is_err());
        assert!(!dest.exists()); assert_eq!(fs::read_dir(&f.root).unwrap().count(),1);
    }
    #[test] fn export_rejects_recovery_and_invalid_platform() {
        let f = Fixture::new(); let root = export_fixture(&f,None); let dest = f.root.join("out.zip");
        assert!(export_library(&root,"../pc",&dest).is_err());
        assert!(export_library(&root,"NUL",&dest).is_err());
        fs::write(root.join(".gamedraw-draw-pending.json"),b"{}").unwrap();
        assert!(export_library(&root,"pc",&dest).is_err()); assert!(!dest.exists());
    }
    #[test] fn rejects_traversal_before_writing_cover() {
        let f=Fixture::new(); let body=json(r#""../outside.png""#); let zip=f.zip(&[("games.json", &body)]);
        assert!(import_library(&f.root, "pc", &zip).is_err());
        assert!(!data::images_dir(&f.root, "pc").exists());
    }
    #[test] fn rejects_truncated_or_invalid_image_without_partial_import() {
        let f=Fixture::new(); let body=json(r#""covers/abc.jpg""#); let html=b"<html>bad</html>";
        let zip=f.zip(&[("games.json", &body), ("covers/abc.jpg", html)]);
        assert!(import_library(&f.root, "pc", &zip).is_err());
        let dir=data::images_dir(&f.root, "pc");
        assert_eq!(fs::read_dir(dir).unwrap().count(),0);
    }
    #[test] fn rejects_case_collisions_and_unknown_files() {
        let f=Fixture::new(); let body=json("null");
        let image=fake_png();
        let zip=f.zip(&[("games.json", &body), ("covers/ABC.PNG", &image), ("covers/abc.png", &image)]);
        assert!(import_library(&f.root, "pc", &zip).is_err());
        let zip=f.zip(&[("games.json", &body), ("../outside.txt", b"oops")]);
        assert!(import_library(&f.root, "pc", &zip).is_err());
    }
    #[test] fn imports_safe_image_using_signature_not_untrusted_extension() {
        let f=Fixture::new(); let body=json(r#""covers/abc.jpg""#); let image=fake_png();
        let zip=f.zip(&[("games.json", &body), ("covers/abc.jpg", &image)]);
        let lib=import_library(&f.root,"pc",&zip).unwrap().library;
        assert_eq!(lib.jeux.len(),1);
        let path=PathBuf::from(lib.jeux[0].cover.as_ref().unwrap());
        assert_eq!(path.extension().unwrap(), "png");
        assert_eq!(fs::read(&path).unwrap(), image);
    }
    #[test] fn second_bad_cover_cannot_leave_a_first_cover_behind() {
        let f=Fixture::new();
        let body = br#"{"schemaVersion":1,"platformId":"pc","jeux":[{"id":"a","nom":"A","dejaFait":false,"cover":"covers/a.png"},{"id":"b","nom":"B","dejaFait":false,"cover":"covers/b.png"}]}"#;
        let good=fake_png(); let bad=b"<html>error 404</html>";
        let zip=f.zip(&[("games.json", body), ("covers/a.png", &good), ("covers/b.png",bad)]);
        assert!(import_library(&f.root,"pc",&zip).is_err());
        let images=data::images_dir(&f.root,"pc");
        assert_eq!(fs::read_dir(images).unwrap().count(),0, "aucune jaquette orpheline");
    }
    #[test] fn duplicate_existing_name_does_not_write_a_cover() {
        let f=Fixture::new();
        let original: GameLibrary=serde_json::from_slice(&json("null")).unwrap();
        data::write_json(&data::games_path(&f.root,"pc"),&original).unwrap();
        let archive_json=json(r#""covers/abc.png""#);
        let image=fake_png();
        let zip=f.zip(&[("games.json", &archive_json), ("covers/abc.png", &image)]);
        let incoming=import_library(&f.root,"pc",&zip).unwrap();
        assert_eq!(incoming.added, 0);
        assert_eq!(incoming.ignored, 1);
        assert!(incoming.library.jeux[0].cover.is_none());
        assert!(!data::images_dir(&f.root,"pc").exists());
    }
    #[test] fn import_refuses_pending_recovery_before_creating_images() {
        let f=Fixture::new(); let body=json("null"); let zip=f.zip(&[("games.json", &body)]);
        fs::write(f.root.join(".gamedraw-draw-pending.json"), b"{}").unwrap();
        assert!(import_library(&f.root,"pc",&zip).is_err());
        assert!(!f.root.join("images").exists());
    }
    #[test] fn import_refuses_corrupt_target_before_creating_images() {
        let f=Fixture::new(); let body=json("null"); let zip=f.zip(&[("games.json", &body)]);
        fs::create_dir(f.root.join("jeux")).unwrap();
        let target=data::games_path(&f.root,"pc"); fs::write(&target,b"invalid").unwrap();
        assert!(import_library(&f.root,"pc",&zip).is_err());
        assert_eq!(fs::read(target).unwrap(),b"invalid"); assert!(!f.root.join("images").exists());
    }
    #[test] fn import_cover_publication_cannot_replace_existing_file() {
        let f=Fixture::new(); let src=f.root.join("staged.png"); let dest=f.root.join("live.png");
        fs::write(&src,b"incoming").unwrap(); fs::write(&dest,b"existing").unwrap();
        assert!(crate::backup_restore::publish_backup(&src,&dest).is_err());
        assert_eq!(fs::read(&dest).unwrap(),b"existing"); assert_eq!(fs::read(&src).unwrap(),b"incoming");
    }
    #[cfg(unix)]
    #[test] fn import_refuses_linked_images_directory() {
        let f=Fixture::new(); let body=json("null"); let zip=f.zip(&[("games.json", &body)]);
        let other=f.root.join("other"); fs::create_dir(&other).unwrap();
        std::os::unix::fs::symlink(&other,f.root.join("images")).unwrap();
        assert!(import_library(&f.root,"pc",&zip).is_err());
        assert_eq!(fs::read_dir(other).unwrap().count(),0);
    }
    #[test] fn native_import_commits_once_and_retry_does_not_duplicate() {
        let f = Fixture::new(); let root = export_fixture(&f, None);
        let body = br#"{"schemaVersion":1,"platformId":"other","jeux":[{"id":"a","nom":"New Game","dejaFait":false,"cover":"covers/a.png"},{"id":"b","nom":" new game ","dejaFait":false,"cover":null}]}"#;
        let image = fake_png(); let zip = f.zip(&[("games.json", body), ("covers/a.png", &image)]);
        let outcome = import_library(&root, "pc", &zip).unwrap();
        assert_eq!((outcome.added, outcome.ignored), (1, 1));
        assert_eq!(outcome.library.jeux[0].id, "abc");
        assert_eq!(outcome.library.jeux[1].statut, "NonCommence");
        let path = data::games_path(&root,"pc"); let committed = fs::read(&path).unwrap();
        let disk: GameLibrary = serde_json::from_slice(&committed).unwrap();
        assert_eq!(disk.jeux.len(), 2);
        assert_eq!(disk.jeux[1].id, outcome.library.jeux[1].id);
        assert_eq!(fs::read(disk.jeux[1].cover.as_ref().unwrap()).unwrap(), image);
        let retry = import_library(&root,"pc",&zip).unwrap();
        assert_eq!((retry.added,retry.ignored),(0,2));
        assert_eq!(fs::read(path).unwrap(), committed);
        assert_eq!(fs::read_dir(data::images_dir(&root,"pc")).unwrap().count(),1);
    }
    #[test] fn commit_failure_preserves_old_json_and_published_covers() {
        let f = Fixture::new(); let root = export_fixture(&f,None);
        let before = fs::read(data::games_path(&root,"pc")).unwrap();
        let body = br#"{"schemaVersion":1,"platformId":"pc","jeux":[{"id":"a","nom":"New","dejaFait":false,"cover":"covers/a.png"}]}"#;
        let image = fake_png(); let zip = f.zip(&[("games.json",body),("covers/a.png",&image)]);
        let failure = import_library_with_commit(&root,"pc",&zip,|_,lib| {
            assert_eq!(fs::read(lib.jeux[1].cover.as_ref().unwrap()).unwrap(),image);
            Err("injected commit failure".into())
        }).unwrap_err();
        assert!(matches!(failure, ImportFailure::Uncertain(_)));
        assert_eq!(fs::read(data::games_path(&root,"pc")).unwrap(),before);
        assert_eq!(fs::read_dir(data::images_dir(&root,"pc")).unwrap().count(),1);
    }
    #[test] fn future_schema_is_rejected_before_publication() {
        let f = Fixture::new(); let body = br#"{"schemaVersion":999,"platformId":"pc","jeux":[]}"#;
        let zip = f.zip(&[("games.json",body)]);
        assert!(matches!(import_library(&f.root,"pc",&zip),Err(ImportFailure::Rejected(_))));
        assert!(!f.root.join("images").exists());
    }
    #[test] fn import_name_key_matches_js_trim_examples() {
        assert_eq!(import_name_key("\u{FEFF}ÉTÉ\u{00A0}"),"été");
        assert_eq!(import_name_key("\u{0085}X"),"\u{0085}x");
    }
    #[test] fn rejects_oversized_declared_games_json() {
        let f=Fixture::new(); let long=vec![b'x'; MAX_JSON_BYTES as usize+1];
        let zip=f.zip(&[("games.json", &long)]);
        assert!(import_library(&f.root, "pc", &zip).is_err());
    }
}
