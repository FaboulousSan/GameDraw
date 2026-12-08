//! On-demand diagnostic of managed libraries. Caller holds the exclusive data gate.
//! No repair, deletion, external reference traversal, or full-image validation.
use crate::{backup_restore, cover_utils, library_archive};
use serde::Serialize;
use serde_json::Value;
use std::{collections::{BTreeMap, BTreeSet}, fs, io::Read, path::Path};

const MAX_ENTRIES: usize = 20_000;
const MAX_JSON: u64 = 16 * 1024 * 1024;
const MAX_JSON_TOTAL: u64 = 64 * 1024 * 1024;
const MAX_DETAILS: usize = 200;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Problem { platform: String, game_id: String, game_name: String, status: &'static str, candidate: Option<String> }
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    libraries: usize, games: usize, without_cover: usize, current: usize,
    relocated: usize, missing: usize, invalid: usize, unresolved: usize,
    unreferenced: usize, other_files: usize, missing_libraries: usize,
    problem_count: usize, problems: Vec<Problem>,
}
fn key(s: &str) -> String { if cfg!(windows) { s.to_lowercase() } else { s.to_owned() } }
fn normalized(s: &str) -> String { if cfg!(windows) { s.replace('\\', "/") } else { s.to_owned() } }
fn json(path: &Path, budget: &mut u64) -> Result<Value, String> {
    let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    backup_restore::reject_special(&meta)?;
    if !meta.is_file() || meta.len() > MAX_JSON || meta.len() > *budget { return Err("Limite ou type JSON invalide / Invalid JSON file or limit".into()); }
    let mut bytes = Vec::new();
    fs::File::open(path).map_err(|e| e.to_string())?.take(meta.len() + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() as u64 != meta.len() { return Err("JSON modifié / JSON changed".into()); }
    *budget -= meta.len();
    serde_json::from_slice(&bytes).map_err(|e| e.to_string())
}
fn name(path: &Path) -> Result<String, String> {
    path.file_name().and_then(|n| n.to_str()).map(str::to_owned).ok_or_else(|| "Nom non UTF-8 / Non-UTF8 name".into())
}
fn image_name(s: &str) -> bool {
    s.rsplit_once('.').is_some_and(|(stem, ext)| !stem.is_empty() && stem.len() <= 240 && stem.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_') && matches!(ext.to_ascii_lowercase().as_str(), "jpg"|"jpeg"|"png"|"webp"|"gif"))
}
fn count_entry(count: &mut usize) -> Result<(), String> {
    *count += 1;
    if *count > MAX_ENTRIES { return Err("Limite diagnostic atteinte / Diagnostic entry limit".into()); }
    Ok(())
}
fn image_header(path: &Path, meta: &fs::Metadata) -> Result<bool, String> {
    if !meta.is_file() || meta.len() < 16 || meta.len() > cover_utils::MAX_COVER_BYTES as u64 { return Ok(false); }
    let mut header = [0;16];
    fs::File::open(path).and_then(|mut f| f.read_exact(&mut header)).map_err(|e| e.to_string())?;
    Ok(cover_utils::format_image(&header).is_ok())
}
fn images(root: &Path, count: &mut usize, report: &mut Report) -> Result<BTreeMap<String,(String,bool)>, String> {
    let mut map = BTreeMap::new();
    let dir = root.join("images");
    if !library_archive::ordinary_dir(&dir, false)? { return Ok(map); }
    for item in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let path = item.map_err(|e| e.to_string())?.path(); count_entry(count)?;
        let meta = fs::symlink_metadata(&path).map_err(|e| e.to_string())?; backup_restore::reject_special(&meta)?;
        let platform = name(&path)?;
        if !meta.is_dir() || cover_utils::safe_id(&platform).is_err() { report.other_files += 1; continue; }
        for item in fs::read_dir(&path).map_err(|e| e.to_string())? {
            let file = item.map_err(|e| e.to_string())?.path(); count_entry(count)?;
            let meta = fs::symlink_metadata(&file).map_err(|e| e.to_string())?; backup_restore::reject_special(&meta)?;
            let file_name = name(&file)?;
            if !meta.is_file() || !image_name(&file_name) { report.other_files += 1; continue; }
            let rel = format!("images/{platform}/{file_name}");
            if map.insert(key(&rel), (rel, image_header(&file, &meta)?)).is_some() { return Err("Nom ambigu / Ambiguous filename".into()); }
        }
    }
    Ok(map)
}
// Only look up pre-scanned names; never open a path taken from a library.
fn suffix(reference: &str) -> Option<String> {
    let r = reference.replace('\\', "/");
    if !(r.starts_with('/') || r.starts_with("images/") || (r.as_bytes().get(1) == Some(&b':') && r.as_bytes().get(2) == Some(&b'/'))) { return None; }
    let mut parts = r.rsplit('/');
    let file = parts.next()?; let platform = parts.next()?;
    if !parts.next()?.eq_ignore_ascii_case("images") || cover_utils::safe_id(platform).is_err() || !image_name(file) { return None; }
    Some(format!("images/{platform}/{file}"))
}
fn short(s: &str) -> String { s.chars().take(160).collect() }
pub fn inspect(root: &Path) -> Result<Report, String> {
    if !backup_restore::can_resume(root)? { return Err("Récupération en attente / Recovery pending".into()); }
    let mut report = Report::default(); let mut entries = 0; let mut budget = MAX_JSON_TOTAL;
    let registry = json(&root.join("plateformes.json"), &mut budget)?;
    let mut platforms = BTreeSet::new();
    for p in registry.as_array().ok_or("Registre invalide / Invalid registry")? {
        count_entry(&mut entries)?;
        let id = p.get("id").and_then(Value::as_str).ok_or("Invalid platform ID")?;
        cover_utils::safe_id(id)?;
        if !platforms.insert(key(id)) { return Err("Duplicate platform ID".into()); }
    }
    let map = images(root, &mut entries, &mut report)?;
    let root_prefix = format!("{}/", normalized(&root.to_string_lossy()).trim_end_matches('/'));
    let mut used = BTreeSet::new(); let mut libraries = BTreeSet::new();
    let dir = root.join("jeux");
    if library_archive::ordinary_dir(&dir, false)? {
        for item in fs::read_dir(dir).map_err(|e| e.to_string())? {
            let path = item.map_err(|e| e.to_string())?.path(); count_entry(&mut entries)?;
            let meta = fs::symlink_metadata(&path).map_err(|e| e.to_string())?; backup_restore::reject_special(&meta)?;
            let file = name(&path)?;
            if !meta.is_file() { return Err("Unexpected library directory".into()); }
            let Some((id, extension)) = file.rsplit_once('.') else { continue; };
            if !extension.eq_ignore_ascii_case("json") { continue; }
            cover_utils::safe_id(id)?;
            let lib = json(&path, &mut budget)?;
            if lib.get("platformId").and_then(Value::as_str) != Some(id) || !lib.get("schemaVersion").and_then(Value::as_u64).is_some_and(|v| v <= 29) || !libraries.insert(key(id)) { return Err("Bibliothèque incohérente / Invalid library".into()); }
            let games = lib.get("jeux").and_then(Value::as_array).ok_or("Invalid games array")?;
            let mut ids = BTreeSet::new();
            for g in games {
                count_entry(&mut entries)?; report.games += 1;
                let game_id = g.get("id").and_then(Value::as_str).ok_or("Invalid game ID")?;
                cover_utils::safe_id(game_id)?;
                if !ids.insert(key(game_id)) { return Err("Duplicate game ID".into()); }
                let game_name = g.get("nom").and_then(Value::as_str).ok_or("Invalid game name")?;
                let Some(reference) = g.get("cover").filter(|v| !v.is_null()) else { report.without_cover += 1; continue; };
                let mut candidate = None;
                let status = if let Some(reference) = reference.as_str().filter(|s| !s.is_empty() && s.len() <= 4096) {
                    let current = key(&normalized(reference)); let prefix = key(&root_prefix);
                    if let Some((rel, valid)) = current.strip_prefix(prefix.as_str()).and_then(|r| map.get(r)) {
                        used.insert(key(rel));
                        if *valid { report.current += 1; continue; }
                        candidate = Some(rel.clone()); report.invalid += 1; "invalid"
                    } else if let Some(suffix) = suffix(reference) {
                        if let Some((rel, valid)) = map.get(&key(&suffix)) {
                            used.insert(key(rel)); candidate = Some(rel.clone());
                            if *valid { report.relocated += 1; "relocated" } else { report.invalid += 1; "invalid" }
                        } else { report.missing += 1; "missing" }
                    } else { report.unresolved += 1; "unresolved" }
                } else { report.unresolved += 1; "unresolved" };
                report.problem_count += 1;
                if report.problems.len() < MAX_DETAILS { report.problems.push(Problem { platform: id.to_owned(), game_id: game_id.to_owned(), game_name: short(game_name), status, candidate }); }
            }
        }
    }
    report.libraries = libraries.len(); report.missing_libraries = platforms.difference(&libraries).count();
    report.unreferenced = map.iter().filter(|(k, (_, valid))| *valid && !used.contains(*k)).count();
    report.other_files += map.iter().filter(|(k, (_, valid))| !*valid && !used.contains(*k)).count();
    if !backup_restore::can_resume(root)? { return Err("Récupération en attente / Recovery pending".into()); }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn suffix_is_only_a_lookup_hint() {
        assert_eq!(suffix(r"C:\old\images\pc\g.png").as_deref(), Some("images/pc/g.png"));
        assert!(suffix("https://example.invalid/images/pc/g.png").is_none());
        assert!(suffix("images/../g.png").is_none());
        assert!(suffix("images/CON/g.png").is_none());
    }
    #[test] fn diagnostic_counts_without_writing() {
        let root = std::env::temp_dir().join(format!("gd-recovery-center-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&root).unwrap(); fs::create_dir_all(root.join("images/pc")).unwrap(); fs::create_dir(root.join("jeux")).unwrap();
        fs::write(root.join("plateformes.json"), r#"[{"id":"pc"}]"#).unwrap();
        let image = [137,80,78,71,13,10,26,10,0,0,0,0,0,0,0,0];
        fs::write(root.join("images/pc/g.png"), image).unwrap(); fs::write(root.join("images/pc/other.png"), image).unwrap();
        let library = serde_json::json!({"schemaVersion":29,"platformId":"pc","jeux":[{"id":"g","nom":"Game","cover":"C:/old/images/pc/g.png"},{"id":"h","nom":"Missing","cover":"C:/old/images/pc/h.png"},{"id":"i","nom":"None"}]});
        let bytes = serde_json::to_vec(&library).unwrap(); fs::write(root.join("jeux/pc.json"), &bytes).unwrap();
        let r = inspect(&root).unwrap(); assert_eq!((r.games,r.relocated,r.missing,r.without_cover,r.unreferenced),(3,1,1,1,1));
        assert_eq!(fs::read(root.join("jeux/pc.json")).unwrap(),bytes);
        fs::write(root.join(".gamedraw-draw-pending.json"), "{}").unwrap(); assert!(inspect(&root).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
