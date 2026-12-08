//! Validation légère des jaquettes. Aucune réponse HTML/API n'est enregistrée comme image.
use std::path::Path;
pub const MAX_COVER_BYTES: usize = 15 * 1024 * 1024;

pub fn format_image(bytes: &[u8]) -> Result<(&'static str, &'static str), String> {
    if bytes.len() > MAX_COVER_BYTES { return Err("Image trop volumineuse (limite 15 Mio).".into()); }
    if bytes.len() < 16 { return Err("Image vide, tronquée ou illisible.".into()); }
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 13, 10, 26, 10]) {
        return Ok(("png", "image/png"));
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) { return Ok(("jpg", "image/jpeg")); }
    if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(&b"WEBP"[..]) {
        return Ok(("webp", "image/webp"));
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Ok(("gif", "image/gif"));
    }
    Err("Le fichier reçu n'est pas une image JPEG, PNG, WEBP ou GIF valide (page HTML/API refusée).".into())
}

pub fn safe_id(id: &str) -> Result<&str, String> {
    if id.is_empty() || id.len() > 128 || !id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_') {
        return Err("Identifiant de jeu/plateforme invalide.".into());
    }
    let upper = id.to_ascii_uppercase();
    if matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "COM1" | "COM2" | "COM3" | "COM4" | "COM5" | "COM6" | "COM7" | "COM8" | "COM9" | "LPT1" | "LPT2" | "LPT3" | "LPT4" | "LPT5" | "LPT6" | "LPT7" | "LPT8" | "LPT9") {
        return Err("Identifiant réservé Windows.".into());
    }
    Ok(id)
}

pub fn store_managed_image(root: &Path, platform_id: &str, game_id: &str, bytes: &[u8]) -> Result<String, String> {
    safe_id(platform_id)?;
    safe_id(game_id)?;
    format_image(bytes)?;
    // The parent AppData directory is provided by Tauri; check every managed
    // component before writing below it (cooperative guard, not a race-proof sandbox).
    crate::library_archive::ordinary_dir(root, true)?;
    crate::library_archive::ordinary_dir(&root.join("images"), true)?;
    let images = crate::data::images_dir(root, platform_id);
    crate::library_archive::ordinary_dir(&images, true)?;
    store_image(&images, game_id, bytes)
}

fn store_image(images: &Path, game_id: &str, bytes: &[u8]) -> Result<String, String> {
    let (ext, _) = format_image(bytes)?;
    safe_id(game_id)?;
    std::fs::create_dir_all(images).map_err(|e| format!("Dossier images inaccessible: {e}"))?;
    // Nouveau nom à chaque sélection : l'URL change et invalide le cache WebView2.
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?.as_nanos();
    use std::io::{ErrorKind, Write};
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    for _ in 0..32 {
        let nonce = NEXT.fetch_add(1, Ordering::Relaxed);
        let stem = format!("{game_id}-{stamp}-{}-{nonce}", std::process::id());
        let target = images.join(format!("{stem}.{ext}"));
        let temporary = images.join(format!(".{stem}.tmp"));
        if target.try_exists().map_err(|e| e.to_string())? { continue; }
        let mut file = match std::fs::OpenOptions::new().write(true).create_new(true).open(&temporary) {
            Ok(file) => file,
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("Création de la jaquette : {e}")),
        };
        let result = file.write_all(bytes).and_then(|_| file.sync_all());
        drop(file);
        if let Err(e) = result {
            let _ = std::fs::remove_file(&temporary);
            return Err(format!("Écriture/synchronisation de la jaquette : {e}"));
        }
        if let Err(e) = crate::backup_restore::publish_backup(&temporary, &target) {
            let _ = std::fs::remove_file(&temporary);
            return Err(format!("Publication de la jaquette : {e}"));
        }
        // Windows moves the temporary; Unix publishes a hard link.
        let _ = std::fs::remove_file(&temporary);
        return Ok(target.to_string_lossy().into_owned());
    }
    Err("Impossible de réserver un nom de jaquette unique.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn refuse_html_et_donnees_vides() {
        assert!(format_image(b"<html>Unauthorized 401</html>").is_err());
        assert!(format_image(&[]).is_err());
    }
    #[test] fn reconnait_formats_par_signature_sans_se_fier_url() {
        let mut png=b"\x89PNG\r\n\x1a\n".to_vec(); png.extend_from_slice(&[0;32]);
        assert_eq!(format_image(&png).unwrap().0,"png");
        let mut webp=b"RIFF0000WEBP".to_vec(); webp.extend_from_slice(&[0;20]);
        assert_eq!(format_image(&webp).unwrap().0,"webp");
    }
    #[test] fn stores_original_bytes_and_preserves_previous_cover() {
        let base = std::env::temp_dir().join(format!("gd-cover-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let mut first = b"\x89PNG\r\n\x1a\n".to_vec(); first.extend_from_slice(&[1; 32]);
        let mut second = first.clone(); second.push(2);
        let a = store_image(&base, "game", &first).unwrap();
        let b = store_image(&base, "game", &second).unwrap();
        assert_ne!(a, b); assert_eq!(std::fs::read(a).unwrap(), first); assert_eq!(std::fs::read(b).unwrap(), second);
        assert_eq!(std::fs::read_dir(&base).unwrap().count(), 2);
        assert!(store_image(&base, "game", b"bad image").is_err());
        assert_eq!(std::fs::read_dir(&base).unwrap().count(), 2);
        std::fs::remove_dir_all(base).unwrap();
    }
    #[test] fn managed_cover_creates_only_expected_directories() {
        let root = std::env::temp_dir().join(format!("gd-managed-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec(); bytes.extend_from_slice(&[0;32]);
        assert!(store_managed_image(&root, "../escape", "game", &bytes).is_err());
        assert!(!root.exists());
        let file = store_managed_image(&root, "pc", "game", &bytes).unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), bytes);
        assert_eq!(Path::new(&file).parent().unwrap(), root.join("images").join("pc"));
        std::fs::remove_dir_all(root).unwrap();
    }
    #[cfg(unix)]
    #[test] fn managed_cover_rejects_linked_images_root() {
        let root = std::env::temp_dir().join(format!("gd-managed-link-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir(&root).unwrap();
        let external = root.join("outside"); std::fs::create_dir(&external).unwrap();
        std::os::unix::fs::symlink(&external, root.join("images")).unwrap();
        let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec(); bytes.extend_from_slice(&[0;32]);
        assert!(store_managed_image(&root, "pc", "game", &bytes).is_err());
        assert_eq!(std::fs::read_dir(external).unwrap().count(), 0);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test] fn refuse_traversee_chemin() { assert!(safe_id("../private").is_err()); }
}
