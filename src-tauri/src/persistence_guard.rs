//! T2C3: cooperative process lease + native operation barrier. No updater execution.
use std::{fs::{File, OpenOptions}, io, path::{Path, PathBuf}, sync::{Arc, Mutex}};

pub struct InstanceLease { _file: File }

fn lease_path(root: &Path) -> io::Result<PathBuf> {
    let parent = root.parent().filter(|p| !p.as_os_str().is_empty()).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Dossier GameDraw invalide"))?;
    let name = root.file_name().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Nom GameDraw invalide"))?;
    let mut filename = std::ffi::OsString::from(".");
    filename.push(name);
    filename.push("-instance.lock");
    Ok(parent.join(filename))
}

impl InstanceLease {
    pub fn acquire(root: &Path) -> io::Result<Self> {
        let path = lease_path(root)?;
        std::fs::create_dir_all(path.parent().expect("lease parent"))?;
        let mut options = OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        // Exclusive Windows sharing, including delete: no stale PID or manual unlink.
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.share_mode(0);
        }
        let file = options.open(path)?;
        #[cfg(unix)]
        {
            use std::os::fd::AsRawFd;
            extern "C" { fn flock(fd: std::os::raw::c_int, operation: std::os::raw::c_int) -> std::os::raw::c_int; }
            // LOCK_EX | LOCK_NB, released by the OS when this descriptor closes.
            if unsafe { flock(file.as_raw_fd(), 2 | 4) } != 0 { return Err(io::Error::last_os_error()); }
        }
        #[cfg(not(any(windows, unix)))]
        return Err(io::Error::new(io::ErrorKind::Unsupported, "Verrou de données indisponible sur cette plateforme"));
        // Never remove the lock path. Another process may already have opened it.
        Ok(Self { _file: file })
    }
}

#[derive(Default)]
struct Phase { active: usize, exclusive: bool, sealed: bool }
#[derive(Clone, Default)]
pub struct OperationGate(Arc<Mutex<Phase>>);
pub struct OperationGuard { state: Arc<Mutex<Phase>>, exclusive: bool }
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeStatus { pub active: usize, pub exclusive: bool, pub sealed: bool }

impl OperationGate {
    pub fn enter(&self) -> Result<OperationGuard, String> { self.acquire(false) }
    pub fn exclusive(&self) -> Result<OperationGuard, String> { self.acquire(true) }
    fn acquire(&self, exclusive: bool) -> Result<OperationGuard, String> {
        let mut phase = self.0.lock().map_err(|_| "Barrière native indisponible, redémarrage nécessaire.".to_owned())?;
        if phase.sealed { return Err("Données remplacées : redémarre GameDraw.".into()); }
        if phase.exclusive || (exclusive && phase.active != 0) { return Err("Une opération de données est en cours. Réessaie après sa fin.".into()); }
        if exclusive { phase.exclusive = true; } else { phase.active += 1; }
        Ok(OperationGuard { state: self.0.clone(), exclusive })
    }
    pub fn status(&self) -> Result<NativeStatus, String> {
        let p = self.0.lock().map_err(|_| "Barrière native indisponible.".to_owned())?;
        Ok(NativeStatus { active: p.active, exclusive: p.exclusive, sealed: p.sealed })
    }
}
impl OperationGuard {
    /// A successful restore/reset (or uncertain partial reset) invalidates the renderer.
    pub fn seal(&self) -> Result<(), String> {
        if !self.exclusive { return Err("Barrière exclusive requise.".into()); }
        self.state.lock().map_err(|_| "Barrière native indisponible.".to_owned())?.sealed = true;
        Ok(())
    }
}
/// Hold one native shared operation across a renderer composite (cover + JSON).
/// Regular data commands can still execute; exclusive restore/update and tray quit cannot.
#[derive(Default)]
pub struct CompositeLease(Mutex<Option<OperationGuard>>);
impl CompositeLease {
    pub fn begin(&self, gate: &OperationGate) -> Result<(), String> {
        let mut slot = self.0.lock().map_err(|_| "Réservation composite indisponible.")?;
        if slot.is_some() { return Err("Une opération composite est déjà active.".into()); }
        *slot = Some(gate.enter()?);
        Ok(())
    }
    pub fn end(&self) -> Result<(), String> {
        let mut slot = self.0.lock().map_err(|_| "Réservation composite indisponible.")?;
        let guard = slot.take().ok_or("Aucune opération composite active.")?;
        drop(guard);
        Ok(())
    }
}

impl Drop for OperationGuard {
    fn drop(&mut self) {
        if let Ok(mut p) = self.state.lock() {
            if self.exclusive { p.exclusive = false; } else { p.active -= 1; }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn composite_holds_native_gate_across_commands() {
        let gate = OperationGate::default(); let lease = CompositeLease::default();
        lease.begin(&gate).unwrap(); assert!(lease.begin(&gate).is_err());
        { let _command = gate.enter().unwrap(); assert_eq!(gate.status().unwrap().active, 2); }
        assert_eq!(gate.status().unwrap().active, 1); assert!(gate.exclusive().is_err());
        lease.end().unwrap(); assert!(lease.end().is_err());
        assert!(gate.exclusive().is_ok());
    }
    #[test] fn shared_operations_block_exclusive_and_release_on_drop() {
        let g = OperationGate::default(); let a = g.enter().unwrap(); let b = g.enter().unwrap();
        assert_eq!(g.status().unwrap().active, 2); assert!(g.exclusive().is_err());
        drop(a); drop(b); let x = g.exclusive().unwrap(); assert!(g.enter().is_err());
        drop(x); assert!(g.enter().is_ok());
    }
    #[test] fn sealed_gate_never_reopens_after_restore() {
        let g = OperationGate::default(); let x = g.exclusive().unwrap(); x.seal().unwrap(); drop(x);
        assert!(g.status().unwrap().sealed); assert!(g.enter().is_err()); assert!(g.exclusive().is_err());
    }
    #[test] fn shared_guard_cannot_seal() { let g = OperationGate::default(); assert!(g.enter().unwrap().seal().is_err()); }
    #[test] fn exclusive_lease_survives_data_directory_rename_and_reopens() {
        let base = std::env::temp_dir().join(format!("gd-lease-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let root = base.join("data"); std::fs::create_dir_all(&root).unwrap();
        let a = InstanceLease::acquire(&root).unwrap(); assert!(InstanceLease::acquire(&root).is_err());
        std::fs::rename(&root, base.join("old")).unwrap(); std::fs::create_dir(&root).unwrap();
        assert!(InstanceLease::acquire(&root).is_err()); drop(a);
        let b = InstanceLease::acquire(&root).unwrap(); drop(b);
        std::fs::remove_dir_all(base).unwrap();
    }
}
