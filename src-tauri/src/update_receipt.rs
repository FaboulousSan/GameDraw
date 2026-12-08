//! T2C6: diagnostic of the last signed installation handoff, outside restored AppData.
//! An observed version is not proof of installer success or data integrity.
use serde::{Deserialize, Serialize};
use std::{fs, io::{Read, ErrorKind}, path::{Path, PathBuf}};
use sha2::{Digest, Sha256};
const MAX_RECEIPT: u64 = 16 * 1024;
const MAX_PORTABLE: u64 = 600 * 1024 * 1024;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PortableFingerprint {
    pub sha256: String,
    pub size: u64,
}


#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Receipt {
    pub source_version: String,
    pub target_version: String,
    pub edition: String,
    pub asset_name: String,
    pub requested_at: String,
    pub failed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portable_fingerprint: Option<PortableFingerprint>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Observation {
    pub receipt: Receipt,
    pub current_version: String,
    pub current_edition: String,
    pub status: &'static str,
}
fn receipt_path(root: &Path) -> Result<PathBuf, String> {
    let parent = root.parent().filter(|p| !p.as_os_str().is_empty()).ok_or("Dossier GameDraw invalide.")?;
    let name = root.file_name().ok_or("Nom GameDraw invalide.")?;
    let mut filename = std::ffi::OsString::from(".");
    filename.push(name);
    filename.push("-update-receipt.json");
    Ok(parent.join(filename))
}
// Do not follow links or Windows reparse points for diagnostic files.
fn regular(meta: &fs::Metadata) -> bool {
    if !meta.is_file() || meta.file_type().is_symlink() { return false; }
    #[cfg(windows)] { use std::os::windows::fs::MetadataExt; if meta.file_attributes() & 0x400 != 0 { return false; } }
    true
}
fn open_regular(path: &Path) -> Result<fs::File, String> {
    let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if !regular(&meta) { return Err("Fichier de mise à jour non régulier.".into()); }
    let mut options = fs::OpenOptions::new(); options.read(true);
    #[cfg(windows)] { use std::os::windows::fs::OpenOptionsExt; options.share_mode(1).custom_flags(0x00200000); }
    let file = options.open(path).map_err(|e| e.to_string())?;
    if !regular(&file.metadata().map_err(|e| e.to_string())?) { return Err("Fichier de mise à jour non régulier.".into()); }
    Ok(file)
}
pub fn record(root: &Path, receipt: &Receipt) -> Result<(), String> {
    let path = receipt_path(root)?;
    match fs::symlink_metadata(&path) {
        Ok(meta) if !regular(&meta) => return Err("Journal de mise à jour non régulier.".into()),
        Ok(_) => {},
        Err(e) if e.kind() == ErrorKind::NotFound => {},
        Err(e) => return Err(e.to_string()),
    }
    if serde_json::to_vec_pretty(receipt).map_err(|e| e.to_string())?.len() as u64 > MAX_RECEIPT { return Err("Journal de mise à jour trop volumineux.".into()); }
    crate::data::write_json(&path, receipt)
}
pub fn read(root: &Path) -> Result<Option<Receipt>, String> {
    let path = receipt_path(root)?;
    match fs::symlink_metadata(&path) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
        Ok(meta) if !regular(&meta) || meta.len() > MAX_RECEIPT => return Err("Journal de mise à jour invalide.".into()),
        Ok(_) => {},
    }
    let mut raw = Vec::new();
    open_regular(&path)?.take(MAX_RECEIPT + 1).read_to_end(&mut raw).map_err(|e| e.to_string())?;
    if raw.len() as u64 > MAX_RECEIPT { return Err("Journal de mise à jour trop volumineux.".into()); }
    serde_json::from_slice(&raw).map(Some).map_err(|e| e.to_string())
}
fn matches_portable(exe: &Path, name: &str, fingerprint: &PortableFingerprint) -> Result<bool, String> {
    if exe.file_name().and_then(|n| n.to_str()) != Some(name) || fingerprint.size == 0 || fingerprint.size > MAX_PORTABLE || fingerprint.sha256.len() != 64 || !fingerprint.sha256.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) { return Ok(false); }
    let file = open_regular(exe)?;
    if file.metadata().map_err(|e| e.to_string())?.len() != fingerprint.size { return Ok(false); }
    let mut reader = file.take(fingerprint.size + 1);
    let mut hash = Sha256::new(); let mut count = 0u64; let mut buffer = [0u8; 64 * 1024];
    loop { let n = reader.read(&mut buffer).map_err(|e| e.to_string())?; if n == 0 { break; } count += n as u64; hash.update(&buffer[..n]); }
    Ok(count == fingerprint.size && format!("{:x}", hash.finalize()) == fingerprint.sha256)
}
pub fn observe(receipt: Receipt, current_version: String, current_edition: String, executable: Option<&Path>) -> Observation {
    let status = if receipt.edition != current_edition { "otherEdition" }
        else if receipt.failed { "handoffError" }
        else if receipt.target_version == current_version {
            if receipt.edition != "portable" { "targetObserved" }
            else if let Some(fp) = &receipt.portable_fingerprint {
                // The receipt is diagnostic, not a new signature trust root.
                let expected_name = format!("GameDraw-PortableV{}.exe", receipt.target_version);
                if receipt.asset_name != expected_name { "portableMismatch" }
                else { match executable.map(|exe| matches_portable(exe, &expected_name, fp)) {
                    Some(Ok(true)) => "portableFileObserved",
                    Some(Ok(false)) => "portableMismatch",
                    _ => "portableUnverified",
                } }
            } else { "portableUnverified" } // legacy receipt: never upgrade to hash-confirmed
        }
        else { "unconfirmed" };
    Observation { receipt, current_version, current_edition, status }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn example() -> Receipt { Receipt { source_version: "1.0.8".into(), target_version: "1.0.9".into(), edition: "nsis".into(), asset_name: "GameDraw_1.0.9_x64-setup.exe".into(), requested_at: "2026-11-30T00:00:00Z".into(), failed: false, portable_fingerprint: None } }
    #[test] fn exact_target_and_edition_are_required() {
        assert_eq!(observe(example(), "1.0.9".into(), "nsis".into(), None).status, "targetObserved");
        assert_eq!(observe(example(), "1.0.9".into(), "msi".into(), None).status, "otherEdition");
        assert_eq!(observe(example(), "1.0.8".into(), "nsis".into(), None).status, "unconfirmed");
        assert_eq!(observe(example(), "1.1.0".into(), "nsis".into(), None).status, "unconfirmed");
    }
    #[test] fn portable_manual_exit_is_not_install_success() {
        let mut r = example(); r.edition = "portable".into(); r.asset_name = "GameDraw-PortableV1.0.9.exe".into();
        assert_eq!(observe(r.clone(), "1.0.8".into(), "portable".into(), None).status, "unconfirmed");
        assert_eq!(observe(r.clone(), "1.0.9".into(), "nsis".into(), None).status, "otherEdition");
        assert_eq!(observe(r, "1.0.9".into(), "portable".into(), None).status, "portableUnverified");
    }
    #[test] fn error_is_not_success() {
        let mut r = example(); r.failed = true;
        assert_eq!(observe(r.clone(), "1.0.8".into(), "nsis".into(), None).status, "handoffError");
        assert_eq!(observe(r, "1.0.9".into(), "nsis".into(), None).status, "handoffError");
    }
    #[test] fn portable_receipt_checks_actual_file_and_legacy_is_unverified() {
        let parent = std::env::temp_dir().join(format!("gd-observation-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&parent).unwrap();
        let exe = parent.join("GameDraw-PortableV1.0.9.exe"); fs::write(&exe, b"fixture").unwrap();
        let mut r = example(); r.edition = "portable".into(); r.asset_name = exe.file_name().unwrap().to_str().unwrap().into();
        let check = |r: Receipt, p: Option<&Path>| observe(r, "1.0.9".into(), "portable".into(), p).status;
        assert_eq!(check(r.clone(), Some(&exe)), "portableUnverified");
        r.portable_fingerprint = Some(PortableFingerprint { size: 7, sha256: format!("{:x}", Sha256::digest(b"fixture")) });
        assert_eq!(check(r.clone(), Some(&exe)), "portableFileObserved");
        assert_eq!(check(r.clone(), None), "portableUnverified");
        fs::write(&exe, b"altered").unwrap(); assert_eq!(check(r.clone(), Some(&exe)), "portableMismatch");
        assert_eq!(check(r.clone(), Some(&parent.join("other.exe"))), "portableMismatch");
        fs::remove_file(&exe).unwrap(); assert_eq!(check(r, Some(&exe)), "portableUnverified");
        fs::remove_dir_all(parent).unwrap();
    }
    #[test] fn receipt_read_is_bounded_and_refuses_nonregular() {
        let parent = std::env::temp_dir().join(format!("gd-bounded-receipt-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&parent).unwrap(); let root = parent.join("data"); let path = receipt_path(&root).unwrap();
        fs::write(&path, vec![b' '; MAX_RECEIPT as usize + 1]).unwrap(); assert!(read(&root).is_err());
        fs::remove_file(&path).unwrap(); fs::create_dir(&path).unwrap(); assert!(read(&root).is_err()); assert!(record(&root, &example()).is_err());
        fs::remove_dir_all(parent).unwrap();
    }
    #[test] fn receipt_survives_data_root_replacement() {
        let parent = std::env::temp_dir().join(format!("gd-receipt-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let root = parent.join("gamedraw"); std::fs::create_dir_all(&root).unwrap();
        assert!(read(&root).unwrap().is_none());
        record(&root, &example()).unwrap(); std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(read(&root).unwrap().unwrap().target_version, "1.0.9");
        std::fs::remove_dir_all(parent).unwrap();
    }
}
