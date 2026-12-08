//! T4B: redo journal for a draw, replayed under the instance lease before startup.
//! No change to existing JSON schemas or image files. A process interruption can
//! leave a committed journal; replay replaces snapshots, never appends history.
use crate::{cover_utils, data::{self, DrawSession, GameLibrary, Historique}};
use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawTransaction {
    pub format_version: u32,
    pub library: GameLibrary,
    pub session: DrawSession,
    pub historique: Historique,
}

fn journal_path(root: &Path) -> PathBuf { root.join(".gamedraw-draw-pending.json") }

pub fn pending(root: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(journal_path(root)) {
        Ok(m) if m.is_file() && !m.file_type().is_symlink() => Ok(true),
        Ok(_) => Err("Journal de tirage inattendu : récupération manuelle nécessaire.".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(format!("Inspection du journal de tirage : {e}")),
    }
}

impl DrawTransaction {
    pub fn validate(&self) -> Result<(), String> {
        if self.format_version != 1 { return Err("Format de transaction de tirage inconnu.".into()); }
        let platform = cover_utils::safe_id(&self.library.platform_id)?;
        let game = self.session.game_id.as_deref().ok_or("Jeu de session absent.")?;
        let time = self.session.drawn_at.as_deref().ok_or("Date de tirage absente.")?;
        let last = self.historique.entrees.last().ok_or("Historique du tirage absent.")?;
        if self.session.platform_id.as_deref() != Some(platform)
            || last.platform_id.as_str() != platform || last.game_id.as_str() != game
            || last.drawn_at.as_str() != time || last.goal_minutes != self.session.goal_minutes
            || !self.library.jeux.iter().any(|g| g.id.as_str() == game && g.nom == last.nom) {
            return Err("Snapshots du tirage incohérents.".into());
        }
        chrono::DateTime::parse_from_rfc3339(time).map_err(|_| "Date de tirage invalide.")?;
        Ok(())
    }
}

// Unix metadata flush; Windows durability against power loss requires separate
// qualification. Individual files are synced by the existing write_json routine.
fn sync_directory(path: &Path) -> Result<(), String> {
    #[cfg(unix)] { fs::File::open(path).and_then(|f| f.sync_all()).map_err(|e| format!("Synchronisation {:?}: {e}", path))?; }
    #[cfg(not(unix))] { let _ = path; }
    Ok(())
}

fn apply(root: &Path, tx: &DrawTransaction, mut checkpoint: impl FnMut(usize) -> Result<(), String>) -> Result<(), String> {
    tx.validate()?;
    data::write_json(&data::games_path(root, &tx.library.platform_id), &tx.library)?;
    sync_directory(&root.join("jeux"))?;
    checkpoint(1)?;
    data::write_json(&data::session_path(root), &tx.session)?;
    checkpoint(2)?;
    data::write_json(&data::historique_path(root), &tx.historique)?;
    checkpoint(3)?;
    sync_directory(root)?;
    // Remove only after all three writes succeeded. An interrupted replay is safe.
    fs::remove_file(journal_path(root)).map_err(|e| format!("Clôture du journal de tirage : {e}"))?;
    Ok(())
}

/// Must be called under the exclusive native operation gate.
pub fn commit(root: &Path, tx: &DrawTransaction) -> Result<(), String> {
    tx.validate()?;
    if pending(root)? { return Err("Un tirage doit être récupéré avant tout nouveau tirage.".into()); }
    data::write_json(&journal_path(root), tx)?;
    sync_directory(root)?;
    apply(root, tx, |_| Ok(()))
}

/// Must run after backup-restore recovery and before any data reader/UI startup.
pub fn recover(root: &Path) -> Result<bool, String> {
    if !pending(root)? { return Ok(false); }
    let raw = fs::read(journal_path(root)).map_err(|e| format!("Lecture du journal de tirage : {e}"))?;
    let tx: DrawTransaction = serde_json::from_slice(&raw).map_err(|e| format!("Journal de tirage invalide (conservé) : {e}"))?;
    apply(root, &tx, |_| Ok(()))?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    struct Temp(PathBuf);
    impl Temp { fn new() -> Self { let p = std::env::temp_dir().join(format!("gd-draw-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos())); fs::create_dir(&p).unwrap(); Self(p) } }
    impl Drop for Temp { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
    fn transaction() -> DrawTransaction {
        serde_json::from_value(json!({"formatVersion":1,"library":{"schemaVersion":29,"platformId":"pc","jeux":[{"id":"g","nom":"Hades","dejaFait":true,"cover":"images/pc/g.png"}]},"session":{"schemaVersion":29,"platformId":"pc","gameId":"g","drawnAt":"2026-12-01T10:00:00Z","goalMinutes":30,"endsAt":"2026-12-01T10:30:00Z"},"historique":{"schemaVersion":29,"entrees":[{"platformId":"pc","gameId":"g","nom":"Hades","drawnAt":"2026-12-01T10:00:00Z","goalMinutes":30}]}})).unwrap()
    }
    fn check(root: &Path, tx: &DrawTransaction) {
        for (path, expected) in [(data::games_path(root,"pc"),serde_json::to_value(&tx.library).unwrap()),(data::session_path(root),serde_json::to_value(&tx.session).unwrap()),(data::historique_path(root),serde_json::to_value(&tx.historique).unwrap())] {
            let actual: serde_json::Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap(); assert_eq!(actual, expected);
        }
        assert!(!pending(root).unwrap());
    }
    #[test] fn commit_and_preserve_image() { let t=Temp::new(); let tx=transaction(); let img=t.0.join("images/pc/g.png"); fs::create_dir_all(img.parent().unwrap()).unwrap(); fs::write(&img,b"image").unwrap(); commit(&t.0,&tx).unwrap(); check(&t.0,&tx); assert_eq!(fs::read(img).unwrap(),b"image"); }
    #[test] fn recovery_at_each_checkpoint_is_idempotent() { for stop in 0..=3 { let t=Temp::new(); let tx=transaction(); data::write_json(&journal_path(&t.0),&tx).unwrap(); if stop>0 { assert!(apply(&t.0,&tx,|n| if n==stop { Err("interruption".into()) } else { Ok(()) }).is_err()); } assert!(recover(&t.0).unwrap()); check(&t.0,&tx); assert!(!recover(&t.0).unwrap()); } }
    #[test] fn invalid_journal_is_preserved_and_no_data_written() { let t=Temp::new(); let p=journal_path(&t.0); fs::write(&p,b"invalid").unwrap(); assert!(recover(&t.0).is_err()); assert_eq!(fs::read(p).unwrap(),b"invalid"); assert!(!data::session_path(&t.0).exists()); }
    #[test] fn invalid_platform_or_session_refused_before_writes() { let t=Temp::new(); let mut tx=transaction(); tx.library.platform_id="../elsewhere".into(); assert!(commit(&t.0,&tx).is_err()); tx.library.platform_id="pc".into(); tx.session.game_id=Some("other".into()); assert!(commit(&t.0,&tx).is_err()); assert!(!pending(&t.0).unwrap()); }
    #[test] fn pending_journal_not_overwritten() { let t=Temp::new(); let tx=transaction(); data::write_json(&journal_path(&t.0),&tx).unwrap(); let before=fs::read(journal_path(&t.0)).unwrap(); assert!(commit(&t.0,&tx).is_err()); assert_eq!(before,fs::read(journal_path(&t.0)).unwrap()); }
    #[test] fn io_failure_leaves_journal_for_recovery() { let t=Temp::new(); let tx=transaction(); fs::create_dir(data::session_path(&t.0)).unwrap(); assert!(commit(&t.0,&tx).is_err()); assert!(pending(&t.0).unwrap()); fs::remove_dir(data::session_path(&t.0)).unwrap(); assert!(recover(&t.0).unwrap()); check(&t.0,&tx); }
}
